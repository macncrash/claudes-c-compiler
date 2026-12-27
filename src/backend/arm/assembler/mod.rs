//! Native AArch64 assembler.
//!
//! Parses `.s` assembly text (as emitted by the AArch64 codegen) and produces
//! ELF `.o` object files, removing the dependency on `aarch64-linux-gnu-gcc`
//! for assembly.
//!
//! Architecture:
//! - `parser.rs`     – Tokenize + parse assembly text into `AsmStatement` items
//! - `encoder.rs`    – Encode AArch64 instructions into 32-bit machine words
//! - `elf_writer.rs` – Write ELF object files with sections, symbols, and relocations

pub mod parser;
pub mod encoder;
pub mod elf_writer;

use std::collections::HashMap;
use parser::{parse_asm, AsmStatement, Operand, AsmDirective, DataValue};
use elf_writer::ElfWriter;

/// Assemble AArch64 assembly text into an ELF object file.
///
/// This is the default assembler (used when the `gcc_assembler` feature is disabled).
pub fn assemble(asm_text: &str, output_path: &str) -> Result<(), String> {
    let statements = parse_asm(asm_text)?;
    let statements = expand_literal_pools(&statements);
    let statements = resolve_numeric_labels(&statements);
    let mut writer = ElfWriter::new();
    writer.process_statements(&statements)?;
    writer.write_elf(output_path)?;
    Ok(())
}

/// Expand `LdrLiteralPool` pseudo-instructions into literal pool loads.
///
/// `ldr Xn, =symbol` must load the exact linker-resolved address via a literal
/// pool, not via `adrp+add` (which gives a PC-relative address). This matters
/// for code that runs at a different address than its linked address (e.g.,
/// early boot code running at physical addresses before MMU setup).
///
/// This pass replaces each `LdrLiteralPool` with a `ldr Xn, .Llpool_N`
/// instruction and accumulates pool entries. Pool entries are flushed (emitted
/// as `.quad` data with labels) when:
/// - A `.ltorg` / `.pool` directive is encountered
/// - A section-changing directive is encountered (`.section`, `.pushsection`, `.text`, `.data`)
/// - The end of the statement list is reached
///
/// Each pool entry is 8-byte aligned and consists of:
///   .Llpool_N: .quad symbol[+addend]
fn expand_literal_pools(statements: &[AsmStatement]) -> Vec<AsmStatement> {
    struct PoolEntry {
        label: String,
        symbol: String,
        addend: i64,
    }

    let mut result = Vec::with_capacity(statements.len());
    let mut pending_pool: Vec<PoolEntry> = Vec::new();
    let mut pool_counter: usize = 0;

    // TODO: Track W vs X register to emit .long (4-byte) entries for W registers
    // instead of always emitting .quad (8-byte). Currently safe on little-endian
    // (loads low 32 bits) but wrong on big-endian and wastes 4 bytes per W entry.
    let flush_pool = |pool: &mut Vec<PoolEntry>, out: &mut Vec<AsmStatement>| {
        if pool.is_empty() {
            return;
        }
        // Align pool to 8 bytes
        out.push(AsmStatement::Directive(AsmDirective::Balign(8)));
        for entry in pool.drain(..) {
            out.push(AsmStatement::Label(entry.label));
            if entry.addend != 0 {
                out.push(AsmStatement::Directive(AsmDirective::Quad(vec![
                    DataValue::SymbolOffset(entry.symbol, entry.addend),
                ])));
            } else {
                out.push(AsmStatement::Directive(AsmDirective::Quad(vec![
                    DataValue::Symbol(entry.symbol),
                ])));
            }
        }
    };

    for stmt in statements {
        match stmt {
            AsmStatement::LdrLiteralPool { reg, symbol, addend } => {
                let pool_label = format!(".Llpool_{}", pool_counter);
                pool_counter += 1;

                // Emit: ldr reg, .Llpool_N (PC-relative literal load)
                result.push(AsmStatement::Instruction {
                    mnemonic: "ldr".to_string(),
                    operands: vec![
                        Operand::Reg(reg.clone()),
                        Operand::Symbol(pool_label.clone()),
                    ],
                    raw_operands: format!("{}, {}", reg, pool_label),
                });

                pending_pool.push(PoolEntry {
                    label: pool_label,
                    symbol: symbol.clone(),
                    addend: *addend,
                });
            }
            AsmStatement::Directive(AsmDirective::Ltorg) => {
                flush_pool(&mut pending_pool, &mut result);
            }
            AsmStatement::Directive(AsmDirective::Section(_))
            | AsmStatement::Directive(AsmDirective::PushSection(_))
            | AsmStatement::Directive(AsmDirective::PopSection)
            | AsmStatement::Directive(AsmDirective::Previous) => {
                // Flush pool before section change (pool must be in the same section)
                flush_pool(&mut pending_pool, &mut result);
                result.push(stmt.clone());
            }
            _ => {
                result.push(stmt.clone());
            }
        }
    }

    // Flush any remaining pool entries at the end
    flush_pool(&mut pending_pool, &mut result);

    result
}

/// Check if a label name is a GNU assembler numeric label (e.g., "1", "42").
fn is_numeric_label(name: &str) -> bool {
    !name.is_empty() && name.bytes().all(|b| b.is_ascii_digit())
}

/// Check if a string is a numeric forward/backward reference like "1f" or "2b".
/// Returns Some((number_str, is_forward)) if it is, None otherwise.
fn parse_numeric_ref(name: &str) -> Option<(&str, bool)> {
    if name.len() < 2 {
        return None;
    }
    let last = name.as_bytes()[name.len() - 1];
    let num_part = &name[..name.len() - 1];
    if !num_part.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    match last {
        b'f' | b'F' => Some((num_part, true)),
        b'b' | b'B' => Some((num_part, false)),
        _ => None,
    }
}

/// Resolve a numeric label reference to its unique name.
fn resolve_numeric_name(
    name: &str,
    current_idx: usize,
    defs: &HashMap<String, Vec<(usize, String)>>,
) -> Option<String> {
    let (num, is_forward) = parse_numeric_ref(name)?;
    let def_list = defs.get(num)?;

    if is_forward {
        def_list.iter()
            .find(|(idx, _)| *idx > current_idx)
            .map(|(_, name)| name.clone())
    } else {
        def_list.iter()
            .rev()
            .find(|(idx, _)| *idx < current_idx)
            .map(|(_, name)| name.clone())
    }
}

/// Resolve numeric local labels (1:, 2:, etc.) and their references (1f, 1b)
/// into unique internal label names.
///
/// GNU assembler numeric labels can be defined multiple times. Each forward
/// reference `Nf` refers to the next definition of `N`, and each backward
/// reference `Nb` refers to the most recent definition of `N`.
fn resolve_numeric_labels(statements: &[AsmStatement]) -> Vec<AsmStatement> {
    // First pass: find all numeric label definitions and assign unique names.
    let mut defs: HashMap<String, Vec<(usize, String)>> = HashMap::new();
    let mut unique_counter: HashMap<String, usize> = HashMap::new();

    for (i, stmt) in statements.iter().enumerate() {
        if let AsmStatement::Label(name) = stmt {
            if is_numeric_label(name) {
                let count = unique_counter.entry(name.clone()).or_insert(0);
                let unique_name = format!(".Lnum_{}_{}", name, *count);
                *count += 1;
                defs.entry(name.clone()).or_default().push((i, unique_name));
            }
        }
    }

    // If no numeric labels found, return original
    if defs.is_empty() {
        return statements.to_vec();
    }

    // Second pass: resolve all references
    let mut result = Vec::with_capacity(statements.len());
    for (i, stmt) in statements.iter().enumerate() {
        match stmt {
            AsmStatement::Label(name) if is_numeric_label(name) => {
                if let Some(def_list) = defs.get(name) {
                    if let Some((_, unique_name)) = def_list.iter().find(|(idx, _)| *idx == i) {
                        result.push(AsmStatement::Label(unique_name.clone()));
                        continue;
                    }
                }
                result.push(stmt.clone());
            }
            AsmStatement::Instruction { mnemonic, operands, raw_operands } => {
                let new_ops: Vec<Operand> = operands.iter().map(|op| {
                    resolve_numeric_operand(op, i, &defs)
                }).collect();
                result.push(AsmStatement::Instruction {
                    mnemonic: mnemonic.clone(),
                    operands: new_ops,
                    raw_operands: raw_operands.clone(),
                });
            }
            AsmStatement::Directive(dir) => {
                result.push(AsmStatement::Directive(resolve_numeric_directive(dir, i, &defs)));
            }
            _ => result.push(stmt.clone()),
        }
    }

    result
}

/// Resolve numeric label references in a single operand.
fn resolve_numeric_operand(
    op: &Operand,
    current_idx: usize,
    defs: &HashMap<String, Vec<(usize, String)>>,
) -> Operand {
    match op {
        Operand::Symbol(name) => {
            if let Some(resolved) = resolve_numeric_name(name, current_idx, defs) {
                Operand::Symbol(resolved)
            } else {
                op.clone()
            }
        }
        Operand::Label(name) => {
            if let Some(resolved) = resolve_numeric_name(name, current_idx, defs) {
                Operand::Label(resolved)
            } else {
                op.clone()
            }
        }
        Operand::SymbolOffset(name, off) => {
            if let Some(resolved) = resolve_numeric_name(name, current_idx, defs) {
                Operand::SymbolOffset(resolved, *off)
            } else {
                op.clone()
            }
        }
        Operand::MemExpr { base, expr, writeback } => {
            let resolved_expr = resolve_numeric_refs_in_expr(expr, current_idx, defs);
            Operand::MemExpr { base: base.clone(), expr: resolved_expr, writeback: *writeback }
        }
        Operand::Expr(expr) => {
            let resolved_expr = resolve_numeric_refs_in_expr(expr, current_idx, defs);
            Operand::Expr(resolved_expr)
        }
        _ => op.clone(),
    }
}

/// Resolve numeric label references (e.g., `1b`, `2f`) within an expression string.
/// Replaces each occurrence with the resolved unique label name (e.g., `.Lnum_1_3`).
fn resolve_numeric_refs_in_expr(
    expr: &str,
    current_idx: usize,
    defs: &HashMap<String, Vec<(usize, String)>>,
) -> String {
    let bytes = expr.as_bytes();
    let mut result = String::with_capacity(expr.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            // Skip hex literals (0x..., 0X...) and binary literals (0b..., 0B...)
            // to avoid misinterpreting hex digits as label refs (e.g., 0x1b)
            if bytes[i] == b'0' && i + 1 < bytes.len()
                && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X'
                    || bytes[i + 1] == b'b' || bytes[i + 1] == b'B')
            {
                // Consume the entire hex/binary literal
                i += 2; // skip 0x or 0b
                while i < bytes.len() && bytes[i].is_ascii_alphanumeric() {
                    i += 1;
                }
                result.push_str(&expr[start..i]);
                continue;
            }
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            // Check if followed by 'b' or 'f' (not part of a longer identifier)
            if i < bytes.len()
                && (bytes[i] == b'b' || bytes[i] == b'f' || bytes[i] == b'B' || bytes[i] == b'F')
                && (i + 1 >= bytes.len() || !bytes[i + 1].is_ascii_alphanumeric())
            {
                let label_ref = &expr[start..=i];
                i += 1;
                if let Some(resolved) = resolve_numeric_name(label_ref, current_idx, defs) {
                    result.push_str(&resolved);
                } else {
                    result.push_str(label_ref);
                }
            } else {
                // Regular number
                result.push_str(&expr[start..i]);
            }
        } else {
            result.push(bytes[i] as char);
            i += 1;
        }
    }
    result
}

/// Resolve numeric label references in data directives.
fn resolve_numeric_directive(
    dir: &AsmDirective,
    current_idx: usize,
    defs: &HashMap<String, Vec<(usize, String)>>,
) -> AsmDirective {
    match dir {
        AsmDirective::Byte(vals) => {
            AsmDirective::Byte(resolve_numeric_data_values(vals, current_idx, defs))
        }
        AsmDirective::Long(vals) => {
            AsmDirective::Long(resolve_numeric_data_values(vals, current_idx, defs))
        }
        AsmDirective::Quad(vals) => {
            AsmDirective::Quad(resolve_numeric_data_values(vals, current_idx, defs))
        }
        _ => dir.clone(),
    }
}

/// Resolve numeric label references in data values.
fn resolve_numeric_data_values(
    vals: &[DataValue],
    current_idx: usize,
    defs: &HashMap<String, Vec<(usize, String)>>,
) -> Vec<DataValue> {
    vals.iter().map(|v| {
        match v {
            DataValue::Symbol(name) => {
                if let Some(resolved) = resolve_numeric_name(name, current_idx, defs) {
                    DataValue::Symbol(resolved)
                } else {
                    v.clone()
                }
            }
            DataValue::SymbolOffset(name, off) => {
                if let Some(resolved) = resolve_numeric_name(name, current_idx, defs) {
                    DataValue::SymbolOffset(resolved, *off)
                } else {
                    v.clone()
                }
            }
            DataValue::SymbolDiff(a, b) => {
                let new_a = resolve_numeric_name(a, current_idx, defs).unwrap_or_else(|| a.clone());
                let new_b = resolve_numeric_name(b, current_idx, defs).unwrap_or_else(|| b.clone());
                DataValue::SymbolDiff(new_a, new_b)
            }
            DataValue::SymbolDiffAddend(a, b, add) => {
                let new_a = resolve_numeric_name(a, current_idx, defs).unwrap_or_else(|| a.clone());
                let new_b = resolve_numeric_name(b, current_idx, defs).unwrap_or_else(|| b.clone());
                DataValue::SymbolDiffAddend(new_a, new_b, *add)
            }
            _ => v.clone(),
        }
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::parser::{parse_asm, AsmStatement};
    use super::encoder::{encode_instruction, EncodeResult, RelocType};

    /// Instruction forms the AArch64 codegen and peephole optimizer emit
    /// (logical immediates, register-offset loads/stores, csel, memcpy
    /// chunks), checked against encodings from clang/LLVM.
    #[test]
    fn test_codegen_instruction_forms_match_llvm() {
        let cases = [
            ("and w0, w1, #-8", 0x121d7020u32),
            ("and x11, x1, #63", 0x9240142b),
            ("orr x3, x4, #0xff00", 0xb2781c83),
            ("eor w5, w6, #1", 0x520000c5),
            ("and x7, x8, #-8", 0x927df107),
            ("ldr x12, [x14, #112]", 0xf94039cc),
            ("ldrsw x22, [x21, #184]", 0xb980bab6),
            ("ldrsb x12, [x15]", 0x398001ec),
            ("ldrb w3, [x4, #120]", 0x3941e083),
            ("ldrh w3, [x4, #6]", 0x79400c83),
            ("str w13, [x21, #192]", 0xb900c2ad),
            ("strb wzr, [x15, #1]", 0x390005ff),
            ("strh w2, [x3, #2]", 0x79000462),
            ("str xzr, [x22, #1016]", 0xf901fedf),
            ("add x15, x11, x0", 0x8b00016f),
            ("sub x3, x4, #8", 0xd1002083),
            ("csel x0, x2, x3, le", 0x9a83d040),
            ("csel x15, x2, x0, gt", 0x9a80c04f),
            ("sxtw x23, w11", 0x93407d77),
            ("mov x3, x0", 0xaa0003e3),
            ("ldp x12, x13, [x10], #16", 0xa8c1354c),
            ("stp x12, x13, [x9], #16", 0xa881352c),
            ("subs x11, x11, #1", 0xf100056b),
            // Shifted-register operands and register-offset addressing
            // (peephole shift/index folding).
            ("orr w13, w12, w0, lsl #6", 0x2a00198d),
            ("add x14, x15, x11, lsl #2", 0x8b0b09ee),
            ("sub x3, x4, x5, asr #7", 0xcb851c83),
            ("eor x1, x2, x3, lsr #1", 0xca430441),
            ("ldr x10, [x4, x15, lsl #3]", 0xf86f788a),
            ("ldrsw x1, [x2, x3, lsl #2]", 0xb8a37841),
            ("ldrb w1, [x2, x3]", 0x38636841),
            ("strb w1, [x2, x3]", 0x38236841),
            ("ldrh w5, [x6, x7, lsl #1]", 0x786778c5),
            ("str w13, [x14, x11, lsl #2]", 0xb82b79cd),
            ("ldr d0, [x1, x2, lsl #3]", 0xfc627820),
            ("ldr s1, [x1, x2, lsl #2]", 0xbc627821),
            ("str x9, [x10, x11]", 0xf82b6949),
            ("ldrsb x3, [x4, x5]", 0x38a56883),
        ];
        for (text, expected) in cases {
            let stmts = parse_asm(text).unwrap_or_else(|e| panic!("{}: {}", text, e));
            let Some(AsmStatement::Instruction { mnemonic, operands, raw_operands }) =
                stmts.into_iter().find(|s| matches!(s, AsmStatement::Instruction { .. }))
            else {
                panic!("{}: not parsed as an instruction", text)
            };
            match encode_instruction(&mnemonic, &operands, &raw_operands) {
                Ok(EncodeResult::Word(w)) => assert_eq!(w, expected, "{}: got {:#010x}", text, w),
                other => panic!("{}: unexpected encoding {:?}", text, other.map(|_| ())),
            }
        }
    }

    /// Forms added by the later AArch64 optimizations: fused multiply-adds
    /// (scalar and vector), bitwise selects, shift-and-accumulate and
    /// immediate shifts, movi broadcasts, bic/mvn/fneg, w-register neg/mvn,
    /// register-offset q/d accesses, compares with shifted 12-bit immediates
    /// and lane inserts, checked against encodings from clang/LLVM.
    #[test]
    fn test_optimized_instruction_forms_match_llvm() {
        let cases = [
            ("fmla v28.4s, v27.4s, v1.4s", 0x4e21cf7cu32),
            ("fmla v28.2d, v0.2d, v27.2d", 0x4e7bcc1c),
            ("fmls v3.4s, v2.4s, v1.4s", 0x4ea1cc43),
            ("fmls v24.2d, v25.2d, v26.2d", 0x4efacf38),
            ("fmadd d16, d0, d1, d2", 0x1f410810),
            ("fmsub d16, d0, d1, d2", 0x1f418810),
            ("fnmsub d16, d0, d1, d2", 0x1f618810),
            ("fnmadd d16, d0, d1, d2", 0x1f610810),
            ("fmadd s17, s0, s1, s16", 0x1f014011),
            ("fnmsub s5, s6, s7, s8", 0x1f27a0c5),
            ("bsl v24.16b, v27.16b, v26.16b", 0x6e7a1f78),
            ("bit v20.16b, v21.16b, v22.16b", 0x6eb61eb4),
            ("bif v23.8b, v24.8b, v25.8b", 0x2ef91f17),
            ("usra v28.8b, v0.8b, #2", 0x2f0e141c),
            ("usra v28.4s, v1.4s, #17", 0x6f2f143c),
            ("ssra v20.8h, v21.8h, #15", 0x4f1116b4),
            ("ssra v19.2d, v18.2d, #63", 0x4f411653),
            ("ushr v28.8b, v0.8b, #1", 0x2f0f041c),
            ("sshr v2.4s, v3.4s, #31", 0x4f210462),
            ("ushr v4.2d, v5.2d, #63", 0x6f4104a4),
            ("shl v28.4s, v27.4s, #13", 0x4f2d577c),
            ("shl v6.16b, v7.16b, #7", 0x4f0f54e6),
            ("shl v8.2d, v9.2d, #32", 0x4f605528),
            ("sshr v10.8h, v11.8h, #4", 0x4f1c056a),
            ("movi v1.2s, #3", 0x0f000461),
            ("movi v1.4s, #250", 0x4f070741),
            ("movi v2.16b, #0", 0x4f00e402),
            ("movi v3.8b, #255", 0x0f07e7e3),
            ("movi v4.4h, #200", 0x0f068504),
            ("movi v5.8h, #7", 0x4f0084e5),
            ("bic v29.16b, v26.16b, v25.16b", 0x4e791f5d),
            ("bic v28.8b, v24.8b, v28.8b", 0x0e7c1f1c),
            ("mvn v28.16b, v28.16b", 0x6e205b9c),
            ("fneg v29.4s, v21.4s", 0x6ea0fabd),
            ("fneg v28.2d, v28.2d", 0x6ee0fb9c),
            ("neg w0, w10", 0x4b0a03e0),
            ("mvn w0, w0", 0x2a2003e0),
            ("ldr q1, [x21, x20]", 0x3cf46aa1),
            ("ldr d0, [x22, x10]", 0xfc6a6ac0),
            ("str q28, [x21, x20]", 0x3cb46abc),
            ("str d28, [x23, x20]", 0xfc346afc),
            ("ldr q1, [x22, x20, lsl #4]", 0x3cf47ac1),
            ("ldr d1, [x21, x20, lsl #3]", 0xfc747aa1),
            ("cmp x20, #65536", 0xf140429f),
            ("cmp x10, #32768", 0xf140215f),
            ("cmp w20, #4096", 0x7140069f),
            ("cmp x10, x21", 0xeb15015f),
            ("fcmgt v25.4s, v27.4s, v26.4s", 0x6ebae779),
            ("fcmgt v22.4s, v17.4s, v24.4s", 0x6eb8e636),
            ("ins v27.s[1], w0", 0x4e0c1c1b),
            ("dup v27.4s, w10", 0x4e040d5b),
            ("and w0, w10, #7", 0x12000940),
        ];
        let mut failures = Vec::new();
        for (text, expected) in cases {
            let stmts = parse_asm(text).unwrap_or_else(|e| panic!("{}: {}", text, e));
            let Some(AsmStatement::Instruction { mnemonic, operands, raw_operands }) =
                stmts.into_iter().find(|s| matches!(s, AsmStatement::Instruction { .. }))
            else {
                panic!("{}: not parsed as an instruction", text)
            };
            match encode_instruction(&mnemonic, &operands, &raw_operands) {
                Ok(EncodeResult::Word(w)) if w == expected => {}
                Ok(EncodeResult::Word(w)) => failures.push(format!("{text}: got {w:#010x}, want {expected:#010x}")),
                Ok(_) => failures.push(format!("{text}: not a single word")),
                Err(e) => failures.push(format!("{text}: {e}")),
            }
        }
        assert!(failures.is_empty(), "\n{}", failures.join("\n"));
    }

    /// NEON forms the vector-extension codegen emits (whole-vector ops on
    /// every arrangement, dup from a GPR, lane moves, q/d loads and stores),
    /// checked against encodings from clang/LLVM.
    #[test]
    fn test_vector_instruction_forms_match_llvm() {
        let cases = [
            ("dup v1.4s, w0", 0x4e040c01u32),
            ("add v27.4s, v0.4s, v1.4s", 0x4ea1841b),
            ("fmul v27.4s, v0.4s, v1.4s", 0x6e21dc1b),
            ("ins v26.b[0], w0", 0x4e011c1a),
            ("dup v1.16b, w0", 0x4e010c01),
            ("mul v28.16b, v26.16b, v1.16b", 0x4e219f5c),
            ("orr v27.16b, v28.16b, v28.16b", 0x4ebc1f9b),
            ("add v28.16b, v27.16b, v25.16b", 0x4e39877c),
            ("sub v28.16b, v27.16b, v25.16b", 0x6e39877c),
            ("and v28.16b, v27.16b, v25.16b", 0x4e391f7c),
            ("eor v28.16b, v27.16b, v25.16b", 0x6e391f7c),
            ("sshl v28.16b, v27.16b, v24.16b", 0x4e38477c),
            ("neg v1.16b, v23.16b", 0x6e20bae1),
            ("cmeq v28.16b, v27.16b, v25.16b", 0x6e398f7c),
            ("mvn v28.16b, v28.16b", 0x6e205b9c),
            ("cmgt v28.16b, v25.16b, v27.16b", 0x4e3b373c),
            ("cmge v28.16b, v25.16b, v27.16b", 0x4e3b3f3c),
            ("ushl v28.16b, v21.16b, v1.16b", 0x6e2146bc),
            ("cmhi v28.16b, v1.16b, v21.16b", 0x6e35343c),
            ("cmhs v28.16b, v1.16b, v21.16b", 0x6e353c3c),
            ("dup v1.8h, w0", 0x4e020c01),
            ("mul v28.8h, v0.8h, v1.8h", 0x4e619c1c),
            ("add v28.8h, v0.8h, v1.8h", 0x4e61841c),
            ("sub v28.8h, v0.8h, v1.8h", 0x6e61841c),
            ("sshl v28.8h, v0.8h, v1.8h", 0x4e61441c),
            ("neg v1.8h, v1.8h", 0x6e60b821),
            ("cmeq v28.8h, v0.8h, v1.8h", 0x6e618c1c),
            ("cmgt v28.8h, v1.8h, v0.8h", 0x4e60343c),
            ("cmge v28.8h, v1.8h, v0.8h", 0x4e603c3c),
            ("ushl v28.8h, v0.8h, v1.8h", 0x6e61441c),
            ("cmhi v28.8h, v1.8h, v0.8h", 0x6e60343c),
            ("cmhs v28.8h, v1.8h, v0.8h", 0x6e603c3c),
            ("mul v28.4s, v0.4s, v1.4s", 0x4ea19c1c),
            ("sub v28.4s, v0.4s, v1.4s", 0x6ea1841c),
            ("sshl v28.4s, v0.4s, v1.4s", 0x4ea1441c),
            ("neg v1.4s, v1.4s", 0x6ea0b821),
            ("cmeq v28.4s, v0.4s, v1.4s", 0x6ea18c1c),
            ("cmgt v28.4s, v1.4s, v0.4s", 0x4ea0343c),
            ("cmge v28.4s, v1.4s, v0.4s", 0x4ea03c3c),
            ("ushl v28.4s, v0.4s, v1.4s", 0x6ea1441c),
            ("cmhi v28.4s, v1.4s, v0.4s", 0x6ea0343c),
            ("cmhs v28.4s, v1.4s, v0.4s", 0x6ea03c3c),
            ("add v28.2d, v0.2d, v1.2d", 0x4ee1841c),
            ("sub v28.2d, v0.2d, v1.2d", 0x6ee1841c),
            ("sshl v28.2d, v0.2d, v1.2d", 0x4ee1441c),
            ("neg v1.2d, v1.2d", 0x6ee0b821),
            ("dup v1.2d, x0", 0x4e080c01),
            ("cmeq v28.2d, v0.2d, v1.2d", 0x6ee18c1c),
            ("cmgt v28.2d, v1.2d, v0.2d", 0x4ee0343c),
            ("cmge v28.2d, v1.2d, v0.2d", 0x4ee03c3c),
            ("ushl v28.2d, v0.2d, v1.2d", 0x6ee1441c),
            ("cmhi v28.2d, v1.2d, v0.2d", 0x6ee0343c),
            ("cmhs v28.2d, v1.2d, v0.2d", 0x6ee03c3c),
            ("fadd v28.4s, v0.4s, v1.4s", 0x4e21d41c),
            ("fsub v28.4s, v0.4s, v1.4s", 0x4ea1d41c),
            ("fdiv v28.4s, v0.4s, v1.4s", 0x6e21fc1c),
            ("fcmeq v28.4s, v0.4s, v1.4s", 0x4e21e41c),
            ("fcmgt v28.4s, v1.4s, v0.4s", 0x6ea0e43c),
            ("fcmge v28.4s, v1.4s, v0.4s", 0x6e20e43c),
            ("fneg v28.4s, v0.4s", 0x6ea0f81c),
            ("fmul v28.2d, v0.2d, v1.2d", 0x6e61dc1c),
            ("fadd v28.2d, v0.2d, v1.2d", 0x4e61d41c),
            ("fsub v28.2d, v0.2d, v1.2d", 0x4ee1d41c),
            ("fdiv v28.2d, v0.2d, v1.2d", 0x6e61fc1c),
            ("fcmeq v28.2d, v0.2d, v1.2d", 0x4e61e41c),
            ("fcmgt v28.2d, v1.2d, v0.2d", 0x6ee0e43c),
            ("fcmge v28.2d, v1.2d, v0.2d", 0x6e60e43c),
            ("fneg v28.2d, v0.2d", 0x6ee0f81c),
            ("ins v27.s[0], w0", 0x4e041c1b),
            ("ins v22.d[0], x0", 0x4e081c16),
            ("add v28.8b, v0.8b, v1.8b", 0x0e21841c),
            ("mul v28.4h, v0.4h, v1.4h", 0x0e619c1c),
            ("fadd v28.2s, v0.2s, v1.2s", 0x0e21d41c),
            ("fcmgt v28.2s, v1.2s, v0.2s", 0x2ea0e43c),
            ("cmhi v28.4h, v1.4h, v0.4h", 0x2e60343c),
            ("dup v1.2s, w0", 0x0e040c01),
            ("dup v1.8b, w0", 0x0e010c01),
            ("dup v1.4h, w0", 0x0e020c01),
            ("neg v1.2s, v1.2s", 0x2ea0b821),
            ("ushl v28.2s, v0.2s, v1.2s", 0x2ea1441c),
            ("orr v20.8b, v28.8b, v28.8b", 0x0ebc1f94),
            ("mvn v28.8b, v28.8b", 0x2e205b9c),
            ("and v28.8b, v0.8b, v1.8b", 0x0e211c1c),
            ("dup s1, v26.s[1]", 0x5e0c0741),
            ("dup d3, v27.d[1]", 0x5e180763),
            ("dup s9, v0.s[3]", 0x5e1c0409),
            ("dup h2, v5.h[7]", 0x5e1e04a2),
            ("umov w0, v27.s[1]", 0x0e0c3f60),
            ("umov x0, v27.d[1]", 0x4e183f60),
            ("umov w0, v27.b[3]", 0x0e073f60),
            ("umov w0, v27.h[2]", 0x0e0a3f60),
            ("ins v27.h[1], w0", 0x4e061c1b),
            ("ins v21.d[1], x0", 0x4e181c15),
            ("fmla v0.4s, v1.4s, v2.s[0]", 0x4f821020),
            ("fmls v0.4s, v1.4s, v2.s[0]", 0x4f825020),
            ("fmul v0.4s, v1.4s, v2.s[0]", 0x4f829020),
            ("fmla v0.2s, v1.2s, v2.s[3]", 0x0fa21820),
            ("fmul v0.2d, v1.2d, v2.d[1]", 0x4fc29820),
            ("fmla v27.4s, v28.4s, v20.s[0]", 0x4f94139b),
            ("fmul v28.4s, v29.4s, v20.s[0]", 0x4f9493bc),
            ("fsqrt v0.4s, v1.4s", 0x6ea1f820),
            ("dup v0.4s, v1.s[0]", 0x4e040420),
            ("ld1 {v0.d}[1], [x9]", 0x4d408520),
            ("ld1 {v0.s}[3], [x9]", 0x4d409120),
            ("uzp1 v1.4s, v0.4s, v2.4s", 0x4e821801),
            ("uzp2 v3.4s, v0.4s, v2.4s", 0x4e825803),
            ("sxtb x0, w0", 0x93401c00),
            ("sxth x0, w0", 0x93403c00),
            ("ldr q27, [sp, #384]", 0x3dc063fb),
            ("str q28, [x22]", 0x3d8002dc),
            ("ldr q1, [x26, x10]", 0x3cea6b41),
            ("ldr d26, [x0]", 0xfd40001a),
            ("str d27, [sp, #16]", 0xfd000bfb),
            ("ldr q0, [x0]", 0x3dc00000),
            ("str q27, [x29, #32]", 0x3d800bbb),
        ];
        let mut failures = Vec::new();
        for (text, expected) in cases {
            let stmts = parse_asm(text).unwrap_or_else(|e| panic!("{}: {}", text, e));
            let Some(AsmStatement::Instruction { mnemonic, operands, raw_operands }) =
                stmts.into_iter().find(|s| matches!(s, AsmStatement::Instruction { .. }))
            else {
                panic!("{}: not parsed as an instruction", text)
            };
            match encode_instruction(&mnemonic, &operands, &raw_operands) {
                Ok(EncodeResult::Word(w)) if w == expected => {}
                Ok(EncodeResult::Word(w)) => failures.push(format!("{}: got {:#010x}, want {:#010x}", text, w, expected)),
                other => failures.push(format!("{}: unexpected encoding {:?}", text, other.map(|_| ()))),
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    /// Global addresses with a constant offset folded into the relocation
    /// addend (peephole `fold_offset_into_global_addr`). Words match LLVM's
    /// unrelocated encodings.
    #[test]
    fn test_global_addr_offset_relocations() {
        let cases = [
            ("adrp x14, rays+512", 0x9000000eu32, true),
            ("add x14, x14, :lo12:rays+512", 0x910001ce, false),
        ];
        for (text, expected, is_adrp) in cases {
            let stmts = parse_asm(text).unwrap_or_else(|e| panic!("{}: {}", text, e));
            let Some(AsmStatement::Instruction { mnemonic, operands, raw_operands }) =
                stmts.into_iter().find(|s| matches!(s, AsmStatement::Instruction { .. }))
            else {
                panic!("{}: not parsed as an instruction", text)
            };
            match encode_instruction(&mnemonic, &operands, &raw_operands) {
                Ok(EncodeResult::WordWithReloc { word, reloc }) => {
                    assert_eq!(word, expected, "{}: got {:#010x}", text, word);
                    assert_eq!(reloc.symbol, "rays", "{}", text);
                    assert_eq!(reloc.addend, 512, "{}", text);
                    if is_adrp {
                        assert!(matches!(reloc.reloc_type, RelocType::AdrpPage21), "{}", text);
                    } else {
                        assert!(matches!(reloc.reloc_type, RelocType::AddAbsLo12), "{}", text);
                    }
                }
                other => panic!("{}: unexpected encoding {:?}", text, other.map(|_| ())),
            }
        }
    }

    /// Encode one instruction to a word.
    fn encode_word(text: &str) -> Result<u32, String> {
        for stmt in parse_asm(text)? {
            if let AsmStatement::Instruction { mnemonic, operands, raw_operands } = stmt {
                return match encode_instruction(&mnemonic, &operands, &raw_operands)? {
                    EncodeResult::Word(w) => Ok(w),
                    _ => Err("not a single word".to_string()),
                };
            }
        }
        Err("not parsed as an instruction".to_string())
    }

    /// Check each instruction against its expected word, reporting all failures.
    fn assert_words(cases: &[(&str, u32)]) {
        let mut failures = Vec::new();
        for (text, expected) in cases.iter().copied() {
            match encode_word(text) {
                Ok(w) if w == expected => {}
                Ok(w) => failures.push(format!("{text}: got {w:#010x}, want {expected:#010x}")),
                Err(e) => failures.push(format!("{text}: {e}")),
            }
        }
        assert!(failures.is_empty(), "\n{}", failures.join("\n"));
    }

    /// Every operand form include/arm_neon.h uses of the AdvSIMD mnemonics
    /// that share vector/scalar encoders, plus the x-register forms of smov.
    /// Lanes and shifts are sampled at both ends and the middle of their
    /// range. Expected words come from clang/LLVM.
    #[test]
    fn test_arm_neon_header_forms_match_llvm() {
        let cases = [
            ("fabd v0.2d, v1.2d, v2.2d", 0x6ee2d420u32),
            ("fabd v31.2d, v30.2d, v29.2d", 0x6efdd7df),
            ("fabd v0.2s, v1.2s, v2.2s", 0x2ea2d420),
            ("fabd v31.2s, v30.2s, v29.2s", 0x2ebdd7df),
            ("fabd v0.4s, v1.4s, v2.4s", 0x6ea2d420),
            ("fabd v31.4s, v30.4s, v29.4s", 0x6ebdd7df),
            ("fabd d0, d1, d2", 0x7ee2d420),
            ("fabd d31, d30, d29", 0x7efdd7df),
            ("fabd s0, s1, s2", 0x7ea2d420),
            ("fabd s31, s30, s29", 0x7ebdd7df),
            ("fcvtxn v0.2s, v1.2d", 0x2e616820),
            ("fcvtxn v31.2s, v30.2d", 0x2e616bdf),
            ("fcvtxn s0, d1", 0x7e616820),
            ("fcvtxn s31, d30", 0x7e616bdf),
            ("fcvtxn2 v0.4s, v2.2d", 0x6e616840),
            ("fcvtxn2 v31.4s, v29.2d", 0x6e616bbf),
            ("fmaxnmp v0.2d, v1.2d, v2.2d", 0x6e62c420),
            ("fmaxnmp v31.2d, v30.2d, v29.2d", 0x6e7dc7df),
            ("fmaxnmp v0.2s, v1.2s, v2.2s", 0x2e22c420),
            ("fmaxnmp v31.2s, v30.2s, v29.2s", 0x2e3dc7df),
            ("fmaxnmp v0.4s, v1.4s, v2.4s", 0x6e22c420),
            ("fmaxnmp v31.4s, v30.4s, v29.4s", 0x6e3dc7df),
            ("fmaxnmp d0, v1.2d", 0x7e70c820),
            ("fmaxnmp d31, v30.2d", 0x7e70cbdf),
            ("fmaxnmp s0, v1.2s", 0x7e30c820),
            ("fmaxnmp s31, v30.2s", 0x7e30cbdf),
            ("fmaxnmv s0, v1.4s", 0x6e30c820),
            ("fmaxnmv s31, v30.4s", 0x6e30cbdf),
            ("fmaxp v0.2d, v1.2d, v2.2d", 0x6e62f420),
            ("fmaxp v31.2d, v30.2d, v29.2d", 0x6e7df7df),
            ("fmaxp v0.2s, v1.2s, v2.2s", 0x2e22f420),
            ("fmaxp v31.2s, v30.2s, v29.2s", 0x2e3df7df),
            ("fmaxp v0.4s, v1.4s, v2.4s", 0x6e22f420),
            ("fmaxp v31.4s, v30.4s, v29.4s", 0x6e3df7df),
            ("fmaxp d0, v1.2d", 0x7e70f820),
            ("fmaxp d31, v30.2d", 0x7e70fbdf),
            ("fmaxp s0, v1.2s", 0x7e30f820),
            ("fmaxp s31, v30.2s", 0x7e30fbdf),
            ("fmaxv s0, v1.4s", 0x6e30f820),
            ("fmaxv s31, v30.4s", 0x6e30fbdf),
            ("fminnmp v0.2d, v1.2d, v2.2d", 0x6ee2c420),
            ("fminnmp v31.2d, v30.2d, v29.2d", 0x6efdc7df),
            ("fminnmp v0.2s, v1.2s, v2.2s", 0x2ea2c420),
            ("fminnmp v31.2s, v30.2s, v29.2s", 0x2ebdc7df),
            ("fminnmp v0.4s, v1.4s, v2.4s", 0x6ea2c420),
            ("fminnmp v31.4s, v30.4s, v29.4s", 0x6ebdc7df),
            ("fminnmp d0, v1.2d", 0x7ef0c820),
            ("fminnmp d31, v30.2d", 0x7ef0cbdf),
            ("fminnmp s0, v1.2s", 0x7eb0c820),
            ("fminnmp s31, v30.2s", 0x7eb0cbdf),
            ("fminnmv s0, v1.4s", 0x6eb0c820),
            ("fminnmv s31, v30.4s", 0x6eb0cbdf),
            ("fminp v0.2d, v1.2d, v2.2d", 0x6ee2f420),
            ("fminp v31.2d, v30.2d, v29.2d", 0x6efdf7df),
            ("fminp v0.2s, v1.2s, v2.2s", 0x2ea2f420),
            ("fminp v31.2s, v30.2s, v29.2s", 0x2ebdf7df),
            ("fminp v0.4s, v1.4s, v2.4s", 0x6ea2f420),
            ("fminp v31.4s, v30.4s, v29.4s", 0x6ebdf7df),
            ("fminp d0, v1.2d", 0x7ef0f820),
            ("fminp d31, v30.2d", 0x7ef0fbdf),
            ("fminp s0, v1.2s", 0x7eb0f820),
            ("fminp s31, v30.2s", 0x7eb0fbdf),
            ("fminv s0, v1.4s", 0x6eb0f820),
            ("fminv s31, v30.4s", 0x6eb0fbdf),
            ("fmulx v0.2d, v1.2d, v2.2d", 0x4e62dc20),
            ("fmulx v31.2d, v30.2d, v29.2d", 0x4e7ddfdf),
            ("fmulx v0.2d, v1.2d, v2.d[0]", 0x6fc29020),
            ("fmulx v31.2d, v30.2d, v29.d[0]", 0x6fdd93df),
            ("fmulx v0.2d, v1.2d, v2.d[1]", 0x6fc29820),
            ("fmulx v31.2d, v30.2d, v29.d[1]", 0x6fdd9bdf),
            ("fmulx v0.2s, v1.2s, v2.2s", 0x0e22dc20),
            ("fmulx v31.2s, v30.2s, v29.2s", 0x0e3ddfdf),
            ("fmulx v0.2s, v1.2s, v2.s[0]", 0x2f829020),
            ("fmulx v31.2s, v30.2s, v29.s[0]", 0x2f9d93df),
            ("fmulx v0.2s, v1.2s, v2.s[2]", 0x2f829820),
            ("fmulx v31.2s, v30.2s, v29.s[3]", 0x2fbd9bdf),
            ("fmulx v0.4s, v1.4s, v2.4s", 0x4e22dc20),
            ("fmulx v31.4s, v30.4s, v29.4s", 0x4e3ddfdf),
            ("fmulx v0.4s, v1.4s, v2.s[0]", 0x6f829020),
            ("fmulx v31.4s, v30.4s, v29.s[0]", 0x6f9d93df),
            ("fmulx v0.4s, v1.4s, v2.s[2]", 0x6f829820),
            ("fmulx v31.4s, v30.4s, v29.s[3]", 0x6fbd9bdf),
            ("fmulx d0, d1, v2.d[0]", 0x7fc29020),
            ("fmulx d31, d30, v29.d[0]", 0x7fdd93df),
            ("fmulx d0, d1, v2.d[1]", 0x7fc29820),
            ("fmulx d31, d30, v29.d[1]", 0x7fdd9bdf),
            ("fmulx d0, d1, d2", 0x5e62dc20),
            ("fmulx d31, d30, d29", 0x5e7ddfdf),
            ("fmulx s0, s1, v2.s[0]", 0x7f829020),
            ("fmulx s31, s30, v29.s[0]", 0x7f9d93df),
            ("fmulx s0, s1, v2.s[2]", 0x7f829820),
            ("fmulx s31, s30, v29.s[3]", 0x7fbd9bdf),
            ("fmulx s0, s1, s2", 0x5e22dc20),
            ("fmulx s31, s30, s29", 0x5e3ddfdf),
            ("frecpe v0.2d, v1.2d", 0x4ee1d820),
            ("frecpe v31.2d, v30.2d", 0x4ee1dbdf),
            ("frecpe v0.2s, v1.2s", 0x0ea1d820),
            ("frecpe v31.2s, v30.2s", 0x0ea1dbdf),
            ("frecpe v0.4s, v1.4s", 0x4ea1d820),
            ("frecpe v31.4s, v30.4s", 0x4ea1dbdf),
            ("frecpe d0, d1", 0x5ee1d820),
            ("frecpe d31, d30", 0x5ee1dbdf),
            ("frecpe s0, s1", 0x5ea1d820),
            ("frecpe s31, s30", 0x5ea1dbdf),
            ("frsqrte v0.2d, v1.2d", 0x6ee1d820),
            ("frsqrte v31.2d, v30.2d", 0x6ee1dbdf),
            ("frsqrte v0.2s, v1.2s", 0x2ea1d820),
            ("frsqrte v31.2s, v30.2s", 0x2ea1dbdf),
            ("frsqrte v0.4s, v1.4s", 0x6ea1d820),
            ("frsqrte v31.4s, v30.4s", 0x6ea1dbdf),
            ("frsqrte d0, d1", 0x7ee1d820),
            ("frsqrte d31, d30", 0x7ee1dbdf),
            ("frsqrte s0, s1", 0x7ea1d820),
            ("frsqrte s31, s30", 0x7ea1dbdf),
            ("shll v0.2d, v1.2s, #32", 0x2ea13820),
            ("shll v31.2d, v30.2s, #32", 0x2ea13bdf),
            ("shll v0.4s, v1.4h, #16", 0x2e613820),
            ("shll v31.4s, v30.4h, #16", 0x2e613bdf),
            ("shll v0.8h, v1.8b, #8", 0x2e213820),
            ("shll v31.8h, v30.8b, #8", 0x2e213bdf),
            ("shll2 v0.2d, v1.4s, #32", 0x6ea13820),
            ("shll2 v31.2d, v30.4s, #32", 0x6ea13bdf),
            ("shll2 v0.4s, v1.8h, #16", 0x6e613820),
            ("shll2 v31.4s, v30.8h, #16", 0x6e613bdf),
            ("shll2 v0.8h, v1.16b, #8", 0x6e213820),
            ("shll2 v31.8h, v30.16b, #8", 0x6e213bdf),
            ("smov w0, v1.b[0]", 0x0e012c20),
            ("smov wzr, v30.b[0]", 0x0e012fdf),
            ("smov w0, v1.b[8]", 0x0e112c20),
            ("smov wzr, v30.b[15]", 0x0e1f2fdf),
            ("smov w0, v1.h[0]", 0x0e022c20),
            ("smov wzr, v30.h[0]", 0x0e022fdf),
            ("smov w0, v1.h[4]", 0x0e122c20),
            ("smov wzr, v30.h[7]", 0x0e1e2fdf),
            ("smov w0, v7.h[0]", 0x0e022ce0),
            ("smov wzr, v7.h[0]", 0x0e022cff),
            ("smov w2, v1.h[0]", 0x0e022c22),
            ("smov w29, v30.h[0]", 0x0e022fdd),
            ("sqshlu v0.16b, v1.16b, #0", 0x6f086420),
            ("sqshlu v31.16b, v30.16b, #0", 0x6f0867df),
            ("sqshlu v0.16b, v1.16b, #4", 0x6f0c6420),
            ("sqshlu v31.16b, v30.16b, #7", 0x6f0f67df),
            ("sqshlu v0.2d, v1.2d, #0", 0x6f406420),
            ("sqshlu v31.2d, v30.2d, #0", 0x6f4067df),
            ("sqshlu v0.2d, v1.2d, #32", 0x6f606420),
            ("sqshlu v31.2d, v30.2d, #63", 0x6f7f67df),
            ("sqshlu v0.2s, v1.2s, #0", 0x2f206420),
            ("sqshlu v31.2s, v30.2s, #0", 0x2f2067df),
            ("sqshlu v0.2s, v1.2s, #16", 0x2f306420),
            ("sqshlu v31.2s, v30.2s, #31", 0x2f3f67df),
            ("sqshlu v0.4h, v1.4h, #0", 0x2f106420),
            ("sqshlu v31.4h, v30.4h, #0", 0x2f1067df),
            ("sqshlu v0.4h, v1.4h, #8", 0x2f186420),
            ("sqshlu v31.4h, v30.4h, #15", 0x2f1f67df),
            ("sqshlu v0.4s, v1.4s, #0", 0x6f206420),
            ("sqshlu v31.4s, v30.4s, #0", 0x6f2067df),
            ("sqshlu v0.4s, v1.4s, #16", 0x6f306420),
            ("sqshlu v31.4s, v30.4s, #31", 0x6f3f67df),
            ("sqshlu v0.8b, v1.8b, #0", 0x2f086420),
            ("sqshlu v31.8b, v30.8b, #0", 0x2f0867df),
            ("sqshlu v0.8b, v1.8b, #4", 0x2f0c6420),
            ("sqshlu v31.8b, v30.8b, #7", 0x2f0f67df),
            ("sqshlu v0.8h, v1.8h, #0", 0x6f106420),
            ("sqshlu v31.8h, v30.8h, #0", 0x6f1067df),
            ("sqshlu v0.8h, v1.8h, #8", 0x6f186420),
            ("sqshlu v31.8h, v30.8h, #15", 0x6f1f67df),
            ("sqshlu b1, b1, #0", 0x7f086421),
            ("sqshlu b30, b30, #0", 0x7f0867de),
            ("sqshlu b1, b1, #4", 0x7f0c6421),
            ("sqshlu b30, b30, #7", 0x7f0f67de),
            ("sqshlu d0, d1, #0", 0x7f406420),
            ("sqshlu d31, d30, #0", 0x7f4067df),
            ("sqshlu d0, d1, #32", 0x7f606420),
            ("sqshlu d31, d30, #63", 0x7f7f67df),
            ("sqshlu d1, d1, #0", 0x7f406421),
            ("sqshlu d30, d30, #0", 0x7f4067de),
            ("sqshlu d1, d1, #32", 0x7f606421),
            ("sqshlu d30, d30, #63", 0x7f7f67de),
            ("sqshlu h1, h1, #0", 0x7f106421),
            ("sqshlu h30, h30, #0", 0x7f1067de),
            ("sqshlu h1, h1, #8", 0x7f186421),
            ("sqshlu h30, h30, #15", 0x7f1f67de),
            ("sqshlu s1, s1, #0", 0x7f206421),
            ("sqshlu s30, s30, #0", 0x7f2067de),
            ("sqshlu s1, s1, #16", 0x7f306421),
            ("sqshlu s30, s30, #31", 0x7f3f67de),
            ("suqadd v0.16b, v1.16b", 0x4e203820),
            ("suqadd v31.16b, v30.16b", 0x4e203bdf),
            ("suqadd v0.2d, v1.2d", 0x4ee03820),
            ("suqadd v31.2d, v30.2d", 0x4ee03bdf),
            ("suqadd v0.2s, v1.2s", 0x0ea03820),
            ("suqadd v31.2s, v30.2s", 0x0ea03bdf),
            ("suqadd v0.4h, v1.4h", 0x0e603820),
            ("suqadd v31.4h, v30.4h", 0x0e603bdf),
            ("suqadd v0.4s, v1.4s", 0x4ea03820),
            ("suqadd v31.4s, v30.4s", 0x4ea03bdf),
            ("suqadd v0.8b, v1.8b", 0x0e203820),
            ("suqadd v31.8b, v30.8b", 0x0e203bdf),
            ("suqadd v0.8h, v1.8h", 0x4e603820),
            ("suqadd v31.8h, v30.8h", 0x4e603bdf),
            ("suqadd b1, b2", 0x5e203841),
            ("suqadd b30, b29", 0x5e203bbe),
            ("suqadd d0, d1", 0x5ee03820),
            ("suqadd d31, d30", 0x5ee03bdf),
            ("suqadd d1, d2", 0x5ee03841),
            ("suqadd d30, d29", 0x5ee03bbe),
            ("suqadd h1, h2", 0x5e603841),
            ("suqadd h30, h29", 0x5e603bbe),
            ("suqadd s1, s2", 0x5ea03841),
            ("suqadd s30, s29", 0x5ea03bbe),
            ("urecpe v0.2s, v1.2s", 0x0ea1c820),
            ("urecpe v31.2s, v30.2s", 0x0ea1cbdf),
            ("urecpe v0.4s, v1.4s", 0x4ea1c820),
            ("urecpe v31.4s, v30.4s", 0x4ea1cbdf),
            ("ursqrte v0.2s, v1.2s", 0x2ea1c820),
            ("ursqrte v31.2s, v30.2s", 0x2ea1cbdf),
            ("ursqrte v0.4s, v1.4s", 0x6ea1c820),
            ("ursqrte v31.4s, v30.4s", 0x6ea1cbdf),
            ("usqadd v0.16b, v1.16b", 0x6e203820),
            ("usqadd v31.16b, v30.16b", 0x6e203bdf),
            ("usqadd v0.2d, v1.2d", 0x6ee03820),
            ("usqadd v31.2d, v30.2d", 0x6ee03bdf),
            ("usqadd v0.2s, v1.2s", 0x2ea03820),
            ("usqadd v31.2s, v30.2s", 0x2ea03bdf),
            ("usqadd v0.4h, v1.4h", 0x2e603820),
            ("usqadd v31.4h, v30.4h", 0x2e603bdf),
            ("usqadd v0.4s, v1.4s", 0x6ea03820),
            ("usqadd v31.4s, v30.4s", 0x6ea03bdf),
            ("usqadd v0.8b, v1.8b", 0x2e203820),
            ("usqadd v31.8b, v30.8b", 0x2e203bdf),
            ("usqadd v0.8h, v1.8h", 0x6e603820),
            ("usqadd v31.8h, v30.8h", 0x6e603bdf),
            ("usqadd b1, b2", 0x7e203841),
            ("usqadd b30, b29", 0x7e203bbe),
            ("usqadd d0, d1", 0x7ee03820),
            ("usqadd d31, d30", 0x7ee03bdf),
            ("usqadd d1, d2", 0x7ee03841),
            ("usqadd d30, d29", 0x7ee03bbe),
            ("usqadd h1, h2", 0x7e603841),
            ("usqadd h30, h29", 0x7e603bbe),
            ("usqadd s1, s2", 0x7ea03841),
            ("usqadd s30, s29", 0x7ea03bbe),
            ("smov x0, v1.b[0]", 0x4e012c20),
            ("smov xzr, v30.b[0]", 0x4e012fdf),
            ("smov x0, v1.b[8]", 0x4e112c20),
            ("smov xzr, v30.b[15]", 0x4e1f2fdf),
            ("smov x0, v1.h[0]", 0x4e022c20),
            ("smov xzr, v30.h[0]", 0x4e022fdf),
            ("smov x0, v1.h[4]", 0x4e122c20),
            ("smov xzr, v30.h[7]", 0x4e1e2fdf),
            ("smov x0, v1.s[0]", 0x4e042c20),
            ("smov xzr, v30.s[0]", 0x4e042fdf),
            ("smov x0, v1.s[2]", 0x4e142c20),
            ("smov xzr, v30.s[3]", 0x4e1c2fdf),
        ];
        assert_words(&cases);
    }

    /// Forms include/arm_neon.h uses that once assembled to wrong words or were
    /// rejected (addv, saddlp, mla by element, scalar saturating ops, ...), with
    /// the ends of each lane and shift range. Expected words come from clang/LLVM.
    #[test]
    fn test_arm_neon_header_regressions_match_llvm() {
        let cases = [
            ("abs d31, d30", 0x5ee0bbdfu32),
            ("addv b30, v30.16b", 0x4e31bbde),
            ("addv b30, v30.8b", 0x0e31bbde),
            ("addv h30, v30.4h", 0x0e71bbde),
            ("addv h30, v30.8h", 0x4e71bbde),
            ("addv s30, v30.4s", 0x4eb1bbde),
            ("cmeq d31, d30, #0", 0x5ee09bdf),
            ("cmgt d31, d31, d29", 0x5efd37ff),
            ("cmgt d31, d30, #0", 0x5ee08bdf),
            ("cmlt d31, d30, #0", 0x5ee0abdf),
            ("facge d31, d30, d29", 0x7e7defdf),
            ("facge s30, s30, s29", 0x7e3defde),
            ("facgt d31, d30, d29", 0x7efdefdf),
            ("facgt s30, s30, s29", 0x7ebdefde),
            ("fcmeq v31.2d, v30.2d, #0.0", 0x4ee0dbdf),
            ("fcmeq v31.2s, v30.2s, #0.0", 0x0ea0dbdf),
            ("fcmeq v31.4s, v30.4s, #0.0", 0x4ea0dbdf),
            ("fcmeq d31, d30, #0.0", 0x5ee0dbdf),
            ("fcmge v31.2d, v30.2d, #0.0", 0x6ee0cbdf),
            ("fcmge v31.2s, v30.2s, #0.0", 0x2ea0cbdf),
            ("fcmge v31.4s, v30.4s, #0.0", 0x6ea0cbdf),
            ("fcmge d31, d30, #0.0", 0x7ee0cbdf),
            ("fcmgt v31.2d, v30.2d, #0.0", 0x4ee0cbdf),
            ("fcmgt v31.2s, v30.2s, #0.0", 0x0ea0cbdf),
            ("fcmgt v31.4s, v30.4s, #0.0", 0x4ea0cbdf),
            ("fcmgt d31, d30, #0.0", 0x5ee0cbdf),
            ("fcmle v31.2d, v30.2d, #0.0", 0x6ee0dbdf),
            ("fcmle v31.2s, v30.2s, #0.0", 0x2ea0dbdf),
            ("fcmle v31.4s, v30.4s, #0.0", 0x6ea0dbdf),
            ("fcmle d31, d30, #0.0", 0x7ee0dbdf),
            ("fcmlt v31.2d, v30.2d, #0.0", 0x4ee0ebdf),
            ("fcmlt v31.2s, v30.2s, #0.0", 0x0ea0ebdf),
            ("fcmlt v31.4s, v30.4s, #0.0", 0x4ea0ebdf),
            ("fcmlt d31, d30, #0.0", 0x5ee0ebdf),
            ("fcmp d30, #0.0", 0x1e6023c8),
            ("fcmp s30, #0.0", 0x1e2023c8),
            ("fcvtas v31.2d, v30.2d", 0x4e61cbdf),
            ("fcvtas v31.2s, v30.2s", 0x0e21cbdf),
            ("fcvtas v31.4s, v30.4s", 0x4e21cbdf),
            ("fcvtas d31, d30", 0x5e61cbdf),
            ("fcvtau v31.2d, v30.2d", 0x6e61cbdf),
            ("fcvtau v31.2s, v30.2s", 0x2e21cbdf),
            ("fcvtau v31.4s, v30.4s", 0x6e21cbdf),
            ("fcvtau d31, d30", 0x7e61cbdf),
            ("fcvtms v31.2d, v30.2d", 0x4e61bbdf),
            ("fcvtms v31.2s, v30.2s", 0x0e21bbdf),
            ("fcvtms v31.4s, v30.4s", 0x4e21bbdf),
            ("fcvtms d31, d30", 0x5e61bbdf),
            ("fcvtmu v31.2d, v30.2d", 0x6e61bbdf),
            ("fcvtmu v31.2s, v30.2s", 0x2e21bbdf),
            ("fcvtmu v31.4s, v30.4s", 0x6e21bbdf),
            ("fcvtmu d31, d30", 0x7e61bbdf),
            ("fcvtns v31.2d, v30.2d", 0x4e61abdf),
            ("fcvtns v31.2s, v30.2s", 0x0e21abdf),
            ("fcvtns v31.4s, v30.4s", 0x4e21abdf),
            ("fcvtns d31, d30", 0x5e61abdf),
            ("fcvtnu v31.2d, v30.2d", 0x6e61abdf),
            ("fcvtnu v31.2s, v30.2s", 0x2e21abdf),
            ("fcvtnu v31.4s, v30.4s", 0x6e21abdf),
            ("fcvtnu d31, d30", 0x7e61abdf),
            ("fcvtps v31.2d, v30.2d", 0x4ee1abdf),
            ("fcvtps v31.2s, v30.2s", 0x0ea1abdf),
            ("fcvtps v31.4s, v30.4s", 0x4ea1abdf),
            ("fcvtps d31, d30", 0x5ee1abdf),
            ("fcvtpu v31.2d, v30.2d", 0x6ee1abdf),
            ("fcvtpu v31.2s, v30.2s", 0x2ea1abdf),
            ("fcvtpu v31.4s, v30.4s", 0x6ea1abdf),
            ("fcvtpu d31, d30", 0x7ee1abdf),
            ("fcvtzs v31.2d, v30.2d, #1", 0x4f7fffdf),
            ("fcvtzs v16.2d, v0.2d, #64", 0x4f40fc10),
            ("fcvtzs v31.2s, v30.2s, #1", 0x0f3fffdf),
            ("fcvtzs v16.2s, v0.2s, #32", 0x0f20fc10),
            ("fcvtzs v31.4s, v30.4s, #1", 0x4f3fffdf),
            ("fcvtzs v16.4s, v0.4s, #32", 0x4f20fc10),
            ("fcvtzs d31, d30", 0x5ee1bbdf),
            ("fcvtzs d31, d30, #1", 0x5f7fffdf),
            ("fcvtzs d0, d0, #64", 0x5f40fc00),
            ("fcvtzs s30, s30, #1", 0x5f3fffde),
            ("fcvtzs s0, s0, #32", 0x5f20fc00),
            ("fcvtzu v31.2d, v30.2d, #1", 0x6f7fffdf),
            ("fcvtzu v16.2d, v0.2d, #64", 0x6f40fc10),
            ("fcvtzu v31.2s, v30.2s, #1", 0x2f3fffdf),
            ("fcvtzu v16.2s, v0.2s, #32", 0x2f20fc10),
            ("fcvtzu v31.4s, v30.4s, #1", 0x6f3fffdf),
            ("fcvtzu v16.4s, v0.4s, #32", 0x6f20fc10),
            ("fcvtzu d31, d30", 0x7ee1bbdf),
            ("fcvtzu d31, d30, #1", 0x7f7fffdf),
            ("fcvtzu d0, d0, #64", 0x7f40fc00),
            ("fcvtzu s30, s30, #1", 0x7f3fffde),
            ("fcvtzu s0, s0, #32", 0x7f20fc00),
            ("fmla d31, d30, v29.d[0]", 0x5fdd13df),
            ("fmla d16, d0, v8.d[1]", 0x5fc81810),
            ("fmla s31, s29, v28.s[0]", 0x5f9c13bf),
            ("fmla s16, s8, v31.s[3]", 0x5fbf1910),
            ("fmls d31, d30, v29.d[0]", 0x5fdd53df),
            ("fmls d16, d0, v8.d[1]", 0x5fc85810),
            ("fmls s31, s29, v28.s[0]", 0x5f9c53bf),
            ("fmls s16, s8, v31.s[3]", 0x5fbf5910),
            ("fmul d31, d30, v29.d[0]", 0x5fdd93df),
            ("fmul d16, d0, v8.d[1]", 0x5fc89810),
            ("fmul s31, s30, v29.s[0]", 0x5f9d93df),
            ("fmul s16, s0, v8.s[3]", 0x5fa89810),
            ("frecps d31, d30, d29", 0x5e7dffdf),
            ("frecps s31, s30, s29", 0x5e3dffdf),
            ("frsqrts d31, d30, d29", 0x5efdffdf),
            ("frsqrts s31, s30, s29", 0x5ebdffdf),
            ("ld2r { v16.16b, v17.16b }, [x29]", 0x4d60c3b0),
            ("ld2r { v16.1d, v17.1d }, [x29]", 0x0d60cfb0),
            ("ld2r { v16.2d, v17.2d }, [x29]", 0x4d60cfb0),
            ("ld2r { v16.2s, v17.2s }, [x29]", 0x0d60cbb0),
            ("ld2r { v16.4h, v17.4h }, [x29]", 0x0d60c7b0),
            ("ld2r { v16.4s, v17.4s }, [x29]", 0x4d60cbb0),
            ("ld2r { v16.8b, v17.8b }, [x29]", 0x0d60c3b0),
            ("ld2r { v16.8h, v17.8h }, [x29]", 0x4d60c7b0),
            ("ld4r { v16.16b, v17.16b, v18.16b, v19.16b }, [x27]", 0x4d60e370),
            ("ld4r { v16.1d, v17.1d, v18.1d, v19.1d }, [x27]", 0x0d60ef70),
            ("ld4r { v16.2d, v17.2d, v18.2d, v19.2d }, [x27]", 0x4d60ef70),
            ("ld4r { v16.2s, v17.2s, v18.2s, v19.2s }, [x27]", 0x0d60eb70),
            ("ld4r { v16.4h, v17.4h, v18.4h, v19.4h }, [x27]", 0x0d60e770),
            ("ld4r { v16.4s, v17.4s, v18.4s, v19.4s }, [x27]", 0x4d60eb70),
            ("ld4r { v16.8b, v17.8b, v18.8b, v19.8b }, [x27]", 0x0d60e370),
            ("ld4r { v16.8h, v17.8h, v18.8h, v19.8h }, [x27]", 0x4d60e770),
            ("mla v31.2s, v30.2s, v29.s[0]", 0x2f9d03df),
            ("mla v16.2s, v0.2s, v8.s[3]", 0x2fa80810),
            ("mla v31.4h, v30.4h, v7.h[0]", 0x2f4703df),
            ("mla v16.4h, v0.4h, v7.h[7]", 0x2f770810),
            ("mla v31.4s, v30.4s, v29.s[0]", 0x6f9d03df),
            ("mla v16.4s, v0.4s, v8.s[3]", 0x6fa80810),
            ("mla v31.8h, v30.8h, v7.h[0]", 0x6f4703df),
            ("mla v16.8h, v0.8h, v7.h[7]", 0x6f770810),
            ("mls v31.2s, v30.2s, v29.s[0]", 0x2f9d43df),
            ("mls v16.2s, v0.2s, v8.s[3]", 0x2fa84810),
            ("mls v31.4h, v30.4h, v7.h[0]", 0x2f4743df),
            ("mls v16.4h, v0.4h, v7.h[7]", 0x2f774810),
            ("mls v31.4s, v30.4s, v29.s[0]", 0x6f9d43df),
            ("mls v16.4s, v0.4s, v8.s[3]", 0x6fa84810),
            ("mls v31.8h, v30.8h, v7.h[0]", 0x6f4743df),
            ("mls v16.8h, v0.8h, v7.h[7]", 0x6f774810),
            ("mov d31, v30.d[0]", 0x5e0807df),
            ("mov d16, v0.d[1]", 0x5e180410),
            ("mov s31, v30.s[0]", 0x5e0407df),
            ("mov s16, v0.s[3]", 0x5e1c0410),
            ("pmull v31.8h, v30.8b, v29.8b", 0x0e3de3df),
            ("pmull2 v31.8h, v30.16b, v29.16b", 0x4e3de3df),
            ("sadalp v31.1d, v30.2s", 0x0ea06bdf),
            ("sadalp v31.2d, v30.4s", 0x4ea06bdf),
            ("sadalp v31.2s, v30.4h", 0x0e606bdf),
            ("sadalp v31.4h, v30.8b", 0x0e206bdf),
            ("sadalp v31.4s, v30.8h", 0x4e606bdf),
            ("sadalp v31.8h, v30.16b", 0x4e206bdf),
            ("saddlp v31.1d, v30.2s", 0x0ea02bdf),
            ("saddlp v31.2d, v30.4s", 0x4ea02bdf),
            ("saddlp v31.2s, v30.4h", 0x0e602bdf),
            ("saddlp v31.4h, v30.8b", 0x0e202bdf),
            ("saddlp v31.4s, v30.8h", 0x4e602bdf),
            ("saddlp v31.8h, v30.16b", 0x4e202bdf),
            ("saddw v31.2d, v30.2d, v29.2s", 0x0ebd13df),
            ("saddw v31.4s, v30.4s, v29.4h", 0x0e7d13df),
            ("saddw v31.8h, v30.8h, v29.8b", 0x0e3d13df),
            ("saddw2 v31.2d, v30.2d, v29.4s", 0x4ebd13df),
            ("saddw2 v31.4s, v30.4s, v29.8h", 0x4e7d13df),
            ("saddw2 v31.8h, v30.8h, v29.16b", 0x4e3d13df),
            ("scvtf v31.2d, v30.2d, #1", 0x4f7fe7df),
            ("scvtf v16.2d, v0.2d, #64", 0x4f40e410),
            ("scvtf v31.2s, v30.2s, #1", 0x0f3fe7df),
            ("scvtf v16.2s, v0.2s, #32", 0x0f20e410),
            ("scvtf v31.4s, v30.4s, #1", 0x4f3fe7df),
            ("scvtf v16.4s, v0.4s, #32", 0x4f20e410),
            ("scvtf d31, d31, #1", 0x5f7fe7ff),
            ("scvtf d16, d0, #64", 0x5f40e410),
            ("scvtf s31, s31, #1", 0x5f3fe7ff),
            ("scvtf s16, s16, #32", 0x5f20e610),
            ("sli d30, d29, #0", 0x7f4057be),
            ("sli d0, d8, #63", 0x7f7f5500),
            ("sqadd b30, b30, b29", 0x5e3d0fde),
            ("sqadd d31, d30, d29", 0x5efd0fdf),
            ("sqadd h30, h30, h29", 0x5e7d0fde),
            ("sqadd s30, s30, s29", 0x5ebd0fde),
            ("sqdmlal d30, s29, v28.s[0]", 0x5f9c33be),
            ("sqdmlal d0, s8, v31.s[3]", 0x5fbf3900),
            ("sqdmlal d30, s29, s28", 0x5ebc93be),
            ("sqdmlal s29, h30, v7.h[0]", 0x5f4733dd),
            ("sqdmlal s8, h0, v7.h[7]", 0x5f773808),
            ("sqdmlsl d30, s29, v28.s[0]", 0x5f9c73be),
            ("sqdmlsl d0, s8, v31.s[3]", 0x5fbf7900),
            ("sqdmlsl d30, s29, s28", 0x5ebcb3be),
            ("sqdmlsl s29, h30, v7.h[0]", 0x5f4773dd),
            ("sqdmlsl s8, h0, v7.h[7]", 0x5f777808),
            ("sqdmulh h30, h30, h29", 0x5e7db7de),
            ("sqdmulh s30, s30, s29", 0x5ebdb7de),
            ("sqdmulh s30, s29, v30.s[0]", 0x5f9ec3be),
            ("sqdmulh s0, s8, v0.s[3]", 0x5fa0c900),
            ("sqdmulh h7, h30, v7.h[0]", 0x5f47c3c7),
            ("sqdmulh h7, h0, v7.h[7]", 0x5f77c807),
            ("sqdmull d30, s30, s29", 0x5ebdd3de),
            ("sqdmull d30, s29, v30.s[0]", 0x5f9eb3be),
            ("sqdmull d0, s8, v0.s[3]", 0x5fa0b900),
            ("sqdmull s30, h30, h29", 0x5e7dd3de),
            ("sqdmull s7, h30, v7.h[0]", 0x5f47b3c7),
            ("sqdmull s7, h0, v7.h[7]", 0x5f77b807),
            ("sqneg v31.16b, v30.16b", 0x6e207bdf),
            ("sqneg v31.2d, v30.2d", 0x6ee07bdf),
            ("sqneg v31.2s, v30.2s", 0x2ea07bdf),
            ("sqneg v31.4h, v30.4h", 0x2e607bdf),
            ("sqneg v31.4s, v30.4s", 0x6ea07bdf),
            ("sqneg v31.8b, v30.8b", 0x2e207bdf),
            ("sqneg v31.8h, v30.8h", 0x6e607bdf),
            ("sqneg b30, b30", 0x7e207bde),
            ("sqneg d31, d30", 0x7ee07bdf),
            ("sqneg h30, h30", 0x7e607bde),
            ("sqneg s30, s30", 0x7ea07bde),
            ("sqrdmulh h30, h30, h29", 0x7e7db7de),
            ("sqrdmulh s30, s30, s29", 0x7ebdb7de),
            ("sqrdmulh s30, s29, v30.s[0]", 0x5f9ed3be),
            ("sqrdmulh s0, s8, v0.s[3]", 0x5fa0d900),
            ("sqrdmulh h7, h30, v7.h[0]", 0x5f47d3c7),
            ("sqrdmulh h7, h0, v7.h[7]", 0x5f77d807),
            ("sqrshl b30, b30, b29", 0x5e3d5fde),
            ("sqrshl d31, d30, d29", 0x5efd5fdf),
            ("sqrshl h30, h30, h29", 0x5e7d5fde),
            ("sqrshl s30, s30, s29", 0x5ebd5fde),
            ("sqrshrn b30, h30, #1", 0x5f0f9fde),
            ("sqrshrn b0, h0, #8", 0x5f089c00),
            ("sqrshrn h30, s30, #1", 0x5f1f9fde),
            ("sqrshrn h0, s0, #16", 0x5f109c00),
            ("sqrshrn s30, d30, #1", 0x5f3f9fde),
            ("sqrshrn s0, d0, #32", 0x5f209c00),
            ("sqrshrun b30, h30, #1", 0x7f0f8fde),
            ("sqrshrun b0, h0, #8", 0x7f088c00),
            ("sqrshrun h30, s30, #1", 0x7f1f8fde),
            ("sqrshrun h0, s0, #16", 0x7f108c00),
            ("sqrshrun s30, d30, #1", 0x7f3f8fde),
            ("sqrshrun s0, d0, #32", 0x7f208c00),
            ("sqshl b30, b30, #0", 0x5f0877de),
            ("sqshl b0, b0, #7", 0x5f0f7400),
            ("sqshl b30, b30, b29", 0x5e3d4fde),
            ("sqshl d31, d30, #0", 0x5f4077df),
            ("sqshl d0, d0, #63", 0x5f7f7400),
            ("sqshl d31, d30, d29", 0x5efd4fdf),
            ("sqshl h30, h30, #0", 0x5f1077de),
            ("sqshl h0, h0, #15", 0x5f1f7400),
            ("sqshl h30, h30, h29", 0x5e7d4fde),
            ("sqshl s30, s30, #0", 0x5f2077de),
            ("sqshl s0, s0, #31", 0x5f3f7400),
            ("sqshl s30, s30, s29", 0x5ebd4fde),
            ("sqshrn b30, h30, #1", 0x5f0f97de),
            ("sqshrn b0, h0, #8", 0x5f089400),
            ("sqshrn h30, s30, #1", 0x5f1f97de),
            ("sqshrn h0, s0, #16", 0x5f109400),
            ("sqshrn s30, d30, #1", 0x5f3f97de),
            ("sqshrn s0, d0, #32", 0x5f209400),
            ("sqshrun b30, h30, #1", 0x7f0f87de),
            ("sqshrun b0, h0, #8", 0x7f088400),
            ("sqshrun h30, s30, #1", 0x7f1f87de),
            ("sqshrun h0, s0, #16", 0x7f108400),
            ("sqshrun s30, d30, #1", 0x7f3f87de),
            ("sqshrun s0, d0, #32", 0x7f208400),
            ("sqsub b30, b30, b29", 0x5e3d2fde),
            ("sqsub d31, d30, d29", 0x5efd2fdf),
            ("sqsub h30, h30, h29", 0x5e7d2fde),
            ("sqsub s30, s30, s29", 0x5ebd2fde),
            ("sqxtn b30, h30", 0x5e214bde),
            ("sqxtn h30, s30", 0x5e614bde),
            ("sqxtn s30, d30", 0x5ea14bde),
            ("sqxtun b30, h30", 0x7e212bde),
            ("sqxtun h30, s30", 0x7e612bde),
            ("sqxtun s30, d30", 0x7ea12bde),
            ("sri d30, d29, #1", 0x7f7f47be),
            ("sri d0, d8, #64", 0x7f404500),
            ("srshl d31, d30, d29", 0x5efd57df),
            ("srshr d31, d30, #1", 0x5f7f27df),
            ("srshr d0, d0, #64", 0x5f402400),
            ("srsra d31, d30, #1", 0x5f7f37df),
            ("srsra d16, d0, #64", 0x5f403410),
            ("sshl d31, d30, d29", 0x5efd47df),
            ("ssra d31, d30, #1", 0x5f7f17df),
            ("ssra d16, d0, #64", 0x5f401410),
            ("ssubw v31.2d, v30.2d, v29.2s", 0x0ebd33df),
            ("ssubw v31.4s, v30.4s, v29.4h", 0x0e7d33df),
            ("ssubw v31.8h, v30.8h, v29.8b", 0x0e3d33df),
            ("ssubw2 v31.2d, v30.2d, v29.4s", 0x4ebd33df),
            ("ssubw2 v31.4s, v30.4s, v29.8h", 0x4e7d33df),
            ("ssubw2 v31.8h, v30.8h, v29.16b", 0x4e3d33df),
            ("uadalp v31.1d, v30.2s", 0x2ea06bdf),
            ("uadalp v31.2d, v30.4s", 0x6ea06bdf),
            ("uadalp v31.2s, v30.4h", 0x2e606bdf),
            ("uadalp v31.4h, v30.8b", 0x2e206bdf),
            ("uadalp v31.4s, v30.8h", 0x6e606bdf),
            ("uaddlp v31.1d, v30.2s", 0x2ea02bdf),
            ("uaddlp v31.2s, v30.4h", 0x2e602bdf),
            ("uaddlp v31.4h, v30.8b", 0x2e202bdf),
            ("uaddw v31.2d, v30.2d, v29.2s", 0x2ebd13df),
            ("uaddw v31.4s, v30.4s, v29.4h", 0x2e7d13df),
            ("uaddw v31.8h, v30.8h, v29.8b", 0x2e3d13df),
            ("uaddw2 v31.2d, v30.2d, v29.4s", 0x6ebd13df),
            ("uaddw2 v31.4s, v30.4s, v29.8h", 0x6e7d13df),
            ("uaddw2 v31.8h, v30.8h, v29.16b", 0x6e3d13df),
            ("ucvtf v31.2d, v30.2d, #1", 0x6f7fe7df),
            ("ucvtf v16.2d, v0.2d, #64", 0x6f40e410),
            ("ucvtf v31.2s, v30.2s, #1", 0x2f3fe7df),
            ("ucvtf v16.2s, v0.2s, #32", 0x2f20e410),
            ("ucvtf v31.4s, v30.4s, #1", 0x6f3fe7df),
            ("ucvtf v16.4s, v0.4s, #32", 0x6f20e410),
            ("ucvtf d31, d31, #1", 0x7f7fe7ff),
            ("ucvtf d16, d0, #64", 0x7f40e410),
            ("ucvtf s31, s31, #1", 0x7f3fe7ff),
            ("ucvtf s16, s16, #32", 0x7f20e610),
            ("uqadd b30, b30, b29", 0x7e3d0fde),
            ("uqadd d31, d30, d29", 0x7efd0fdf),
            ("uqadd h30, h30, h29", 0x7e7d0fde),
            ("uqadd s30, s30, s29", 0x7ebd0fde),
            ("uqrshl b30, b30, b29", 0x7e3d5fde),
            ("uqrshl d31, d30, d29", 0x7efd5fdf),
            ("uqrshl h30, h30, h29", 0x7e7d5fde),
            ("uqrshl s30, s30, s29", 0x7ebd5fde),
            ("uqrshrn b30, h30, #1", 0x7f0f9fde),
            ("uqrshrn b0, h0, #8", 0x7f089c00),
            ("uqrshrn h30, s30, #1", 0x7f1f9fde),
            ("uqrshrn h0, s0, #16", 0x7f109c00),
            ("uqrshrn s30, d30, #1", 0x7f3f9fde),
            ("uqrshrn s0, d0, #32", 0x7f209c00),
            ("uqshl b30, b30, #0", 0x7f0877de),
            ("uqshl b0, b0, #7", 0x7f0f7400),
            ("uqshl b30, b30, b29", 0x7e3d4fde),
            ("uqshl d31, d30, #0", 0x7f4077df),
            ("uqshl d0, d0, #63", 0x7f7f7400),
            ("uqshl d31, d30, d29", 0x7efd4fdf),
            ("uqshl h30, h30, #0", 0x7f1077de),
            ("uqshl h0, h0, #15", 0x7f1f7400),
            ("uqshl h30, h30, h29", 0x7e7d4fde),
            ("uqshl s30, s30, #0", 0x7f2077de),
            ("uqshl s0, s0, #31", 0x7f3f7400),
            ("uqshl s30, s30, s29", 0x7ebd4fde),
            ("uqshrn b30, h30, #1", 0x7f0f97de),
            ("uqshrn b0, h0, #8", 0x7f089400),
            ("uqshrn h30, s30, #1", 0x7f1f97de),
            ("uqshrn h0, s0, #16", 0x7f109400),
            ("uqshrn s30, d30, #1", 0x7f3f97de),
            ("uqshrn s0, d0, #32", 0x7f209400),
            ("uqsub b30, b30, b29", 0x7e3d2fde),
            ("uqsub d31, d30, d29", 0x7efd2fdf),
            ("uqsub h30, h30, h29", 0x7e7d2fde),
            ("uqsub s30, s30, s29", 0x7ebd2fde),
            ("uqxtn b30, h30", 0x7e214bde),
            ("uqxtn h30, s30", 0x7e614bde),
            ("uqxtn s30, d30", 0x7ea14bde),
            ("urshl d31, d30, d29", 0x7efd57df),
            ("urshr d31, d30, #1", 0x7f7f27df),
            ("urshr d0, d0, #64", 0x7f402400),
            ("ursra d31, d30, #1", 0x7f7f37df),
            ("ursra d16, d0, #64", 0x7f403410),
            ("ushl d31, d30, d29", 0x7efd47df),
            ("usra d31, d30, #1", 0x7f7f17df),
            ("usra d16, d0, #64", 0x7f401410),
            ("usubw v31.2d, v30.2d, v29.2s", 0x2ebd33df),
            ("usubw v31.4s, v30.4s, v29.4h", 0x2e7d33df),
            ("usubw v31.8h, v30.8h, v29.8b", 0x2e3d33df),
            ("usubw2 v31.2d, v30.2d, v29.4s", 0x6ebd33df),
            ("usubw2 v31.4s, v30.4s, v29.8h", 0x6e7d33df),
            ("usubw2 v31.8h, v30.8h, v29.16b", 0x6e3d33df),
            ("fcvtzs w1, d2, #1", 0x1e58fc41),
            ("fcvtzs x1, s2, #64", 0x9e180041),
            ("fcvtzu w3, s4, #32", 0x1e198083),
            ("fcvtzu x3, d4, #17", 0x9e59bc83),
            ("scvtf d1, w2, #1", 0x1e42fc41),
            ("scvtf s1, x2, #64", 0x9e020041),
            ("ucvtf s3, w4, #32", 0x1e038083),
            ("ucvtf d3, x4, #17", 0x9e43bc83),
            ("neg d1, d2", 0x7ee0b841),
            ("mov b1, v2.b[15]", 0x5e1f0441),
            ("mov h1, v2.h[7]", 0x5e1e0441),
            ("ld2r { v31.4s, v0.4s }, [x5], #8", 0x4dffc8bf),
            ("ld4r { v30.8h, v31.8h, v0.8h, v1.8h }, [x5], #8", 0x4dffe4be),
        ];
        assert_words(&cases);
    }

    /// Operand shapes, lanes and shifts with no encoding must be errors, not
    /// silently wrong words. clang/LLVM rejects each of these too.
    #[test]
    fn test_neon_invalid_operands_are_rejected() {
        let cases = [
            "fabd v0.4s, v1.4s, v2.2s",
            "fabd v0.8b, v1.8b, v2.8b",
            "fabd s0, s1, d2",
            "fabd v0.4s, v1.4s",
            "fcvtxn v0.4s, v1.2d",
            "fcvtxn2 v0.2s, v1.2d",
            "fcvtxn2 s0, d1",
            "fcvtxn d0, s1",
            "fmaxnmp s0, v1.4s",
            "fmaxnmp d0, v1.2s",
            "fmaxnmp s0, s1, s2",
            "fminnmp s0, v1.2d",
            "fmaxp d0, d1",
            "fminp v0.2s, v1.2s",
            "fmaxv s0, v1.2s",
            "fminv d0, v1.2d",
            "fmaxnmv s0, v1.2s",
            "fminnmv v0.4s, v1.4s",
            "fmulx v0.4s, v1.4s, v2.s[4]",
            "fmulx v0.2d, v1.2d, v2.d[2]",
            "fmulx v0.2d, v1.2d, v2.s[0]",
            "fmulx s0, s1, v2.d[0]",
            "frecpe v0.1d, v1.1d",
            "frecpe s0, d1",
            "frsqrte v0.16b, v1.16b",
            "shll v0.8h, v1.8b, #7",
            "shll v0.8h, v1.16b, #8",
            "shll2 v0.4s, v1.4h, #16",
            "shll2 v0.2d, v1.4s, #16",
            "smov w0, v1.s[0]",
            "smov x0, v1.d[0]",
            "smov w0, v1.b[16]",
            "smov x0, v1.h[8]",
            "smov sp, v1.h[0]",
            "sqshlu v0.8b, v1.8b, #8",
            "sqshlu d0, d1, #64",
            "sqshlu b0, b1, #-1",
            "sqshlu v0.4s, v1.4s, v2.4s",
            "suqadd v0.8b, v1.16b",
            "suqadd b0, h1",
            "usqadd v0.1d, v1.1d",
            "usqadd x0, x1",
            "urecpe v0.2d, v1.2d",
            "urecpe s0, s1",
            "ursqrte v0.8h, v1.8h",
            "addv s0, v1.2s",
            "addv h0, v1.8b",
            "addv d0, v1.2d",
            "fcmlt v0.4s, v1.4s, #1.0",
            "cmlt s0, s1, #0",
            "fcvtns d0, s1",
            "fcvtzs v0.4s, v1.4s, #33",
            "scvtf w0, w1, #1",
            "fcvtzs w0, d1, #33",
            "mla v0.4h, v1.4h, v16.h[0]",
            "mls v0.4s, v1.4s, v2.s[4]",
            "mla v0.2d, v1.2d, v2.d[0]",
            "fmul s0, s1, v2.d[0]",
            "sqdmulh d0, d1, d2",
            "sqdmull s0, s1, s2",
            "sqdmlal d0, h1, h2",
            "pmull v0.4s, v1.4h, v2.4h",
            "pmull2 v0.1q, v1.1d, v2.1d",
            "saddlp v0.8h, v1.8b",
            "saddw v0.4s, v1.4h, v2.4h",
            "saddw2 v0.4s, v1.4s, v2.4h",
            "saddl v0.4s, v1.4s, v2.4s",
            "sqxtn b0, s1",
            "xtn b0, h1",
            "sqshrn b0, h1, #9",
            "sqshrun v0.8b, v1.8h, #9",
            "shrn b0, h1, #1",
            "sshr s0, s1, #1",
            "sshr v0.8b, v1.8b, #0",
            "ushr v0.8b, v1.8b, #9",
            "shl v0.8b, v1.8b, #8",
            "sli s0, s1, #1",
            "sshll v0.8h, v1.8b, #8",
            "sshl s0, s1, s2",
            "sqadd b0, b1, h2",
            "smax v0.2d, v1.2d, v2.2d",
            "mov d0, v1.s[0]",
        ];
        for text in cases {
            assert!(encode_word(text).is_err(), "{text} was accepted");
        }
    }
}
