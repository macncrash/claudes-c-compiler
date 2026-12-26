//! AArch64 peephole optimizer for assembly text.
//!
//! Operates on generated assembly text to eliminate redundant patterns from the
//! stack-based codegen. Lines are pre-parsed into `LineKind` enums so hot-path
//! pattern matching uses integer/enum comparisons instead of string parsing.
//!
//! ## Pass structure
//!
//! **Local passes** (iterative, up to 8 rounds): store/load elimination,
//! redundant branch removal, self-move elimination, move chain optimization,
//! branch-over-branch fusion, and move-immediate chain optimization.
//!
//! ## Optimizations
//!
//! 1. **Adjacent store/load elimination**: `str xN, [sp, #off]` followed by
//!    `ldr xN, [sp, #off]` — the load is redundant since the value is
//!    already in the register.
//!
//! 2. **Redundant branch elimination**: `b .LBBN` where `.LBBN:` is the
//!    immediately next non-empty line — falls through naturally.
//!
//! 3. **Self-move elimination**: `mov xN, xN` (64-bit) is a no-op.
//!    Note: `mov wN, wN` (32-bit) zeros upper 32 bits and is NOT eliminated.
//!
//! 4. **Move chain optimization**: `mov A, B; mov C, A` → `mov C, B`,
//!    enabling the first mov to become dead if A is unused.
//!
//! 5. **Branch-over-branch fusion**: `b.cc .Lskip; b .target; .Lskip:`
//!    → `b.!cc .target` (invert condition, eliminate skip label).
//!
//! 6. **Move-immediate chain**: `mov xN, #imm; mov xM, xN` where xN is a
//!    scratch register (x0-x15) → `mov xM, #imm` when safe.

// ── Line classification types ────────────────────────────────────────────────

/// Compact classification of an assembly line.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum LineKind {
    /// Deleted / blank
    Nop,
    /// `str xN/wN, [sp, #off]` — store to stack (via sp)
    StoreSp { reg: u8, offset: i32, is_word: bool },
    /// `ldr xN/wN, [sp, #off]` — load from stack (via sp)
    LoadSp { reg: u8, offset: i32, is_word: bool },
    /// `ldrsw xN, [sp, #off]` — load signed word from stack
    LoadswSp { reg: u8, offset: i32 },
    /// `ldrsb xN, [xM]` — load signed byte (general)
    LoadsbReg,
    /// `stp xN, xM, [sp, #off]` — store pair to stack
    StorePairSp,
    /// `ldp xN, xM, [sp, #off]` — load pair from stack
    LoadPairSp,
    /// `mov xN, xM` — register-to-register move.
    /// `is_32bit` indicates whether this is a w-register (32-bit) move.
    /// On AArch64, `mov wN, wM` zeros the upper 32 bits of the destination,
    /// so it is NOT equivalent to `mov xN, xM`.
    Move { dst: u8, src: u8, is_32bit: bool },
    /// `mov xN, #imm` — move immediate to register
    MoveImm { dst: u8 },
    /// `movz/movn xN, #imm` — move wide immediate
    MoveWide { dst: u8 },
    /// `sxtw xN, wM` — sign-extend word to doubleword
    Sxtw { dst: u8, src: u8 },
    /// `b .label` — unconditional branch
    Branch,
    /// `b.cc .label` — conditional branch
    CondBranch,
    /// `cbz/cbnz xN, .label` — compare and branch on (non-)zero
    CmpBranch,
    /// Label (`.LBBx:` etc.)
    Label,
    /// `ret`
    Ret,
    /// `bl func` — branch with link (function call)
    Call,
    /// `cmp` or `cmn` instruction
    Compare,
    /// `add`, `sub`, or other ALU instruction
    Alu,
    /// `str`/`ldr` to non-sp addresses (e.g., `str w1, [x9]`)
    MemOther,
    /// Assembler directive (`.section`, `.globl`, etc.)
    Directive,
    /// Any other instruction
    Other,
}

/// AArch64 register IDs for pattern matching.
/// We map x0-x30, sp, and w0-w30 to the same set (register number).
const REG_NONE: u8 = 255;

/// Parse an AArch64 register name to an internal ID (0-30, or special).
/// x0/w0 → 0, x1/w1 → 1, ..., x30/w30 → 30, sp → 31, xzr/wzr → 32.
fn parse_reg(name: &str) -> u8 {
    let name = name.trim_fast();
    if let Some(n) = name.strip_prefix('x').or_else(|| name.strip_prefix('w')) {
        if let Ok(num) = n.parse::<u8>() {
            if num <= 30 {
                return num;
            }
        }
        if n == "zr" {
            return 32; // zero register
        }
    }
    if name == "sp" {
        return 31;
    }
    REG_NONE
}

/// Return the x-register name for a given ID.
fn xreg_name(id: u8) -> &'static str {
    match id {
        0 => "x0", 1 => "x1", 2 => "x2", 3 => "x3",
        4 => "x4", 5 => "x5", 6 => "x6", 7 => "x7",
        8 => "x8", 9 => "x9", 10 => "x10", 11 => "x11",
        12 => "x12", 13 => "x13", 14 => "x14", 15 => "x15",
        16 => "x16", 17 => "x17", 18 => "x18", 19 => "x19",
        20 => "x20", 21 => "x21", 22 => "x22", 23 => "x23",
        24 => "x24", 25 => "x25", 26 => "x26", 27 => "x27",
        28 => "x28", 29 => "x29", 30 => "x30",
        31 => "sp", 32 => "xzr",
        _ => "??",
    }
}

/// Return the w-register name for a given ID.
fn wreg_name(id: u8) -> &'static str {
    match id {
        0 => "w0", 1 => "w1", 2 => "w2", 3 => "w3",
        4 => "w4", 5 => "w5", 6 => "w6", 7 => "w7",
        8 => "w8", 9 => "w9", 10 => "w10", 11 => "w11",
        12 => "w12", 13 => "w13", 14 => "w14", 15 => "w15",
        16 => "w16", 17 => "w17", 18 => "w18", 19 => "w19",
        20 => "w20", 21 => "w21", 22 => "w22", 23 => "w23",
        24 => "w24", 25 => "w25", 26 => "w26", 27 => "w27",
        28 => "w28", 29 => "w29", 30 => "w30",
        32 => "wzr",
        _ => "??",
    }
}

// ── Line classification ──────────────────────────────────────────────────────

/// Classify a single assembly line into a LineKind.
fn classify_line(line: &str) -> LineKind {
    let trimmed = line.trim_fast();
    if trimmed.is_empty() {
        return LineKind::Nop;
    }

    // Labels end with ':'
    if trimmed.ends_with(':') {
        return LineKind::Label;
    }

    // Directives start with '.'
    if trimmed.starts_with('.') {
        return LineKind::Directive;
    }

    // str xN/wN, [sp, #off]
    if let Some(rest) = trimmed.strip_prefix("str ") {
        if let Some(info) = parse_sp_mem_op(rest) {
            return LineKind::StoreSp { reg: info.0, offset: info.1, is_word: info.2 };
        }
        return LineKind::MemOther;
    }

    // strb wN, [xM]  — byte store
    if trimmed.starts_with("strb ") || trimmed.starts_with("strh ") {
        return LineKind::MemOther;
    }

    // ldr xN/wN, [sp, #off]
    if let Some(rest) = trimmed.strip_prefix("ldr ") {
        if let Some(info) = parse_sp_mem_op(rest) {
            return LineKind::LoadSp { reg: info.0, offset: info.1, is_word: info.2 };
        }
        return LineKind::MemOther;
    }

    // ldrsw xN, [sp, #off]
    if let Some(rest) = trimmed.strip_prefix("ldrsw ") {
        if let Some((reg_str, addr)) = rest.split_once(", ") {
            let reg = parse_reg(reg_str.trim_fast());
            if reg != REG_NONE {
                if let Some(offset) = parse_sp_offset(addr.trim_fast()) {
                    return LineKind::LoadswSp { reg, offset };
                }
            }
        }
        return LineKind::MemOther;
    }

    // ldrsb
    if trimmed.starts_with("ldrsb ") || trimmed.starts_with("ldrsh ") ||
       trimmed.starts_with("ldrb ") || trimmed.starts_with("ldrh ") {
        return LineKind::LoadsbReg;
    }

    // stp (store pair)
    if trimmed.starts_with("stp ") {
        if trimmed.contains("[sp") {
            return LineKind::StorePairSp;
        }
        return LineKind::MemOther;
    }

    // ldp (load pair)
    if trimmed.starts_with("ldp ") {
        if trimmed.contains("[sp") {
            return LineKind::LoadPairSp;
        }
        return LineKind::MemOther;
    }

    // mov xN, xM  or  mov xN, #imm  or  mov xN, :lo12:sym etc.
    if let Some(rest) = trimmed.strip_prefix("mov ") {
        // Avoid matching movz, movn, movk
        if !trimmed.starts_with("movz") && !trimmed.starts_with("movn") && !trimmed.starts_with("movk") {
            if let Some((dst_str, src_str)) = rest.split_once(", ") {
                let dst_trimmed = dst_str.trim_fast();
                let dst = parse_reg(dst_trimmed);
                if dst != REG_NONE {
                    let src_trimmed = src_str.trim_fast();
                    if src_trimmed.starts_with('#') || src_trimmed.starts_with('-') {
                        return LineKind::MoveImm { dst };
                    }
                    let src = parse_reg(src_trimmed);
                    if src != REG_NONE {
                        let is_32bit = dst_trimmed.starts_with('w');
                        return LineKind::Move { dst, src, is_32bit };
                    }
                    // mov xN, :lo12:symbol etc.
                    return LineKind::MoveImm { dst };
                }
            }
        }
    }

    // movz / movn / movk
    if trimmed.starts_with("movz ") || trimmed.starts_with("movn ") {
        if let Some((_, rest)) = trimmed.split_once(' ') {
            if let Some((dst_str, _)) = rest.split_once(", ") {
                let dst = parse_reg(dst_str.trim_fast());
                if dst != REG_NONE {
                    return LineKind::MoveWide { dst };
                }
            }
        }
        return LineKind::Other;
    }

    // movk is an update, not a fresh definition
    if trimmed.starts_with("movk ") {
        return LineKind::Other;
    }

    // sxtw xN, wM
    if let Some(rest) = trimmed.strip_prefix("sxtw ") {
        if let Some((dst_str, src_str)) = rest.split_once(", ") {
            let dst = parse_reg(dst_str.trim_fast());
            let src = parse_reg(src_str.trim_fast());
            if dst != REG_NONE && src != REG_NONE {
                return LineKind::Sxtw { dst, src };
            }
        }
    }

    // Unconditional branch: b .label (but not bl, b.cc)
    if trimmed.starts_with("b ") && !trimmed.starts_with("bl ") && !trimmed.starts_with("b.") {
        return LineKind::Branch;
    }

    // Conditional branch: b.eq, b.ne, b.lt, b.ge, b.gt, b.le, b.hi, b.ls, b.cs, b.cc, etc.
    if trimmed.starts_with("b.") {
        return LineKind::CondBranch;
    }

    // cbz/cbnz/tbz/tbnz
    if trimmed.starts_with("cbz ") || trimmed.starts_with("cbnz ") ||
       trimmed.starts_with("tbz ") || trimmed.starts_with("tbnz ") {
        return LineKind::CmpBranch;
    }

    // ret
    if trimmed == "ret" {
        return LineKind::Ret;
    }

    // bl (branch and link = call)
    if trimmed.starts_with("bl ") || trimmed.starts_with("blr ") {
        return LineKind::Call;
    }

    // br xN (indirect branch = control flow barrier)
    if trimmed.starts_with("br ") {
        return LineKind::Branch;
    }

    // cmp/cmn
    if trimmed.starts_with("cmp ") || trimmed.starts_with("cmn ") {
        return LineKind::Compare;
    }

    // ALU: add, sub, and, orr, eor, lsl, lsr, asr, mul, etc.
    if trimmed.starts_with("add ") || trimmed.starts_with("sub ") ||
       trimmed.starts_with("and ") || trimmed.starts_with("orr ") ||
       trimmed.starts_with("eor ") || trimmed.starts_with("mul ") ||
       trimmed.starts_with("neg ") || trimmed.starts_with("mvn ") ||
       trimmed.starts_with("lsl ") || trimmed.starts_with("lsr ") ||
       trimmed.starts_with("asr ") || trimmed.starts_with("madd ") ||
       trimmed.starts_with("msub ") || trimmed.starts_with("sdiv ") ||
       trimmed.starts_with("udiv ") || trimmed.starts_with("adds ") ||
       trimmed.starts_with("subs ") {
        return LineKind::Alu;
    }

    LineKind::Other
}

/// Parse `xN/wN, [sp, #off]` and return (reg_id, offset, is_word).
fn parse_sp_mem_op(rest: &str) -> Option<(u8, i32, bool)> {
    let (reg_str, addr) = rest.split_once(", ")?;
    let reg_str = reg_str.trim_fast();
    let is_word = reg_str.starts_with('w');
    let reg = parse_reg(reg_str);
    if reg == REG_NONE {
        return None;
    }
    let offset = parse_sp_offset(addr.trim_fast())?;
    Some((reg, offset, is_word))
}

/// Parse `[sp, #off]` or `[sp]` and return the offset.
fn parse_sp_offset(addr: &str) -> Option<i32> {
    // [sp] — zero offset
    if addr == "[sp]" {
        return Some(0);
    }
    // [sp, #N] or [sp, #-N]
    if addr.starts_with("[sp, #") && addr.ends_with(']') {
        let inner = &addr[6..addr.len() - 1]; // strip "[sp, #" and "]"
        return inner.parse::<i32>().ok();
    }
    // [sp, #N]! (pre-index) — not a simple stack slot access
    None
}

/// Extract branch target from `b .label` or `b label`.
fn branch_target(line: &str) -> Option<&str> {
    let trimmed = line.trim_fast();
    // Match "b .label" but not "br xN" (indirect branch)
    if let Some(rest) = trimmed.strip_prefix("b ") {
        let target = rest.trim_fast();
        // Must start with '.' (a label), not a register
        if target.starts_with('.') {
            return Some(target);
        }
    }
    None
}

/// Extract the condition code and target from a conditional branch.
/// `b.eq .label` → Some(("eq", ".label"))
fn cond_branch_parts(line: &str) -> Option<(&str, &str)> {
    let trimmed = line.trim_fast();
    if let Some(rest) = trimmed.strip_prefix("b.") {
        if let Some((cc, target)) = rest.split_once(' ') {
            return Some((cc, target.trim_fast()));
        }
    }
    None
}

/// Invert a condition code.
fn invert_condition(cc: &str) -> Option<&'static str> {
    match cc {
        "eq" => Some("ne"),
        "ne" => Some("eq"),
        "lt" => Some("ge"),
        "ge" => Some("lt"),
        "gt" => Some("le"),
        "le" => Some("gt"),
        "hi" => Some("ls"),
        "ls" => Some("hi"),
        "hs" | "cs" => Some("lo"),
        "lo" | "cc" => Some("hs"),
        "mi" => Some("pl"),
        "pl" => Some("mi"),
        "vs" => Some("vc"),
        "vc" => Some("vs"),
        _ => None,
    }
}

/// Extract label name from a label line (strip trailing `:`)
fn label_name(line: &str) -> Option<&str> {
    let trimmed = line.trim_fast();
    trimmed.strip_suffix(':')
}


// ── Main entry point ─────────────────────────────────────────────────────────

/// Run peephole optimization on AArch64 assembly text.
/// Returns the optimized assembly string.
pub fn peephole_optimize(asm: String) -> String {
    LINE_FACTS.with(|facts| facts.borrow_mut().clear());
    let mut lines: Vec<String> = asm.lines().map(String::from).collect();
    let mut kinds: Vec<LineKind> = lines.iter().map(|l| classify_line(l)).collect();
    let n = lines.len();

    if n == 0 {
        return asm;
    }

    // CCC_PEEPHOLE_SKIP=name,name skips the listed passes (for bisecting).
    let skip = std::env::var("CCC_PEEPHOLE_SKIP").unwrap_or_default();
    let skip: Vec<&str> = skip.split(',').filter(|s| !s.is_empty()).collect();

    // Phases 1 to 3 run to a fixed point one function at a time, so a
    // function that stops changing stops being scanned (in SQLite, 70 of
    // 1,909 functions still change in the third round).
    match local_chunks(&lines, &kinds, n) {
        Some(chunks) => {
            for (a, b) in chunks {
                local_phases(&mut lines[a..b], &mut kinds[a..b], &skip);
            }
        }
        None => local_phases(&mut lines, &mut kinds, &skip),
    }

    // Again: the cleanup turns extensions into copies (`sxtw x10, w0` whose
    // upper half nothing reads is `mov x10, x0`), and its folds leave
    // writeback accesses the first round did not see.
    if !skip.contains(&"coalesce_arg_copies") && coalesce_arg_copies(&mut lines, &mut kinds, n) {
        eliminate_self_moves(&mut kinds, n);
    }
    clear_deleted_lines(&mut lines, &kinds);

    if !skip.contains(&"pair_adjacent_loads") {
        pair_adjacent_loads(&mut lines, &mut kinds, n);
        clear_deleted_lines(&mut lines, &kinds);
    }
    if !skip.contains(&"pair_adjacent_stores") {
        pair_adjacent_stores(&mut lines, &mut kinds, n);
        clear_deleted_lines(&mut lines, &kinds);
    }

    // Calls that return straight into the epilogue branch to the callee
    // after it instead, which can leave a leaf for Phase 4.
    let (mut lines, mut kinds) = if skip.contains(&"convert_tail_calls") {
        (lines, kinds)
    } else {
        convert_tail_calls(lines, kinds)
    };
    let n = lines.len();
    // What followed a converted call (the `sxtw` and `ret` it returned to).
    eliminate_unreachable_after_jumps(&lines, &mut kinds, n);

    // Phase 4: drop frame records that leaf functions no longer need.
    omit_leaf_frames(&lines, &mut kinds, n);
    drop_leaf_frame_records(&mut lines, &mut kinds, n);

    for i in 0..n {
        if lines[i] == RET_NONE_MARKER || lines[i] == RET_X0_MARKER || lines[i] == RET_W0_MARKER || lines[i].starts_with(CALL_USES_PREFIX) {
            kinds[i] = LineKind::Nop;
        }
    }

    // Jumps to short blocks that return become copies of them.
    let (lines, mut kinds) = if skip.contains(&"duplicate_return_tails") {
        (lines, kinds)
    } else {
        duplicate_return_tails(lines, kinds)
    };
    let n = lines.len();
    eliminate_unreferenced_labels(&lines, &mut kinds, n);
    eliminate_unreachable_after_jumps(&lines, &mut kinds, n);

    // The frame built only on the paths that need it.
    let (lines, kinds) = if skip.contains(&"shrink_wrap") {
        (lines, kinds)
    } else {
        shrink_wrap(lines, kinds)
    };

    // Broadcasts a loop repeats with the same value, before it.
    let (lines, kinds) = if skip.contains(&"hoist_loop_invariant_dups") {
        (lines, kinds)
    } else {
        hoist_loop_invariant_dups(lines, kinds)
    };

    // Phase 5: copy switch dispatches into the loop branches that reach them.
    let (lines, kinds) = if skip.contains(&"duplicate_switch_dispatch") {
        (lines, kinds)
    } else {
        duplicate_switch_dispatch(lines, kinds)
    };

    // Jumps to short blocks that test and branch become copies of them.
    let (lines, kinds) = if skip.contains(&"duplicate_test_blocks") {
        (lines, kinds)
    } else {
        duplicate_test_blocks(lines, kinds)
    };
    let n = lines.len();
    let (mut lines, mut kinds) = (lines, kinds);

    // The copies put the dispatch's own lines after their predecessors'
    // (sqlite3VdbeExec's handlers reload the values carried around its
    // loop, which the dispatch block then stores back to the same slots).
    if !skip.contains(&"forward_held_slots") {
        forward_held_slots(&mut lines, &mut kinds, n);
    }

    // Last, once no code moves: single-bit tests branch on the bit.
    if !skip.contains(&"fuse_bit_test_into_tbz") {
        fuse_bit_test_into_tbz(&mut lines, &mut kinds, n);
    }
    // Again for the overflow tests the line above made a tbz/tbnz.
    if !skip.contains(&"fuse_overflow_test_into_flags") {
        fuse_overflow_test_into_flags(&mut lines, &mut kinds, n);
    }

    // Build result, filtering out Nop lines
    let align = small_loop_alignment(&lines, &kinds, n);
    let mut result = String::with_capacity(asm.len());
    for i in 0..n {
        if let Some(p) = align[i] {
            result.push_str("    .p2align ");
            result.push_str(if p == 5 { "5" } else { "6" });
            result.push('\n');
        }
        if kinds[i] != LineKind::Nop {
            result.push_str(&lines[i]);
            result.push('\n');
        }
    }
    result
}

/// The functions Phases 1 to 3 can optimize one at a time: each function's
/// lines from its `.type` line to its end, when no function's `.L` label
/// is used outside it (a computed goto's label table in data, a branch into
/// another function); data labels (`.Lstr5`) may be used anywhere. Lines
/// outside the functions, which must be data, are left alone. None when
/// some label crosses or code lies outside a function: then the whole file
/// is one.
fn local_chunks(lines: &[String], kinds: &[LineKind], n: usize) -> Option<Vec<(usize, usize)>> {
    let ranges = function_ranges(lines, n);
    // Line -> its function's number + 1 (0 outside functions).
    let mut owner = vec![0u32; n];
    for (f, &(start, end)) in ranges.iter().enumerate() {
        owner[start - 1..end].fill(f as u32 + 1);
    }
    // Code outside the functions (a fragment without `.type` lines).
    if (0..n).any(|k| owner[k] == 0 && !matches!(kinds[k], LineKind::Nop | LineKind::Label | LineKind::Directive)) {
        return None;
    }
    let mut defined: std::collections::HashMap<&str, u32> = std::collections::HashMap::new();
    for k in 0..n {
        if kinds[k] == LineKind::Label && owner[k] != 0 {
            if let Some(name) = label_name(&lines[k]) {
                defined.insert(name, owner[k]);
            }
        }
    }
    // As eliminate_unreferenced_labels finds its references.
    let is_sym_char = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '$';
    for k in 0..n {
        if matches!(kinds[k], LineKind::Nop | LineKind::Label) {
            continue;
        }
        for t in lines[k].split(|c: char| !is_sym_char(c)).filter(|t| t.starts_with(".L")) {
            if defined.get(t).is_some_and(|&f| f != owner[k]) {
                return None;
            }
        }
    }
    Some(ranges.iter().map(|&(start, end)| (start - 1, end)).collect())
}

/// Phases 1 to 3 over `lines`, the whole file or one function.
/// Blank the text of deleted lines (kind Nop): output skips them, and no
/// pass should see their old instruction.
fn clear_deleted_lines(lines: &mut [String], kinds: &[LineKind]) {
    for (line, kind) in lines.iter_mut().zip(kinds) {
        if *kind == LineKind::Nop && !line.is_empty() {
            line.clear();
        }
    }
}

fn local_phases(lines: &mut [String], kinds: &mut [LineKind], skip: &[&str]) {
    let n = lines.len();
    // Phase 1: Iterative local passes (up to 8 rounds)
    let mut changed = true;
    let mut rounds = 0;
    // Each pass that changed something blanks the lines it deleted, so a
    // later pass matching on text never takes a deleted line for a live one
    // (narrow_load_for_copy once revived a load forward_held_slots removed,
    // reading a slot whose store had gone too).
    macro_rules! step {
        ($e:expr) => {{
            let c = $e;
            if c {
                clear_deleted_lines(lines, kinds);
            }
            c
        }};
    }
    while changed && rounds < 8 {
        changed = false;
        changed |= step!(eliminate_adjacent_store_load(lines, kinds, n));
        changed |= step!(eliminate_redundant_branches(lines, kinds, n));
        changed |= step!(eliminate_self_moves(kinds, n));
        changed |= step!(eliminate_move_chains(lines, kinds, n));
        changed |= step!(fuse_branch_over_branch(lines, kinds, n));
        changed |= step!(eliminate_unreferenced_labels(lines, kinds, n));
        rounds += 1;
    }

    // Phase 2: Global passes
    //
    // Global store forwarding is disabled: same-register NOP elimination has a
    // remaining correctness bug in complex float-array code (test 0036_0041).
    // The root cause is not yet identified — it appears correct within a basic
    // block but produces wrong output. Until this is fixed, GSF is skipped.
    //
    // Copy propagation and dead store elimination are independent and safe.
    if !skip.contains(&"propagate_register_copies") { propagate_register_copies(lines, kinds, n); }
    if !skip.contains(&"global_dead_store_elimination") { global_dead_store_elimination(lines, kinds, n); }
    clear_deleted_lines(lines, kinds);

    // Phase 3: Local cleanup after global passes (up to 4 rounds)
    macro_rules! pass {
        ($name:ident($($arg:expr),*)) => {
            !skip.contains(&stringify!($name)) && step!($name($($arg),*))
        };
    }
    if !skip.contains(&"coalesce_arg_copies") {
        step!(coalesce_arg_copies(lines, kinds, n));
    }
    {
        let mut changed2 = true;
        let mut rounds2 = 0;
        while changed2 && rounds2 < 4 {
            changed2 = false;
            changed2 |= pass!(eliminate_adjacent_store_load(lines, kinds, n));
            changed2 |= pass!(forward_held_slots(lines, kinds, n));
            changed2 |= pass!(eliminate_redundant_branches(lines, kinds, n));
            changed2 |= pass!(eliminate_self_moves(kinds, n));
            changed2 |= pass!(eliminate_move_chains(lines, kinds, n));
            changed2 |= pass!(eliminate_redundant_sxtw(lines, kinds, n));
            changed2 |= pass!(eliminate_redundant_narrow_extends(lines, kinds, n));
            changed2 |= pass!(eliminate_redundant_zero_extends(lines, kinds, n));
            changed2 |= pass!(eliminate_repeated_frame_addrs(lines, kinds, n));
            changed2 |= pass!(propagate_w_copies(lines, kinds, n));
            changed2 |= pass!(eliminate_low_half_only_extends(lines, kinds, n));
            changed2 |= pass!(eliminate_dead_upper_extends(lines, kinds, n));
            changed2 |= pass!(fold_shift_into_operand(lines, kinds, n));
            changed2 |= pass!(fold_shifts_into_rotate(lines, kinds, n));
            changed2 |= pass!(fold_index_into_mem(lines, kinds, n));
            changed2 |= pass!(fold_scale_into_mem(lines, kinds, n));
            changed2 |= pass!(fold_offset_into_global_addr(lines, kinds, n));
            changed2 |= pass!(sink_compare_past_selects(lines, kinds, n));
            changed2 |= pass!(fuse_cset_into_csel(lines, kinds, n));
            changed2 |= pass!(fuse_cset_into_branch(lines, kinds, n));
            changed2 |= pass!(fold_low_mask_bound_into_shift(lines, kinds, n));
            changed2 |= pass!(fold_zero_compare_into_cbz(lines, kinds, n));
            changed2 |= pass!(fuse_cmp_sub_into_subs(lines, kinds, n));
            changed2 |= pass!(forward_copy_propagation(lines, kinds, n));
            changed2 |= pass!(retarget_results(lines, kinds, n));
            changed2 |= pass!(build_vec_args_in_place(lines, kinds, n));
            changed2 |= pass!(fuse_and_into_tst(lines, kinds, n));
            changed2 |= pass!(fuse_arith_cmp_zero(lines, kinds, n));
            changed2 |= pass!(reuse_constants(lines, kinds, n));
            changed2 |= pass!(zero_reg_into_select(lines, kinds, n));
            changed2 |= pass!(fold_neg_into_cneg(lines, kinds, n));
            changed2 |= pass!(fold_inc_into_csinc(lines, kinds, n));
            changed2 |= pass!(fold_mvn_into_csinv(lines, kinds, n));
            changed2 |= pass!(fuse_sub_cmp_into_subs(lines, kinds, n));
            changed2 |= pass!(drop_redundant_zero_extend(lines, kinds, n));
            changed2 |= pass!(drop_byte_mask_before_compare(lines, kinds, n));
            changed2 |= pass!(fold_mask_into_compare(lines, kinds, n));
            changed2 |= pass!(fold_low_mask_bound_into_tst(lines, kinds, n));
            changed2 |= pass!(fold_min_compare_into_overflow(lines, kinds, n));
            changed2 |= pass!(fold_shift_into_uses(lines, kinds, n));
            changed2 |= pass!(fold_sign_clamp_into_bic(lines, kinds, n));
            changed2 |= pass!(fold_bit_test_into_extract(lines, kinds, n));
            changed2 |= pass!(drop_mask_of_narrow_value(lines, kinds, n));
            changed2 |= pass!(drop_sxtw_of_nonnegative(lines, kinds, n));
            changed2 |= pass!(narrow_load_for_copy(lines, kinds, n));
            changed2 |= pass!(fuse_mul_into_madd(lines, kinds, n));
            changed2 |= pass!(fold_step_into_access(lines, kinds, n));
            changed2 |= pass!(fuse_shift_mask_into_ubfx(lines, kinds, n));
            changed2 |= pass!(fuse_overflow_test_into_flags(lines, kinds, n));
            changed2 |= pass!(fold_sign_into_halving(lines, kinds, n));
            changed2 |= pass!(fuse_byte_pair_into_halfword(lines, kinds, n));
            changed2 |= pass!(fuse_rev_into_rev16(lines, kinds, n));
            changed2 |= pass!(fuse_signed_load_mask(lines, kinds, n));
            changed2 |= pass!(fold_extend_into_narrow_store(lines, kinds, n));
            changed2 |= pass!(read_low_halves_of_sign_extended(lines, kinds, n));
            changed2 |= pass!(fold_sxtw_into_users(lines, kinds, n));
            changed2 |= pass!(fold_zero_extension_into_user(lines, kinds, n));
            changed2 |= pass!(eliminate_dead_writes(lines, kinds, n));
            changed2 |= pass!(eliminate_dead_writes_global(lines, kinds, n));
            changed2 |= pass!(fuse_branch_over_branch(lines, kinds, n));
            changed2 |= pass!(eliminate_repeated_compares(lines, kinds, n));
            changed2 |= pass!(eliminate_repeated_dups(lines, kinds, n));
            changed2 |= pass!(fold_offset_into_vec_access(lines, kinds, n));
            changed2 |= pass!(thread_jumps(lines, kinds, n));
            changed2 |= pass!(eliminate_unreferenced_labels(lines, kinds, n));
            changed2 |= pass!(eliminate_unreachable_after_jumps(lines, kinds, n));
            rounds2 += 1;
        }
    }
}

// ── Switch dispatch duplication ──────────────────────────────────────────────
//
// A loop around a switch (a bytecode interpreter, a state machine) jumps from
// every case back to one dispatch block that ends in the jump table's `br`.
// That one indirect branch then has to predict every transition, and on
// Apple M-series cores it mispredicts most of them: scalar-bench's interpreter
// ran 2x faster with the dispatch copied into each case, so that each case
// ends in its own `br` and the predictor learns which case follows which.
//
// The dispatch block is the straight-line code from a label to a `br` that a
// jump table follows: no calls, unconditional branches, returns or CFI, at
// most MAX_DISPATCH instructions (conditional branches out, like the
// default-case test, are fine). Each later `b label` into it (a loop back
// edge) becomes a copy of the block from that label on. The copy runs the
// same instructions the jump would have reached, and labels are not copied.

/// Most instructions in a copied dispatch block.
const MAX_DISPATCH: usize = 16;
/// Most dispatch copies per function.
const MAX_DISPATCH_COPIES: usize = 512;

fn duplicate_switch_dispatch(lines: Vec<String>, kinds: Vec<LineKind>) -> (Vec<String>, Vec<LineKind>) {
    let n = lines.len();
    // Line index -> the instruction lines to put in its place.
    let mut replace: std::collections::HashMap<usize, Vec<usize>> = std::collections::HashMap::new();
    for (start, end) in function_ranges(&lines, n) {
        let mut labels: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
        for k in start..end {
            if kinds[k] == LineKind::Label {
                if let Some(name) = label_name(&lines[k]) {
                    labels.insert(name, k);
                }
            }
        }
        let label_index = |name: &str| labels.get(name).copied();
        let mut copies = 0;
        for k in start..end {
            if kinds[k] == LineKind::Nop || jump_table_targets(&lines, &kinds, k, end, &label_index).is_none() {
                continue;
            }
            // Walk back over the block: each label met is an entry, with the
            // instructions from it to the `br`.
            let mut entries: std::collections::HashMap<usize, Vec<usize>> = std::collections::HashMap::new();
            let mut insns = vec![k];
            let mut j = k;
            while j > start {
                j -= 1;
                let line = lines[j].trim_fast();
                match kinds[j] {
                    LineKind::Nop => continue,
                    LineKind::Label => {
                        let mut body = insns.clone();
                        body.reverse();
                        entries.insert(j, body);
                        continue;
                    }
                    LineKind::Call | LineKind::Ret | LineKind::Branch => break,
                    _ if line.starts_with(".cfi") => {
                        entries.clear();
                        break;
                    }
                    _ if line.starts_with('.') => break,
                    _ => {}
                }
                if insns.len() == MAX_DISPATCH {
                    break;
                }
                insns.push(j);
            }
            // Backward unconditional branches to an entry get a copy.
            for b in k + 1..end {
                if copies == MAX_DISPATCH_COPIES {
                    break;
                }
                if kinds[b] != LineKind::Branch || replace.contains_key(&b) {
                    continue;
                }
                let Some(("b", target)) = split_insn(&lines[b]) else { continue };
                if let Some(body) = label_index(target.trim_fast()).and_then(|t| entries.get(&t)) {
                    replace.insert(b, body.clone());
                    copies += 1;
                }
            }
        }
    }
    if replace.is_empty() {
        return (lines, kinds);
    }
    let mut out_lines = Vec::with_capacity(n + replace.len() * MAX_DISPATCH);
    let mut out_kinds = Vec::with_capacity(out_lines.capacity());
    for i in 0..n {
        match replace.get(&i) {
            Some(body) => {
                for &k in body {
                    out_lines.push(lines[k].clone());
                    out_kinds.push(kinds[k]);
                }
            }
            None => {
                out_lines.push(lines[i].clone());
                out_kinds.push(kinds[i]);
            }
        }
    }
    (out_lines, out_kinds)
}

// ── Test block duplication ───────────────────────────────────────────────────
//
// A `b label` to a short block that only tests and branches (a rotated
// loop's `sub x1, x1, #1; cmp x1, #0; b.le` latch in SQLite's substrFunc,
// sqlite3VdbeExec's `cmp; b.lo` back to its dispatch) becomes a copy of the
// block and its branch, then a `b` to where the block falls through (given a
// label if it has none). Whichever way the test goes, one path no longer
// runs the jump and the other runs as many instructions as before. As
// predictors assume, a branch back is the one taken: one whose target is
// before the copy is copied as it is, followed by `b` to the fall-through;
// any other is inverted to the fall-through, followed by `b` to its target
// (a rotated loop's exit). When the copy is directly followed by one of the
// two labels, it falls through to that one and both paths lose the jump.
//
// The block is at most MAX_TEST_BLOCK instructions with no calls, branches
// or directives before a `b.cc`, `cbz` or `cbnz`, or a `tbz`/`tbnz` in a
// function of at most TBZ_SAFE_SIZE instructions (their reach is 32KB).
// Functions of more than COND_BRANCH_SAFE_DISTANCE instructions are left
// alone.

/// Most instructions before the branch in a copied test block.
const MAX_TEST_BLOCK: usize = 3;
/// Most test block copies per function.
const MAX_TEST_COPIES: usize = 512;
/// Most instructions in a function whose `tbz`/`tbnz` blocks are copied:
/// with every copy made, still well inside their 8192-instruction reach.
const TBZ_SAFE_SIZE: usize = 4096;

/// `line`'s conditional branch inverted and sent to `target`, `tbz` and
/// `tbnz` included.
fn invert_test_branch(line: &str, target: &str) -> Option<String> {
    if let Some(inv) = invert_branch(line, target) {
        return Some(inv);
    }
    let (mnemonic, ops) = split_insn(line)?;
    let inv = match mnemonic {
        "tbz" => "tbnz",
        "tbnz" => "tbz",
        _ => return None,
    };
    let (reg, rest) = first_and_rest(ops);
    let (bit, _) = first_and_rest(rest);
    Some(format!("    {} {}, {}, {}", inv, reg, bit, target))
}

fn duplicate_test_blocks(lines: Vec<String>, kinds: Vec<LineKind>) -> (Vec<String>, Vec<LineKind>) {
    let n = lines.len();
    // Line index -> the lines to put in its place.
    let mut replace: std::collections::HashMap<usize, Vec<String>> = std::collections::HashMap::new();
    // Line index -> a label to put before it.
    let mut fresh: std::collections::HashMap<usize, String> = std::collections::HashMap::new();
    for (start, end) in function_ranges(&lines, n) {
        let size = (start..end).filter(|&k| !matches!(kinds[k], LineKind::Nop | LineKind::Label)).count();
        if size > COND_BRANCH_SAFE_DISTANCE {
            continue;
        }
        let mut labels: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
        for k in start..end {
            if kinds[k] == LineKind::Label {
                if let Some(name) = label_name(&lines[k]) {
                    labels.insert(name, k);
                }
            }
        }
        // The test block at a label line: its instructions, its branch, and
        // the line it falls through to.
        let test_block = |at: usize| -> Option<(Vec<usize>, usize, usize)> {
            let mut body = Vec::new();
            for j in at + 1..end {
                let line = lines[j].trim_fast();
                match kinds[j] {
                    LineKind::Nop | LineKind::Label => {}
                    LineKind::CondBranch | LineKind::CmpBranch => {
                        let tbz = matches!(split_insn(line), Some(("tbz" | "tbnz", _)));
                        if !(cond_target(line).is_some() || tbz && size <= TBZ_SAFE_SIZE) {
                            return None;
                        }
                        return (j + 1..end).find(|&k| kinds[k] != LineKind::Nop).map(|y| (body, j, y));
                    }
                    LineKind::Branch | LineKind::Call | LineKind::Ret => return None,
                    _ if line.starts_with('.') || body.len() == MAX_TEST_BLOCK => return None,
                    _ if matches!(split_insn(line), Some(("br" | "blr" | "tbz" | "tbnz" | "cbz" | "cbnz" | "brk", _)))
                        || line.starts_with("b.") => return None,
                    _ => body.push(j),
                }
            }
            None
        };
        let mut copies = 0;
        for b in start..end {
            if copies == MAX_TEST_COPIES {
                break;
            }
            if kinds[b] != LineKind::Branch {
                continue;
            }
            let Some(("b", target)) = split_insn(&lines[b]) else { continue };
            let Some((body, br, fall)) = labels.get(target.trim_fast()).and_then(|&at| test_block(at)) else { continue };
            let x = last_operand(split_insn(&lines[br]).map_or("", |(_, ops)| ops));
            if invert_test_branch(&lines[br], x).is_none() {
                continue;
            }
            let y = match kinds[fall] {
                LineKind::Label => label_name(&lines[fall]).unwrap_or_default().to_string(),
                _ => {
                    let id = fresh.len();
                    fresh.entry(fall).or_insert_with(|| format!(".Lfall_{}", id)).clone()
                }
            };
            // The labels directly after the jump.
            let mut next = Vec::new();
            for k in b + 1..end {
                match kinds[k] {
                    LineKind::Nop => {}
                    LineKind::Label => next.extend(label_name(&lines[k])),
                    _ => break,
                }
            }
            let tail = if next.contains(&y.as_str()) {
                vec![lines[br].clone()]
            } else if next.contains(&x) {
                vec![invert_test_branch(&lines[br], &y).expect("inverts")]
            } else if labels.get(x).is_some_and(|&t| t < b) {
                vec![lines[br].clone(), format!("    b {}", y)]
            } else {
                vec![invert_test_branch(&lines[br], &y).expect("inverts"), format!("    b {}", x)]
            };
            let mut copy: Vec<String> = body.iter().map(|&k| lines[k].clone()).collect();
            copy.extend(tail);
            replace.insert(b, copy);
            copies += 1;
        }
    }
    if replace.is_empty() {
        return (lines, kinds);
    }
    let mut out_lines = Vec::with_capacity(n + replace.len() * (MAX_TEST_BLOCK + 2) + fresh.len());
    let mut out_kinds = Vec::with_capacity(out_lines.capacity());
    for i in 0..n {
        if let Some(label) = fresh.remove(&i) {
            out_lines.push(format!("{}:", label));
            out_kinds.push(LineKind::Label);
        }
        match replace.remove(&i) {
            Some(copy) => {
                for line in copy {
                    out_kinds.push(classify_line(&line));
                    out_lines.push(line);
                }
            }
            None => {
                out_kinds.push(kinds[i]);
                out_lines.push(lines[i].clone());
            }
        }
    }
    (out_lines, out_kinds)
}

// ── Return tail duplication ──────────────────────────────────────────────────
//
// Paths that end the same way jump to one shared block: the epilogue, or the
// `and x0, x10, #0xffff; ret` where SQLite's cellSizePtrIdxLeaf's fast and
// slow paths meet. As clang does, each `b label` to a short block that returns
// becomes a copy of that block, which runs the same instructions without the
// jump. The block is the straight-line code from the label to a `ret` or a
// tail call, at most MAX_RET_TAIL instructions before it, with no other
// branches, calls or directives (CFI); labels are not copied.

/// Most instructions before the `ret` in a copied return block.
const MAX_RET_TAIL: usize = 8;

fn duplicate_return_tails(lines: Vec<String>, kinds: Vec<LineKind>) -> (Vec<String>, Vec<LineKind>) {
    let n = lines.len();
    // Line index -> the instruction lines to put in its place.
    let mut replace: std::collections::HashMap<usize, Vec<usize>> = std::collections::HashMap::new();
    for (start, end) in function_ranges(&lines, n) {
        let mut tails: std::collections::HashMap<&str, Vec<usize>> = std::collections::HashMap::new();
        for k in start..end {
            if kinds[k] != LineKind::Label {
                continue;
            }
            let Some(name) = label_name(&lines[k]) else { continue };
            let mut body = Vec::new();
            let mut j = k + 1;
            let returns = loop {
                if j == end {
                    break false;
                }
                let line = lines[j].trim_fast();
                match kinds[j] {
                    LineKind::Nop | LineKind::Label => {}
                    LineKind::Ret => {
                        body.push(j);
                        break true;
                    }
                    LineKind::Branch | LineKind::CondBranch | LineKind::CmpBranch | LineKind::Call => break false,
                    _ if line.starts_with('.') || body.len() == MAX_RET_TAIL => break false,
                    _ if matches!(split_insn(line), Some(("br" | "blr" | "tbz" | "tbnz" | "cbz" | "cbnz" | "brk", _)))
                        || line.starts_with("b.") => break false,
                    _ => body.push(j),
                }
                j += 1;
            };
            if returns {
                tails.insert(name, body);
            }
        }
        for b in start..end {
            if kinds[b] != LineKind::Branch {
                continue;
            }
            let Some(("b", target)) = split_insn(&lines[b]) else { continue };
            if let Some(body) = tails.get(target.trim_fast()) {
                replace.insert(b, body.clone());
            }
        }
    }
    if replace.is_empty() {
        return (lines, kinds);
    }
    let mut out_lines = Vec::with_capacity(n + replace.len() * MAX_RET_TAIL);
    let mut out_kinds = Vec::with_capacity(out_lines.capacity());
    for i in 0..n {
        match replace.get(&i) {
            Some(body) => {
                for &k in body {
                    out_lines.push(lines[k].clone());
                    out_kinds.push(kinds[k]);
                }
            }
            None => {
                out_lines.push(lines[i].clone());
                out_kinds.push(kinds[i]);
            }
        }
    }
    (out_lines, out_kinds)
}

// ── Loop alignment ───────────────────────────────────────────────────────────
//
// A loop that straddles a 64-byte boundary needs two instruction fetches per
// iteration; a short loop body that fits in one line runs up to twice as fast
// (measured on Apple M-series). The head of each loop of at most 16
// instructions without calls (counting from its label to the last branch back
// to it) is aligned to 32 bytes if the loop fits in 32, else to 64. A range
// with a return in it is not a loop: a cold block placed after the epilogue
// that branches back into the body.

/// For each line, the alignment (log2) to emit before it, if any.
fn small_loop_alignment(lines: &[String], kinds: &[LineKind], n: usize) -> Vec<Option<u8>> {
    let mut align = vec![None; n];
    for (start, end) in function_ranges(lines, n) {
        let mut labels: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
        for k in start..end {
            if kinds[k] == LineKind::Label {
                if let Some(name) = label_name(&lines[k]) {
                    labels.insert(name, k);
                }
            }
        }
        // The last backward branch to each label.
        let mut back: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
        for j in start..end {
            if !matches!(kinds[j], LineKind::Branch | LineKind::CondBranch | LineKind::CmpBranch) {
                continue;
            }
            let Some((_, ops)) = split_insn(&lines[j]) else { continue };
            if let Some(&i) = labels.get(last_operand(ops)) {
                if i < j {
                    back.insert(i, j);
                }
            }
        }
        for (head, last) in back {
            let mut insns = 0;
            let mut call = false;
            for k in head..=last {
                match kinds[k] {
                    LineKind::Nop | LineKind::Label | LineKind::Directive => {}
                    LineKind::Call | LineKind::Ret => call = true,
                    _ if lines[k].trim_start().starts_with('.') => {}
                    _ => insns += 1,
                }
            }
            if !call && insns <= 16 {
                align[head] = Some(if insns <= 8 { 5 } else { 6 });
            }
        }
    }
    align
}

// ── Pass 1: Adjacent store/load elimination ──────────────────────────────────
//
// Pattern: str xN, [sp, #off]  →  ldr xN, [sp, #off]  (same reg, same offset)
// The load is redundant since the value is already in the register.
// Also: str xN, [sp, #off]  →  ldr xM, [sp, #off]  → replace load with mov xM, xN
// Also handles: str wN, [sp, #off]  →  ldrsw xN, [sp, #off]
// And a store stored over before any read of the slot: it goes.

/// Most lines to look through for a later store to the same slot. Without a
/// limit a 256K struct passed by value, 65,536 stores to different slots in
/// one straight line, took this pass 7 seconds.
const MAX_STORE_OVER_SCAN: usize = 256;

fn eliminate_adjacent_store_load(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let mut i = 0;
    while i + 1 < n {
        if let LineKind::StoreSp { reg: store_reg, offset: store_off, is_word: store_word } = kinds[i] {
            // Look ahead for the matching load (skip Nops)
            let mut j = i + 1;
            while j < n && kinds[j] == LineKind::Nop {
                j += 1;
            }
            if j < n {
                match kinds[j] {
                    LineKind::LoadSp { reg: load_reg, offset: load_off, is_word: load_word }
                        if store_off == load_off && store_word == load_word =>
                    {
                        if store_reg == load_reg && store_word {
                            // Same w register: `ldr wN` also zeroes xN's upper
                            // half, which the store left as it was and a later
                            // 64-bit use may read (a small struct returned in
                            // x0 and reread as its 4-byte member): keep that.
                            lines[j] = format!("    mov {}, {}", wreg_name(load_reg), wreg_name(load_reg));
                            kinds[j] = LineKind::Move { dst: load_reg, src: load_reg, is_32bit: true };
                            changed = true;
                        } else if store_reg == load_reg {
                            // Same register: eliminate the load entirely
                            kinds[j] = LineKind::Nop;
                            changed = true;
                        } else {
                            // Different register: replace load with mov
                            let reg_fmt = if store_word { wreg_name } else { xreg_name };
                            lines[j] = format!("    mov {}, {}", reg_fmt(load_reg), reg_fmt(store_reg));
                            kinds[j] = LineKind::Move { dst: load_reg, src: store_reg, is_32bit: store_word };
                            changed = true;
                        }
                    }
                    // str wN, [sp, #off] followed by ldrsw xM, [sp, #off]
                    // The value was just stored as a word; sign-extending load can be replaced
                    // with sxtw xM, wN (or eliminated if same reg).
                    LineKind::LoadswSp { reg: load_reg, offset: load_off }
                        if store_off == load_off && store_word =>
                    {
                        lines[j] = format!("    sxtw {}, {}", xreg_name(load_reg), wreg_name(store_reg));
                        kinds[j] = LineKind::Sxtw { dst: load_reg, src: store_reg };
                        changed = true;
                    }
                    _ => {}
                }
            }
            // Stored again, at the same width, before anything reads the
            // slot (a parameter's slot written by the prologue and by its
            // value's spill, `str x2, [sp, #96]; str x3, [sp, #104]` twice):
            // the first store goes. Only straight-line code, and nothing
            // else naming sp, may come between, and nothing reading memory:
            // the slot's address may have been taken before (`add x0, sp,
            // #16` passed to a call that keeps it), so a load through any
            // register may read it (`ldr w15, [x11]` with x11 that address).
            // A store through a pointer between the two reads nothing.
            let mut k = i + 1;
            let mut scanned = 0;
            while k < n && scanned < MAX_STORE_OVER_SCAN {
                if kinds[k] != LineKind::Nop {
                    scanned += 1;
                }
                match kinds[k] {
                    LineKind::Nop => {}
                    LineKind::StoreSp { offset, is_word, .. } if offset == store_off && is_word == store_word => {
                        kinds[i] = LineKind::Nop;
                        changed = true;
                        break;
                    }
                    LineKind::StoreSp { offset, is_word, .. } => {
                        let (a, b) = (offset, offset + if is_word { 4 } else { 8 });
                        let (c, d) = (store_off, store_off + if store_word { 4 } else { 8 });
                        if a < d && c < b {
                            break;
                        }
                    }
                    LineKind::Label | LineKind::Branch | LineKind::CondBranch | LineKind::CmpBranch
                    | LineKind::Call | LineKind::Ret => break,
                    _ => {
                        let t = &lines[k];
                        let reads_memory = t.contains('[')
                            && !split_insn(t).is_some_and(|(m, _)| matches!(m, "str" | "strb" | "strh" | "stur" | "sturb" | "sturh" | "stp"));
                        if t.contains("sp") || reads_memory || classify_access(t, kinds[k]) == Access::Barrier {
                            break;
                        }
                    }
                }
                k += 1;
            }
        }
        i += 1;
    }
    changed
}

// ── Pass 2: Redundant branch elimination ─────────────────────────────────────
//
// Pattern: b .LBBN  ;  .LBBN:  (branch to immediately next label)
// Falls through naturally, so the branch is redundant.

/// A reload of a stack slot that a register still holds, from a load of it
/// or a store to it earlier in straight-line code, becomes a move from that
/// register, or goes when it is the same one: a value left on the stack is
/// loaded at each use, and sqlite3VdbeExec reloads them a few lines apart
/// (`ldr x0, [sp, #3040]` twice around an unrelated store of a byte).
/// A store of a register to the slot it holds goes too.
/// What is held is forgotten at labels, branches and calls, at any store
/// other than of a whole x or w register to a slot (a store through a
/// pointer may write a slot whose address was taken), at anything moving
/// sp, and at any line not known to write no memory; and a register's
/// entries when it is written.
fn forward_held_slots(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    // (offset, is_word) -> register holding it.
    let mut held: Vec<(i32, bool, u8, bool)> = Vec::new();
    let size = |w: bool| if w { 4 } else { 8 };
    for i in 0..n {
        match kinds[i] {
            LineKind::Nop => continue,
            LineKind::LoadSp { reg, offset, is_word } => {
                if let Some(&(_, _, s, ext)) = held.iter().find(|&&(o, w, _, _)| o == offset && w == is_word) {
                    if s == reg && is_word && !ext {
                        // The register holds what was stored from its w half;
                        // the reload also zeroed its upper half, which a
                        // later 64-bit use may read: keep that as mov wN, wN.
                        lines[i] = format!("    mov {}, {}", wreg_name(reg), wreg_name(reg));
                        kinds[i] = LineKind::Move { dst: reg, src: reg, is_32bit: true };
                        if let Some(e) = held.iter_mut().find(|e| e.0 == offset && e.1 && e.2 == reg) {
                            e.3 = true;
                        }
                    } else if s == reg {
                        kinds[i] = LineKind::Nop;
                    } else {
                        let name = if is_word { wreg_name } else { xreg_name };
                        lines[i] = format!("    mov {}, {}", name(reg), name(s));
                        kinds[i] = LineKind::Move { dst: reg, src: s, is_32bit: is_word };
                    }
                    changed = true;
                    held.retain(|&(_, _, r, _)| r != reg || r == s);
                    continue;
                }
                held.retain(|&(_, _, r, _)| r != reg);
                if reg < 31 {
                    held.push((offset, is_word, reg, true));
                }
                continue;
            }
            LineKind::StoreSp { reg, offset, is_word } => {
                // Storing back the register the slot still holds (a phi's
                // copies through a temporary, its source and destination
                // sharing a slot: sqlite3VdbeExec's values carried around
                // its dispatch loop, reloaded and stored at every latch).
                if reg < 31 && held.iter().any(|&(o, w, r, _)| (o, w, r) == (offset, is_word, reg)) {
                    kinds[i] = LineKind::Nop;
                    changed = true;
                    continue;
                }
                let end = offset + size(is_word);
                held.retain(|&(o, w, _, _)| o + size(w) <= offset || end <= o);
                if reg < 31 {
                    held.push((offset, is_word, reg, !is_word));
                }
                continue;
            }
            _ => {}
        }
        if held.is_empty() {
            continue;
        }
        let Some((mn, ops)) = split_insn(&lines[i]) else {
            // A label or directive.
            held.clear();
            continue;
        };
        let info = line_info(&lines[i], kinds[i], &|_| None);
        let plain_load = matches!(mn, "ldr" | "ldrb" | "ldrh" | "ldrsb" | "ldrsh" | "ldrsw" | "ldp" | "ldpsw" | "ldur" | "ldurb" | "ldurh");
        let known = plain_load || matches!(kinds[i], LineKind::Move { .. } | LineKind::MoveImm { .. } | LineKind::MoveWide { .. } | LineKind::Sxtw { .. })
            || matches!(classify_access(&lines[i], kinds[i]), Access::Write { .. } | Access::ReadOnly);
        let writeback = ops.contains("]!") || ops.contains("],");
        let uses_sp = ops.split([',', '[', ']', ' ']).any(|t| t == "sp" || t == "wsp");
        if !known || mn.starts_with("st") || !matches!(info.flow, Flow::Next) || matches!(kinds[i], LineKind::Call | LineKind::Label)
            || (uses_sp && (!plain_load || writeback)) {
            held.clear();
            continue;
        }
        // Written registers, including a writeback base.
        let mut defs = info.defs;
        if writeback {
            defs |= regs_in(ops);
        }
        held.retain(|&(_, _, r, _)| r >= 31 || defs & (1 << r) == 0);
    }
    changed
}

fn eliminate_redundant_branches(lines: &[String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    for i in 0..n {
        if kinds[i] == LineKind::Branch {
            if let Some(target) = branch_target(&lines[i]) {
                // Find next non-Nop line
                // Any of the labels directly after the branch.
                let mut j = i + 1;
                while j < n && matches!(kinds[j], LineKind::Nop | LineKind::Label) {
                    if kinds[j] == LineKind::Label && label_name(&lines[j]) == Some(target) {
                        kinds[i] = LineKind::Nop;
                        changed = true;
                        break;
                    }
                    j += 1;
                }
            }
        }
    }
    changed
}

/// Delete `.L` local labels that nothing references, so branches separated by
/// them (e.g. a leftover `.Lskip_N:`) become adjacent for the other passes.
fn eliminate_unreferenced_labels(lines: &[String], kinds: &mut [LineKind], n: usize) -> bool {
    let is_sym_char = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '$';
    let mut referenced: std::collections::HashSet<&str> = std::collections::HashSet::new();
    for i in 0..n {
        if !matches!(kinds[i], LineKind::Nop | LineKind::Label) {
            referenced.extend(lines[i].split(|c: char| !is_sym_char(c)).filter(|t| t.starts_with(".L")));
        }
    }
    let mut changed = false;
    for i in 0..n {
        if kinds[i] == LineKind::Label {
            if let Some(name) = label_name(&lines[i]) {
                if name.starts_with(".L") && name.chars().all(is_sym_char) && !referenced.contains(name) {
                    kinds[i] = LineKind::Nop;
                    changed = true;
                }
            }
        }
    }
    changed
}

// ── Pass 3: Self-move elimination ────────────────────────────────────────────
//
// Pattern: mov xN, xN — no-op

fn eliminate_self_moves(kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    for i in 0..n {
        if let LineKind::Move { dst, src, is_32bit } = kinds[i] {
            if dst == src && !is_32bit {
                // Only eliminate 64-bit self-moves (mov xN, xN).
                // On AArch64, `mov wN, wN` zeros the upper 32 bits of xN,
                // so it is NOT a true no-op and must be preserved.
                kinds[i] = LineKind::Nop;
                changed = true;
            }
        }
    }
    changed
}

/// The number of a SIMD/FP register operand (`v1.8h`, `q1`, `d1`, ...).
fn vreg_num(op: &str) -> Option<u8> {
    let op = op.trim_fast().trim_start_matches('{').trim_fast();
    let rest = op.strip_prefix(['v', 'q', 'd', 's', 'h', 'b'])?;
    let digits = rest.split(|c: char| !c.is_ascii_digit()).next()?;
    digits.parse::<u8>().ok().filter(|&r| r < 32 && (rest.len() == digits.len() || rest[digits.len()..].starts_with(['.', '}', '['])))
}

/// Whether the line writes SIMD register r (its first operand, unless a store).
fn writes_vreg(line: &str, r: u8) -> bool {
    let Some((m, ops)) = split_insn(line) else { return false };
    !m.starts_with("st") && vreg_num(first_and_rest(ops).0) == Some(r)
}

/// Whether the line names SIMD register r at all.
fn mentions_vreg(line: &str, r: u8) -> bool {
    let Some((_, ops)) = split_insn(line) else { return false };
    ops.split([',', ' ', '{', '}']).any(|t| vreg_num(t) == Some(r))
}

/// `dup vN.<T>, wR`: (N, R).
fn dup_parts(line: &str) -> Option<(u8, u8)> {
    let (m, ops) = split_insn(line)?;
    if m != "dup" {
        return None;
    }
    let (d, s) = first_and_rest(ops);
    let s = s.trim_fast().trim_start_matches(',').trim_fast();
    if !d.trim_fast().starts_with('v') {
        return None;
    }
    Some((vreg_num(d)?, gpr_operand(s)?))
}

/// A `dup vN, wR` repeating an earlier one, with no label, jump or call
/// between and nothing writing vN or R: unrolled vector operations each
/// broadcast the same scalar (slide_hash's window size).
fn eliminate_repeated_dups(lines: &[String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        let Some((v, r)) = dup_parts(&lines[i]) else { continue };
        for k in i + 1..n {
            if kinds[k] == LineKind::Nop {
                continue;
            }
            if matches!(kinds[k], LineKind::Label | LineKind::Call | LineKind::Branch | LineKind::Ret) {
                break;
            }
            if lines[k].trim_fast() == lines[i].trim_fast() {
                kinds[k] = LineKind::Nop;
                changed = true;
                continue;
            }
            if writes_vreg(&lines[k], v) || line_info(&lines[k], kinds[k], &|_| None).defs & (1 << r) != 0 {
                break;
            }
        }
    }
    changed
}

/// A `dup vN, wR` in a one-block loop (a label only the loop's closing
/// branch targets, no other branch or call in it) that writes vN before
/// anything there reads it, where nothing else writes vN or R, moves to
/// just before the loop.
fn hoist_loop_invariant_dups(lines: Vec<String>, kinds: Vec<LineKind>) -> (Vec<String>, Vec<LineKind>) {
    let n = lines.len();
    let mut moves: Vec<(usize, usize)> = Vec::new();
    for s in 0..n {
        if kinds[s] != LineKind::Label {
            continue;
        }
        let Some(name) = label_name(&lines[s]) else { continue };
        let mut e = None;
        for k in s + 1..n {
            match kinds[k] {
                LineKind::Nop => {}
                LineKind::CondBranch => {
                    if cond_branch_parts(&lines[k]).is_some_and(|(_, t)| t == name) {
                        e = Some(k);
                    }
                    break;
                }
                LineKind::Label | LineKind::Call | LineKind::Branch | LineKind::CmpBranch | LineKind::Ret => break,
                _ => {}
            }
        }
        let Some(e) = e else { continue };
        // Only a loop with a broadcast in it needs the whole-file search
        // below (searching for every loop's label took SQLite 1.6 seconds).
        if !(s + 1..e).any(|d| kinds[d] != LineKind::Nop && dup_parts(&lines[d]).is_some()) {
            continue;
        }
        let mentions_label = |line: &str| line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.')).any(|t| t == name);
        if (0..n).any(|k| k != s && k != e && kinds[k] != LineKind::Nop && mentions_label(&lines[k])) {
            continue;
        }
        for d in s + 1..e {
            if kinds[d] == LineKind::Nop {
                continue;
            }
            let Some((v, r)) = dup_parts(&lines[d]) else { continue };
            let live = |k: usize| kinds[k] != LineKind::Nop;
            let read_before = (s + 1..d).any(|k| live(k) && mentions_vreg(&lines[k], v));
            let other_write = (s + 1..e).any(|k| k != d && live(k) && writes_vreg(&lines[k], v));
            let src_written = (s + 1..e).any(|k| live(k) && line_info(&lines[k], kinds[k], &|_| None).defs & (1 << r) != 0);
            if !read_before && !other_write && !src_written {
                moves.push((d, s));
            }
        }
    }
    if moves.is_empty() {
        return (lines, kinds);
    }
    let moved: std::collections::HashSet<usize> = moves.iter().map(|m| m.0).collect();
    let mut before: std::collections::HashMap<usize, Vec<usize>> = std::collections::HashMap::new();
    for &(d, s) in &moves {
        before.entry(s).or_default().push(d);
    }
    let (mut out_lines, mut out_kinds) = (Vec::with_capacity(n), Vec::with_capacity(n));
    for k in 0..n {
        if moved.contains(&k) {
            continue;
        }
        for &d in before.get(&k).into_iter().flatten() {
            out_lines.push(lines[d].clone());
            out_kinds.push(kinds[d]);
        }
        out_lines.push(lines[k].clone());
        out_kinds.push(kinds[k]);
    }
    (out_lines, out_kinds)
}

/// `add|sub xT, xB, #k` whose only reads are the addresses of following
/// q-register loads and stores (`ldr q0, [xT]`, `str q0, [xT]`), with T dead
/// or rewritten after them and B unchanged, folds into them:
/// `ldur q0, [xB, #-k]`. An unrolled vector loop addresses each 16 bytes
/// from one pointer.
fn fold_offset_into_vec_access(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let live = live_out_all(lines, kinds, n);
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        let Some((m, ops)) = split_insn(&lines[i]) else { continue };
        let p: Vec<&str> = ops.split(',').map(str::trim).collect();
        let sign = match m { "add" => 1, "sub" => -1, _ => continue };
        let [t, b, k] = p[..] else { continue };
        let (Some(t), Some(b)) = (gpr_operand(t), gpr_operand(b)) else { continue };
        let Some(k) = k.strip_prefix('#').and_then(|k| k.parse::<i64>().ok()) else { continue };
        if !p[0].starts_with('x') || !p[1].starts_with('x') || t == b || t > 28 || b > 28 {
            continue;
        }
        let off = sign * k;
        let scaled_q = (0..=65520).contains(&off) && off % 16 == 0;
        let unscaled = (-256..=255).contains(&off);
        if !scaled_q && !unscaled {
            continue;
        }
        let addr = format!("[{}]", xreg_name(t));
        let mut uses = Vec::new();
        let mut ok = false;
        for j in i + 1..n {
            if kinds[j] == LineKind::Nop {
                continue;
            }
            if matches!(kinds[j], LineKind::Label | LineKind::Call | LineKind::Branch | LineKind::CondBranch
                | LineKind::CmpBranch | LineKind::Ret) {
                break;
            }
            let Some((mj, oj)) = split_insn(&lines[j]) else { break };
            let (reg, rest) = first_and_rest(oj);
            let rest = rest.trim_fast().trim_start_matches(',').trim_fast();
            if matches!(mj, "ldr" | "str") && reg.trim_fast().starts_with('q') && rest == addr {
                uses.push(j);
                if live[j] & (1 << t) == 0 {
                    ok = true;
                    break;
                }
                continue;
            }
            let info = line_info(&lines[j], kinds[j], &|_| None);
            if info.uses & (1 << t) != 0 || info.defs & (1 << b) != 0 {
                break;
            }
            if info.defs & (1 << t) != 0 {
                ok = true;
                break;
            }
        }
        if !ok || uses.is_empty() {
            continue;
        }
        for &j in &uses {
            let (mj, oj) = split_insn(&lines[j]).unwrap();
            let reg = first_and_rest(oj).0.trim_fast().to_string();
            let op = if scaled_q {
                mj
            } else if mj == "ldr" {
                "ldur"
            } else {
                "stur"
            };
            lines[j] = format!("    {} {}, [{}, #{}]", op, reg, xreg_name(b), off);
            kinds[j] = classify_line(&lines[j]);
        }
        lines[i].clear();
        kinds[i] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// `cmp A, B; b.cc L; cmp A, B`: the second compare sets the flags the
/// first left (the branch changes neither them nor A and B), and is only
/// reached through the branch's fall-through. `a < b || a == b && ...`
/// tests the same pair twice (pqdownheap's `smaller`).
fn eliminate_repeated_compares(lines: &[String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let next = |kinds: &[LineKind], mut k: usize| {
        while k < n && kinds[k] == LineKind::Nop {
            k += 1;
        }
        k
    };
    for i in 0..n {
        if kinds[i] != LineKind::Compare {
            continue;
        }
        let j = next(kinds, i + 1);
        if j >= n || kinds[j] != LineKind::CondBranch {
            continue;
        }
        let k = next(kinds, j + 1);
        if k < n && kinds[k] == LineKind::Compare && lines[k].trim_fast() == lines[i].trim_fast() {
            kinds[k] = LineKind::Nop;
            changed = true;
        }
    }
    changed
}

// ── Pass 4: Move chain optimization ──────────────────────────────────────────
//
// Pattern: mov A, B  ;  mov C, A → mov C, B
// This allows the first mov to potentially be dead-eliminated later.

fn eliminate_move_chains(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let mut i = 0;
    while i + 1 < n {
        match kinds[i] {
            LineKind::Move { dst: dst1, src: src1, is_32bit: is_32bit1 } => {
                // Find next non-Nop instruction
                let mut j = i + 1;
                while j < n && kinds[j] == LineKind::Nop {
                    j += 1;
                }
                if j < n {
                    if let LineKind::Move { dst: dst2, src: src2, is_32bit: is_32bit2 } = kinds[j] {
                        // mov dst1, src1 ; mov dst2, dst1 → mov dst2, src1
                        // Only safe when both moves use the same width.
                        if src2 == dst1 && dst2 != src1 && is_32bit1 == is_32bit2 {
                            let reg_fmt = if is_32bit2 { wreg_name } else { xreg_name };
                            lines[j] = format!("    mov {}, {}", reg_fmt(dst2), reg_fmt(src1));
                            kinds[j] = LineKind::Move { dst: dst2, src: src1, is_32bit: is_32bit2 };
                            changed = true;
                        }
                    }
                }
            }
            LineKind::MoveImm { dst: dst1 } | LineKind::MoveWide { dst: dst1 } => {
                // mov xN, #imm ; mov xM, xN → mov xM, #imm (copy the immediate)
                // Only when dst1 is a scratch register (x0-x15) not callee-saved
                if dst1 <= 15 {
                    let mut j = i + 1;
                    while j < n && kinds[j] == LineKind::Nop {
                        j += 1;
                    }
                    if j < n {
                        if let LineKind::Move { dst: dst2, src: src2, is_32bit: _ } = kinds[j] {
                            if src2 == dst1 {
                                // Copy the immediate instruction, retargeted to dst2
                                let old_line = lines[i].trim_fast();
                                // Replace the register in the first instruction
                                if let Some(new_line) = retarget_move_imm(old_line, dst2) {
                                    lines[j] = format!("    {}", new_line);
                                    kinds[j] = LineKind::MoveImm { dst: dst2 };
                                    changed = true;
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
    changed
}

/// Retarget a move-immediate instruction to a different destination register.
/// E.g., `mov x0, #5` with new dest x14 → `mov x14, #5`
fn retarget_move_imm(line: &str, new_dst: u8) -> Option<String> {
    // Handle: mov xN, #imm  /  mov xN, :lo12:sym  /  movz xN, #imm  /  movn xN, #imm
    for prefix in &["mov ", "movz ", "movn "] {
        if let Some(rest) = line.strip_prefix(prefix) {
            if let Some((_old_reg, imm_part)) = rest.split_once(", ") {
                let new_reg = if line.contains('w') && !imm_part.starts_with('w') {
                    // If original used w-register (e.g., mov w0, #5)
                    // check if the source had 'w' prefix
                    let old_first = rest.chars().next()?;
                    if old_first == 'w' {
                        wreg_name(new_dst)
                    } else {
                        xreg_name(new_dst)
                    }
                } else {
                    xreg_name(new_dst)
                };
                return Some(format!("{}{}, {}", prefix, new_reg, imm_part));
            }
        }
    }
    None
}

// ── Pass 5: Branch-over-branch fusion ────────────────────────────────────────
//
// Pattern:
//   b.cc .Lskip_N
//   b .target
//   .Lskip_N:
//
// Transform to:
//   b.!cc .target
//
// This is a very common pattern from the codegen: it emits a conditional branch
// to skip over an unconditional branch.

/// Where each label is in the assembly and how many lines that are neither
/// Nop nor a label precede each line, for estimating branch distances.
/// Built once per pass: searching the whole assembly for each branch's label
/// made fuse_branch_over_branch quadratic, 28 of the 43 seconds SQLite took
/// to compile.
struct BranchDistances {
    label_at: std::collections::HashMap<String, usize>,
    before: Vec<usize>,
}

impl BranchDistances {
    fn new(lines: &[String], kinds: &[LineKind]) -> Self {
        let mut label_at = std::collections::HashMap::new();
        let mut before = Vec::with_capacity(lines.len() + 1);
        let mut count = 0;
        for (idx, line) in lines.iter().enumerate() {
            before.push(count);
            if kinds[idx] == LineKind::Label {
                if let Some(name) = line.trim_fast().strip_suffix(':') {
                    label_at.entry(name.to_string()).or_insert(idx);
                }
            } else if kinds[idx] != LineKind::Nop {
                count += 1;
            }
        }
        before.push(count);
        BranchDistances { label_at, before }
    }

    /// The distance (in instructions) from position `from` to the label
    /// `target`, or None if the label is not found. Lines removed since
    /// `new` still count, so the estimate errs long.
    fn distance(&self, from: usize, target: &str) -> Option<usize> {
        let idx = *self.label_at.get(target)?;
        let (lo, hi) = if from < idx { (from, idx) } else { (idx, from) };
        Some(self.before[hi] - self.before[lo])
    }
}

/// Maximum number of instructions a b.cond can reach (±1MB = ±262144 instructions).
/// Use a conservative threshold of 200,000 to leave margin.
const COND_BRANCH_SAFE_DISTANCE: usize = 200_000;

/// The inverse of a conditional branch, retargeted: `b.cc` becomes `b.!cc`,
/// `cbz` becomes `cbnz` and vice versa. None for `tbz`/`tbnz`, whose
/// +/-32KB range is too short to retarget safely.
fn invert_branch(line: &str, target: &str) -> Option<String> {
    if let Some((cc, _)) = cond_branch_parts(line) {
        return invert_condition(cc).map(|inv| format!("    b.{} {}", inv, target));
    }
    let (mnemonic, ops) = split_insn(line)?;
    let inv = match mnemonic {
        "cbz" => "cbnz",
        "cbnz" => "cbz",
        _ => return None,
    };
    Some(format!("    {} {}, {}", inv, first_and_rest(ops).0, target))
}

/// Target label of `b.cc`, `cbz`, or `cbnz`.
/// A branch (`b`, `b.cc`, `cbz`, `cbnz`) to a label whose block is only
/// `b .L2` goes to .L2 directly (a lowered phi whose copies all coalesced
/// leaves such blocks on the edges it split).
fn thread_jumps(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut label_at: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for i in 0..n {
        if kinds[i] == LineKind::Label {
            if let Some(name) = label_name(&lines[i]) {
                label_at.insert(name.to_string(), i);
            }
        }
    }
    // The target of the jump that is a label's first instruction, if any.
    let jump_of = |label: &str, kinds: &[LineKind], lines: &[String]| -> Option<String> {
        let mut k = *label_at.get(label)? + 1;
        while k < n && matches!(kinds[k], LineKind::Nop | LineKind::Label) {
            k += 1;
        }
        (k < n && kinds[k] == LineKind::Branch).then(|| branch_target(&lines[k]).map(str::to_string)).flatten()
    };
    let mut changed = false;
    for i in 0..n {
        let target = match kinds[i] {
            LineKind::Branch => branch_target(&lines[i]),
            LineKind::CondBranch | LineKind::CmpBranch => cond_target(&lines[i]),
            _ => None,
        };
        let Some(target) = target.map(str::to_string) else { continue };
        let mut t = target.clone();
        for _ in 0..4 {
            match jump_of(&t, kinds, lines) {
                Some(next) if next != t && next != target => t = next,
                _ => break,
            }
        }
        if t != target {
            let at = lines[i].rfind(target.as_str()).expect("branch names its target");
            lines[i].replace_range(at..at + target.len(), &t);
            kinds[i] = classify_line(&lines[i]);
            changed = true;
        }
    }
    changed
}

/// Instructions after an unconditional branch or return, up to the next
/// label (or directive), can never run.
fn eliminate_unreachable_after_jumps(lines: &[String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let mut i = 0;
    while i < n {
        let jump = (kinds[i] == LineKind::Branch && branch_target(&lines[i]).is_some()) || kinds[i] == LineKind::Ret;
        i += 1;
        if !jump {
            continue;
        }
        while i < n && kinds[i] != LineKind::Label {
            if kinds[i] != LineKind::Nop {
                if lines[i].trim_start().starts_with('.') {
                    break;
                }
                kinds[i] = LineKind::Nop;
                changed = true;
            }
            i += 1;
        }
    }
    changed
}

fn cond_target(line: &str) -> Option<&str> {
    if let Some((_, t)) = cond_branch_parts(line) {
        return Some(t);
    }
    let (mnemonic, ops) = split_insn(line)?;
    matches!(mnemonic, "cbz" | "cbnz").then(|| last_operand(ops))
}

fn fuse_branch_over_branch(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let mut distances: Option<BranchDistances> = None;
    let mut i = 0;
    while i + 2 < n {
        if matches!(kinds[i], LineKind::CondBranch | LineKind::CmpBranch) {
            // Find the next two non-Nop instructions
            let mut j = i + 1;
            while j < n && kinds[j] == LineKind::Nop {
                j += 1;
            }
            if j >= n {
                i += 1;
                continue;
            }
            let mut k = j + 1;
            while k < n && kinds[k] == LineKind::Nop {
                k += 1;
            }
            if k >= n {
                i += 1;
                continue;
            }

            // Check pattern: b.cc .skip ; b .target ; .skip:
            if kinds[j] == LineKind::Branch && kinds[k] == LineKind::Label {
                if let (Some(skip_target), Some(real_target), Some(lbl)) = (
                    cond_target(&lines[i]),
                    branch_target(&lines[j]),
                    label_name(&lines[k]),
                ) {
                    if skip_target == lbl {
                        // Check if the real target is within safe b.cond range.
                        // If the label isn't found in this snippet (external target),
                        // assume it's in range since the unconditional branch already
                        // reached it, and b.cond has ±1MB range which is generous.
                        let in_range = distances.get_or_insert_with(|| BranchDistances::new(lines, kinds))
                            .distance(i, real_target)
                            .is_none_or(|d| d < COND_BRANCH_SAFE_DISTANCE);
                        if in_range {
                            if let Some(inverted) = invert_branch(&lines[i], real_target) {
                                // Replace conditional branch with inverted condition to real target
                                lines[i] = inverted;
                                // kinds[i] stays as CondBranch/CmpBranch
                                // Remove the unconditional branch
                                kinds[j] = LineKind::Nop;
                                // Keep the label (might be targeted by other branches)
                                changed = true;
                            }
                        }
                    }
                }
            }
        }
        i += 1;
    }
    changed
}

// ── Global register copy propagation ─────────────────────────────────────────
//
// After store forwarding converts loads into register moves, propagate those
// copies into subsequent instructions. For `mov xDST, xSRC`, replace
// references to xDST with xSRC in the immediately following instruction
// (within the same basic block).

fn propagate_register_copies(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;

    for i in 0..n {
        // Only process 64-bit register-to-register moves
        let (dst, src) = match kinds[i] {
            LineKind::Move { dst, src, is_32bit: false } => {
                // Don't propagate sp/fp moves
                if dst >= 29 || src >= 29 {
                    continue;
                }
                (dst, src)
            }
            _ => continue,
        };

        // Find the next non-Nop instruction
        let mut j = i + 1;
        while j < n && kinds[j] == LineKind::Nop {
            j += 1;
        }
        if j >= n {
            continue;
        }

        // Don't propagate across control flow boundaries or into instructions
        // with multiple destination registers (like ldp which has two dest regs
        // after the mnemonic, but our replace_source_reg_in_instruction only
        // treats the first operand as dest).
        match kinds[j] {
            LineKind::Label | LineKind::Branch | LineKind::Ret | LineKind::Directive
            | LineKind::LoadPairSp | LineKind::Call => continue,
            _ => {}
        }
        // Also skip ldp/ldaxr/ldxr/stxr by checking instruction text,
        // since these have multiple dest registers or complex operand semantics
        let trimmed_j = lines[j].trim_fast();
        if trimmed_j.starts_with("ldp ")
            || trimmed_j.starts_with("ldaxr ")
            || trimmed_j.starts_with("ldxr ")
            || trimmed_j.starts_with("stxr ")
            || trimmed_j.starts_with("ldaxp ")
            || trimmed_j.starts_with("ldxp ")
            || trimmed_j.starts_with("cas ")
        {
            continue;
        }

        // Try to replace references to dst with src in line j. Skip lines with
        // relocations or literals, whose symbol names may look like registers.
        let old_line = &lines[j];
        let dst_name = xreg_name(dst);
        if !old_line.contains(dst_name) || old_line.contains(':') || old_line.contains('@') || old_line.contains('=') {
            continue;
        }

        // Don't propagate into instructions that write to the same register
        // as the source (would create a self-reference)
        let src_name = xreg_name(src);

        // For move instructions, replace the source operand
        match kinds[j] {
            LineKind::Move { dst: dst2, src: src2, is_32bit: false } if src2 == dst => {
                // mov X, dst -> mov X, src
                if dst2 != src {
                    lines[j] = format!("    mov {}, {}", xreg_name(dst2), src_name);
                    kinds[j] = LineKind::Move { dst: dst2, src, is_32bit: false };
                    changed = true;
                }
            }
            _ => {
                // General case: try to replace the register in the instruction text.
                // Only replace in source operand positions (not destination).
                if let Some(new_line) = replace_source_reg_in_instruction(old_line, dst_name, src_name) {
                    lines[j] = new_line;
                    kinds[j] = classify_line(&lines[j]);
                    changed = true;
                }
            }
        }
    }
    changed
}

// ── Straight-line dataflow passes ────────────────────────────────────────────
//
// The accumulator codegen computes most results in x0 and then copies them,
// and stages operands through x1/x2. These passes clean that up within
// straight-line code. They only reason about instructions on explicit
// allowlists, whose register reads and writes are all explicit operands; any
// other line (label, branch, call, ret, unknown instruction, raw `.inst`)
// ends the scan with every register treated as live.

/// How a line uses general-purpose registers.
#[derive(Clone, Copy, PartialEq)]
enum Access {
    /// Writes only its first operand (when that is a GPR) and reads the rest.
    Write { deletable: bool },
    /// Reads all its operands and writes no GPR.
    ReadOnly,
    /// Assembler directive that cannot touch registers (`.loc`, `.cfi_*`).
    Transparent,
    /// Anything else: control flow, calls, or unknown semantics.
    Barrier,
}

fn split_insn(line: &str) -> Option<(&str, &str)> {
    let t = line.trim_fast();
    match find_whitespace(t) {
        Some(p) => Some((&t[..p], t[p..].trim_fast())),
        None => Some((t, "")),
    }
}

/// `str::trim` for text that is almost always ASCII. The passes here trim
/// and split every line many times over, and `trim` decodes UTF-8 and tests
/// each character against the Unicode White_Space set; this looks at bytes
/// and hands anything that is not ASCII to `trim`, so the result is the same.
/// Written as plain index loops: ccc is also built by rcc, where ranges and
/// iterator adapters are calls that do not get flattened.
trait FastTrim {
    fn trim_fast(&self) -> &str;
}

impl FastTrim for str {
    #[inline]
    fn trim_fast(&self) -> &str {
        let b = self.as_bytes();
        let mut i = 0;
        let mut j = b.len();
        while i < j {
            let x = b[i];
            if ascii_space(x) {
                i += 1;
            } else if x < 128 {
                break;
            } else {
                return self.trim();
            }
        }
        while j > i {
            let x = b[j - 1];
            if ascii_space(x) {
                j -= 1;
            } else if x < 128 {
                break;
            } else {
                return self.trim();
            }
        }
        // SAFETY: b[i..j] starts and ends next to ASCII bytes (or at the
        // ends of the string), so it is whole characters.
        unsafe { std::str::from_utf8_unchecked(&b[i..j]) }
    }
}

/// The ASCII characters of White_Space: space and tab to carriage return.
#[inline]
fn ascii_space(x: u8) -> bool {
    x == 32 || x.wrapping_sub(9) <= 4
}

/// `s.find(char::is_whitespace)`, by bytes while the text is ASCII.
#[inline]
fn find_whitespace(s: &str) -> Option<usize> {
    let b = s.as_bytes();
    let mut p = 0;
    while p < b.len() {
        let x = b[p];
        if ascii_space(x) {
            return Some(p);
        }
        if x >= 128 {
            return s.find(char::is_whitespace);
        }
        p += 1;
    }
    None
}

fn classify_access(line: &str, kind: LineKind) -> Access {
    if matches!(kind, LineKind::Label | LineKind::Branch | LineKind::CondBranch
        | LineKind::CmpBranch | LineKind::Ret | LineKind::Call)
    {
        return Access::Barrier;
    }
    let Some((mnemonic, ops)) = split_insn(line) else { return Access::Barrier };
    if mnemonic.starts_with('.') {
        return if mnemonic == ".loc" || mnemonic.starts_with(".cfi_") || mnemonic == ".ccc_ret_regs"
            || mnemonic == ".ccc_call_uses" {
            Access::Transparent
        } else {
            Access::Barrier
        };
    }
    // Relocations and literals carry symbol names that could look like registers.
    let has_symbol = ops.contains(':') || ops.contains('@') || ops.contains('=');
    // Address materialization (`adrp`/`adr xD, sym`; `add xD, xS, :lo12:sym`) is an
    // ordinary write when the symbol text contains nothing register-like, so
    // no pass can misread or rewrite it.
    let (first, rest) = first_and_rest(ops);
    if gpr_operand(first).is_some() && !ops.contains('[') {
        if matches!(mnemonic, "adrp" | "adr") && !rest.contains(':') && regs_in(rest) == 0 {
            return Access::Write { deletable: true };
        }
        let sym = last_operand(ops);
        if mnemonic == "add" && sym.starts_with(":lo12:") && regs_in(sym) == 0 && ops.matches(',').count() == 2 {
            return Access::Write { deletable: true };
        }
    }
    match mnemonic {
        "mov" | "movz" | "movn" | "add" | "sub" | "and" | "orr" | "eor" | "bic" | "orn"
        | "eon" | "lsl" | "lsr" | "asr" | "ror" | "mul" | "madd" | "msub" | "smull"
        | "umull" | "smulh" | "umulh" | "sdiv" | "udiv" | "neg" | "mvn" | "sxtw" | "sxth"
        | "sxtb" | "uxtb" | "uxth" | "cset" | "csetm" | "csel" | "csinc" | "csinv"
        | "csneg" | "cinc" | "cneg" | "clz" | "rbit" | "rev" | "rev16" | "rev32" | "ubfx" | "sbfx"
        | "ubfiz" | "sbfiz" | "smaddl" | "smsubl" | "fmov" | "fcvtzs" | "fcvtzu" | "umov"
        | "cls" | "crc32b" | "crc32h" | "crc32w" | "crc32x" | "crc32cb" | "crc32ch" | "crc32cw" | "crc32cx" if !has_symbol => {
            Access::Write { deletable: true }
        }
        // Flag-setting arithmetic writes its destination too; the flags may
        // be read, so it stays.
        "adds" | "subs" | "ands" if !has_symbol => Access::Write { deletable: false },
        // Loads write their destination; never delete them (volatile/MMIO).
        // Pre/post-index forms also write the base register.
        "ldr" | "ldrb" | "ldrh" | "ldrsb" | "ldrsh" | "ldrsw" | "ldur" | "ldurb" | "ldurh"
        | "ldursb" | "ldursh" | "ldursw"
            if !has_symbol && !ops.contains("]!") && !ops.contains("],") =>
        {
            Access::Write { deletable: false }
        }
        "str" | "strb" | "strh" | "stur" | "sturb" | "sturh" | "ld2" | "cmp" | "cmn" | "tst"
        | "fcmp" | "fcmpe" | "fadd" | "fsub" | "fmul" | "fdiv" | "fneg" | "fabs" | "fsqrt"
        | "fmadd" | "fmsub" | "fnmadd" | "fnmsub" | "fmin" | "fmax" | "fminnm" | "fmaxnm"
        | "fcsel" | "fcvt" | "scvtf" | "ucvtf"
            if !has_symbol && !ops.contains("]!") && !ops.contains("],") =>
        {
            Access::ReadOnly
        }
        // A NEON lane insert, broadcast, or scalar lane extract (`dup s24, v31.s[1]`)
        // reads at most one GPR and writes no GPR.
        "dup" | "ins" if (first.starts_with('v')
            || (fp_operand(first).is_some() && regs_in(rest) == 0)) && !has_symbol => Access::ReadOnly,
        // Fused multiply-adds by element (`fmla v0.4s, v1.4s, v2.s[0]`): the
        // brackets are a lane, not an address. (`fmul` by element is above.)
        "fmla" | "fmls" if (first.starts_with('v') || fp_operand(first).is_some())
            && !has_symbol && regs_in(ops) == 0 => Access::ReadOnly,
        // A load of one lane (`ld1 {v0.s}[1], [x3]`) reads its base register.
        "ld1" if !has_symbol && is_lane_load(ops) => Access::ReadOnly,
        // Other NEON arithmetic on vector registers (ushr v1.8b, v0.8b, #1)
        // touches no GPR and no memory.
        _ if first.starts_with('v') && first.contains('.') && !ops.contains('[') && !has_symbol
            && regs_in(rest) == 0 => Access::ReadOnly,
        _ => Access::Barrier,
    }
}

/// Whether `ops` are those of an `ld1` of a single lane of one register
/// through a bare x0-x28, without writeback: `{vN.T}[i], [xB]`.
fn is_lane_load(ops: &str) -> bool {
    let Some((list, rest)) = ops.trim_fast().strip_prefix('{').and_then(|r| r.split_once('}')) else { return false };
    let Some((reg, lane_ty)) = list.trim_fast().split_once('.') else { return false };
    let Some((index, addr)) = rest.trim_fast().strip_prefix('[').and_then(|r| r.split_once(']')) else { return false };
    let Some(base) = addr.trim_fast().strip_prefix(',')
        .and_then(|a| a.trim_fast().strip_prefix('['))
        .and_then(|a| a.strip_suffix(']')) else { return false };
    reg.starts_with('v') && fp_operand(reg).is_some()
        && matches!(lane_ty, "b" | "h" | "s" | "d")
        && index.trim_fast().parse::<u8>().is_ok_and(|i| i < 16)
        && base.starts_with('x') && gpr_operand(base).is_some()
}

/// GPR number of an `xN`/`wN` operand (0-28; not fp, lr, sp, or zr).
fn gpr_operand(op: &str) -> Option<u8> {
    let op = op.trim_fast();
    let num = op.strip_prefix('x').or_else(|| op.strip_prefix('w'))?;
    let n: u8 = num.parse().ok()?;
    (n <= 28 && num.len() <= 2 && !num.starts_with('+')).then_some(n)
}

/// Whether `text` names register `n` as `xN` or `wN`.
fn mentions_reg(text: &str, n: u8) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .any(|tok| gpr_operand(tok) == Some(n))
}

/// `cmp A, #k; b.cc L; sub D, A, #k` becomes `subs D, A, #k; b.cc L` when D
/// is dead at L: subs sets the flags as cmp does. deflate's
/// `if (s->match_length >= MIN_MATCH)` and then `s->match_length - MIN_MATCH`.
fn fuse_cmp_sub_into_subs(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let next = |kinds: &[LineKind], mut k: usize| {
        k += 1;
        while k < n && kinds[k] == LineKind::Nop {
            k += 1;
        }
        k
    };
    let mut live: Option<Vec<RegSet>> = None;
    let mut changed = false;
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        let Some(("cmp", ops)) = split_insn(&lines[i]) else { continue };
        let (a, k) = first_and_rest(ops);
        let k = k.trim_fast();
        if !k.starts_with('#') || gpr_operand(a).is_none() {
            continue;
        }
        let j = next(kinds, i);
        if j >= n || kinds[j] != LineKind::CondBranch {
            continue;
        }
        let Some((m, target)) = split_insn(&lines[j]) else { continue };
        if !m.starts_with("b.") {
            continue;
        }
        let s = next(kinds, j);
        if s >= n {
            continue;
        }
        let Some(("sub", sops)) = split_insn(&lines[s]) else { continue };
        let p: Vec<&str> = sops.split(',').map(str::trim).collect();
        if p.len() != 3 || p[1] != a || p[2] != k || p[0].chars().next() != a.chars().next() {
            continue;
        }
        let Some(d) = gpr_operand(p[0]) else { continue };
        // D must be dead where the branch goes.
        let Some(t) = (0..n).find(|&x| kinds[x] == LineKind::Label && label_name(&lines[x]) == Some(target.trim_fast())) else { continue };
        let live = live.get_or_insert_with(|| live_out_all(lines, kinds, n));
        if live[t] & (1 << d) != 0 {
            continue;
        }
        lines[i] = format!("    subs {}, {}, {}", p[0], a, k);
        kinds[i] = classify_line(&lines[i]);
        kinds[s] = LineKind::Nop;
        // (Live-in at labels is unchanged: D was dead at L, and the
        // fall-through defined it anyway.)
        changed = true;
    }
    changed
}

/// `ldr A, [B, #k]` then `ldr C, [B, #k + size]` (both x or both w, at most
/// four lines apart, see below) become `ldp A, C, [B, #k]`: deflate's `s->prev` and
/// `s->head`, `s->strstart` and `s->match_start`. The second may load the
/// lower word (sqlite3BtreeIndexMoveto's `pPage->aDataEnd` and `aCellIdx`), and
/// B may be sp for loads into x0-x18. Neither A nor C may be B, nor A be C;
/// the lower offset must fit ldp's scaled 7-bit offset.
fn pair_adjacent_loads(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    // (dest, base, offset, size) of a plain `ldr` through a register.
    let parse = |line: &str| -> Option<(String, String, i64, i64)> {
        let ("ldr", ops) = split_insn(line)? else { return None };
        let (dest, addr) = first_and_rest(ops);
        let size = match dest.chars().next()? { 'x' => 8, 'w' => 4, _ => return None };
        gpr_operand(dest)?;
        let inner = addr.trim_fast().strip_prefix('[')?.strip_suffix(']')?;
        let (base, off) = match inner.split_once(',') {
            Some((b, o)) => (b.trim_fast(), o.trim_fast().strip_prefix('#')?.parse::<i64>().ok()?),
            None => (inner.trim_fast(), 0),
        };
        // From the stack only into registers no prologue saves, so that
        // a pair never looks like a restore before an epilogue.
        let stack = base == "sp" && gpr_operand(dest).is_some_and(|r| r < 19);
        if !stack && (!base.starts_with('x') || gpr_operand(base).is_none()) {
            return None;
        }
        Some((dest.to_string(), base.to_string(), off, size))
    };
    let mut changed = false;
    let mut i = 0;
    while i < n {
        if kinds[i] == LineKind::Nop {
            i += 1;
            continue;
        }
        let Some((a, b, k, size)) = parse(&lines[i]) else { i += 1; continue };
        // The partner may come up to four lines later, past lines that
        // neither store, nor write B, nor touch its destination (the
        // braided CRC loads each word next to the eor of the one before).
        let (reg_b, mut between) = (if b == "sp" { 255 } else { gpr_operand(&b).unwrap_or(255) }, 0u64);
        let mut j = i + 1;
        let mut skipped = 0;
        let pair = loop {
            while j < n && kinds[j] == LineKind::Nop {
                j += 1;
            }
            if j >= n {
                break None;
            }
            if let Some(p) = parse(&lines[j]).filter(|p| p.1 == b && (p.2 == k + size || p.2 == k - size)) {
                break Some(p);
            }
            let info = line_info(&lines[j], kinds[j], &|_| None);
            let stores = split_insn(&lines[j]).is_none_or(|(m, _)| m.starts_with("st"));
            if skipped == 4 || stores || !matches!(info.flow, Flow::Next) || matches!(kinds[j], LineKind::Label | LineKind::Call)
                || (reg_b != 255 && info.defs & (1 << reg_b) != 0) || (b == "sp" && lines[j].contains("sp")) {
                break None;
            }
            between |= (info.uses | info.defs) as u64;
            skipped += 1;
            j += 1;
        };
        let Some((c, b2, k2, size2)) = pair else { i += 1; continue };
        let reg = |r: &str| gpr_operand(r);
        let lo = k.min(k2);
        let fits = lo % size == 0 && (-64 * size..=63 * size).contains(&lo);
        let clear = reg(&c).is_some_and(|r| between & (1 << r) == 0);
        let base_reg = if b == "sp" { None } else { reg(&b) };
        if b2 == b && size2 == size && (k2 == k + size || k2 == k - size) && fits && clear
            && reg(&a) != base_reg && reg(&c) != base_reg && reg(&a) != reg(&c)
        {
            let (first, second) = if k2 > k { (&a, &c) } else { (&c, &a) };
            lines[i] = format!("    ldp {}, {}, [{}, #{}]", first, second, b, lo);
            kinds[i] = classify_line(&lines[i]);
            kinds[j] = LineKind::Nop;
            changed = true;
            i = j + 1;
        } else {
            i += 1;
        }
    }
    changed
}

/// `str A, [B, #k]` and `str C, [B, #k + size]` (both x or both w, in
/// either order, at most four lines apart) become `stp A, C, [B, #k]` at
/// the later store: sqlite3Int64ToText and sqlite3FpDecode filling their
/// stack buffers and locals. Nothing between may load or store, branch,
/// call, write B, or write the earlier store's register, which the pair
/// reads later than the store did. Registers x19-x30 stay out, so a
/// prologue's saves never pair with the body's stores; k must fit stp's
/// scaled 7-bit offset.
fn pair_adjacent_stores(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    // (source, base, offset, size) of a plain `str` through a register or sp.
    let parse = |line: &str| -> Option<(String, String, i64, i64)> {
        let ("str", ops) = split_insn(line)? else { return None };
        let (src, addr) = first_and_rest(ops);
        let size = match src.chars().next()? { 'x' => 8, 'w' => 4, _ => return None };
        if !matches!(src, "xzr" | "wzr") && gpr_operand(src).is_none_or(|r| r >= 19) {
            return None;
        }
        let inner = addr.trim_fast().strip_prefix('[')?.strip_suffix(']')?;
        let (base, off) = match inner.split_once(',') {
            Some((b, o)) => (b.trim_fast(), o.trim_fast().strip_prefix('#')?.parse::<i64>().ok()?),
            None => (inner.trim_fast(), 0),
        };
        if base != "sp" && !(base.starts_with('x') && gpr_operand(base).is_some()) {
            return None;
        }
        Some((src.to_string(), base.to_string(), off, size))
    };
    let mut changed = false;
    let mut i = 0;
    while i < n {
        if kinds[i] == LineKind::Nop {
            i += 1;
            continue;
        }
        let Some((a, b, k, size)) = parse(&lines[i]) else { i += 1; continue };
        let reg_b = if b == "sp" { None } else { gpr_operand(&b) };
        let reg_a = gpr_operand(&a);
        let mut j = i + 1;
        let mut skipped = 0;
        let pair = loop {
            while j < n && kinds[j] == LineKind::Nop {
                j += 1;
            }
            if j >= n {
                break None;
            }
            if let Some(p) = parse(&lines[j]).filter(|p| p.1 == b && p.3 == size && (p.2 == k + size || p.2 == k - size)) {
                break Some(p);
            }
            let info = line_info(&lines[j], kinds[j], &|_| None);
            let mem = split_insn(&lines[j]).is_none_or(|(m, _)| m.starts_with("st") || m.starts_with("ld"));
            let writes = |r: Option<u8>| r.is_some_and(|r| info.defs & (1 << r) != 0);
            if skipped == 4 || mem || !matches!(info.flow, Flow::Next) || info.uses == ALL_REGS
                || matches!(kinds[j], LineKind::Label | LineKind::Call) || writes(reg_b) || writes(reg_a)
                || (b == "sp" && lines[j].contains("sp")) {
                break None;
            }
            skipped += 1;
            j += 1;
        };
        let Some((c, _, k2, _)) = pair else { i += 1; continue };
        let (lo, first, second) = if k2 > k { (k, &a, &c) } else { (k2, &c, &a) };
        if lo % size != 0 || !(-64 * size..=63 * size).contains(&lo) {
            i += 1;
            continue;
        }
        lines[j] = format!("    stp {}, {}, [{}, #{}]", first, second, b, lo);
        kinds[j] = classify_line(&lines[j]);
        kinds[i] = LineKind::Nop;
        changed = true;
        i = j + 1;
    }
    changed
}

/// Split operands into (first operand, everything after the first comma).
fn first_and_rest(ops: &str) -> (&str, &str) {
    match ops.find(',') {
        Some(p) => (ops[..p].trim_fast(), &ops[p + 1..]),
        None => (ops.trim_fast(), ""),
    }
}

/// Whether register `r` is overwritten before being read, scanning forward
/// from line `start` through straight-line code.
fn reg_dead_after(lines: &[String], kinds: &[LineKind], start: usize, n: usize, r: u8) -> bool {
    for k in start..n {
        if kinds[k] == LineKind::Nop {
            continue;
        }
        let (_, ops) = split_insn(&lines[k]).unwrap_or(("", ""));
        match classify_access(&lines[k], kinds[k]) {
            Access::Transparent => {}
            Access::Barrier => return false,
            Access::ReadOnly => {
                if mentions_reg(ops, r) {
                    return false;
                }
            }
            Access::Write { .. } => {
                let (dest, srcs) = first_and_rest(ops);
                if mentions_reg(srcs, r) {
                    return false;
                }
                if gpr_operand(dest) == Some(r) {
                    return true;
                }
            }
        }
    }
    false
}

/// After `mov xA, xB`, rewrite later reads of A to read B, until A or B is
/// written. This lets the mov itself become dead.
fn forward_copy_propagation(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    for i in 0..n {
        let LineKind::Move { dst: a, src: b, is_32bit: false } = kinds[i] else { continue };
        if a > 28 || b > 28 || a == b {
            continue;
        }
        let (a_x, b_x) = (xreg_name(a), xreg_name(b));
        let (a_w, b_w) = (wreg_name(a), wreg_name(b));
        for k in i + 1..n {
            if kinds[k] == LineKind::Nop {
                continue;
            }
            // `cbz`/`cbnz` read their register operand and end the block.
            if kinds[k] == LineKind::CmpBranch {
                if let Some((mnemonic @ ("cbz" | "cbnz"), ops)) = split_insn(&lines[k]) {
                    let (reg, target) = first_and_rest(ops);
                    let new_reg = if reg == a_x { Some(b_x) } else if reg == a_w { Some(b_w) } else { None };
                    if let Some(new_reg) = new_reg {
                        lines[k] = format!("    {} {},{}", mnemonic, new_reg, target);
                        changed = true;
                    }
                }
                break;
            }
            let access = classify_access(&lines[k], kinds[k]);
            let (prefix, ops) = match access {
                Access::Transparent => continue,
                Access::Barrier => break,
                _ => {
                    let line = lines[k].trim_start();
                    let p = line.find(char::is_whitespace).unwrap_or(line.len());
                    (line[..p].to_string(), line[p..].trim_fast().to_string())
                }
            };
            let (dest, srcs) = match access {
                Access::Write { .. } => {
                    let (d, s) = first_and_rest(&ops);
                    (Some(d.to_string()), s.to_string())
                }
                _ => (None, ops.clone()),
            };
            let new_srcs = replace_whole_word(&replace_whole_word(&srcs, a_x, b_x), a_w, b_w);
            if new_srcs != srcs {
                lines[k] = match &dest {
                    Some(d) => format!("    {} {},{}", prefix, d, new_srcs),
                    None => format!("    {} {}", prefix, new_srcs),
                };
                kinds[k] = classify_line(&lines[k]);
                changed = true;
            }
            if let Some(d) = dest {
                if matches!(gpr_operand(&d), Some(r) if r == a || r == b) {
                    break;
                }
            }
        }
    }
    changed
}

/// `op xS, ...` then `mov xR, xS` with S dead afterwards: compute into R.
/// A few lines that touch neither R nor S may come between (argument set-up:
/// `clz x0, x0; mov x2, x27; mov x1, x0`).
fn retarget_results(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    /// Most lines skipped between the op and the move.
    const MAX_BETWEEN: usize = 3;
    let mut changed = false;
    // Only removes a read of a dead register; precomputed liveness stays safe.
    let live = live_out_all(lines, kinds, n);
    for i in 0..n {
        if kinds[i] == LineKind::Nop || !matches!(classify_access(&lines[i], kinds[i]), Access::Write { .. }) {
            continue;
        }
        let Some((mnemonic, ops)) = split_insn(&lines[i]) else { continue };
        let (dest, srcs) = first_and_rest(ops);
        let Some(s) = gpr_operand(dest) else { continue };
        // The first line after the op that reads or writes S.
        let mut j = i + 1;
        let mut between: Vec<usize> = Vec::new();
        while j < n && between.len() <= MAX_BETWEEN {
            if kinds[j] != LineKind::Nop {
                if classify_access(&lines[j], kinds[j]) == Access::Barrier || mentions_reg(&lines[j], s) {
                    break;
                }
                between.push(j);
            }
            j += 1;
        }
        if j >= n {
            continue;
        }
        // (A w write is zero-extended, so a w or x move of it copies the same
        // value; a w move of an x write truncates.)
        let LineKind::Move { dst: r, src, is_32bit } = kinds[j] else { continue };
        if is_32bit && !dest.starts_with('w') {
            continue;
        }
        if src != s || r > 28 || r == s || (live[j] & (1 << s) != 0 && !reg_dead_after(lines, kinds, j + 1, n, s)) {
            continue;
        }
        // R now changes earlier: nothing in between may read or write it.
        if between.iter().any(|&k| mentions_reg(&lines[k], r)) {
            continue;
        }
        let new_dest = if dest.starts_with('w') { wreg_name(r) } else { xreg_name(r) };
        lines[i] = format!("    {} {},{}", mnemonic, new_dest, srcs);
        kinds[i] = classify_line(&lines[i]);
        kinds[j] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// An FP/SIMD register name (`vN`, `qN`, `dN`, `sN`, `hN`, `bN`): its
/// number.
fn fp_operand(tok: &str) -> Option<u8> {
    let (first, rest) = tok.split_at_checked(1)?;
    if !matches!(first, "v" | "q" | "d" | "s" | "h" | "b") || rest.is_empty() || !rest.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    rest.parse().ok().filter(|&r| r < 32)
}

/// The register-name tokens of a line: runs of letters, digits and `_`
/// (so `_d2`, a symbol, is not `d2`). With their byte ranges.
fn fp_tokens(text: &str) -> impl Iterator<Item = (usize, usize, Option<u8>)> + '_ {
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let bytes = text.as_bytes();
    let mut i = 0;
    std::iter::from_fn(move || {
        while i < bytes.len() && !word(bytes[i]) {
            i += 1;
        }
        if i == bytes.len() {
            return None;
        }
        let start = i;
        while i < bytes.len() && word(bytes[i]) {
            i += 1;
        }
        Some((start, i, fp_operand(&text[start..i])))
    })
}

fn mentions_fp(text: &str, r: u8) -> bool {
    fp_tokens(text).any(|t| t.2 == Some(r))
}

/// `text` with every name of FP register `from` naming `to` instead, at
/// the same width.
fn rename_fp(text: &str, from: u8, to: u8) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for (start, end, r) in fp_tokens(text) {
        if r == Some(from) {
            out.push_str(&text[last..start + 1]);
            out.push_str(&to.to_string());
            last = end;
        }
    }
    out.push_str(&text[last..]);
    out
}

// ── Vector arguments built in place ──────────────────────────────────────────
//
// A vector argument held in v16-v31 is copied into its argument register
// right before the call: `orr v1.16b, v22.16b, v22.16b; ...; bl f`. The
// call clobbers v22, so nothing reads it after the call before writing it:
// the instructions since the last whole write of v22 (one that does not
// read it) can write v1 instead, and the copy goes. Within straight-line
// code, when nothing in that range uses v1 or refers to a symbol (which
// might be named like a register), and nothing between the copy and the
// call uses v22.

fn build_vec_args_in_place(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    /// Most lines searched back from the copy, and on to the call.
    const MAX_BACK: usize = 16;
    const MAX_AHEAD: usize = 8;
    /// Instructions that write their whole first operand without reading it.
    const WHOLE_WRITES: [&str; 22] = [
        "dup", "movi", "mvni", "ldr", "ldur", "fmov", "orr", "and", "eor", "bic", "add", "sub",
        "mul", "neg", "mvn", "not", "shl", "ushr", "sshr", "fadd", "fsub", "fmul",
    ];
    let straight = |k: LineKind| !matches!(k, LineKind::Label | LineKind::Branch | LineKind::CondBranch
        | LineKind::CmpBranch | LineKind::Ret | LineKind::Call);
    let symbolic = |line: &str| line.contains(':') || line.contains('@') || line.trim_start().starts_with("adr");
    let mut changed = false;
    for o in 0..n {
        if kinds[o] == LineKind::Nop {
            continue;
        }
        let Some(("orr", ops)) = split_insn(&lines[o]) else { continue };
        let ops: Vec<&str> = ops.split(',').map(str::trim).collect();
        let [dst, a, b] = ops[..] else { continue };
        if !dst.ends_with(".16b") || a != b || !a.ends_with(".16b") {
            continue;
        }
        let (Some(arg), Some(x)) = (fp_operand(&dst[..dst.len() - 4]), fp_operand(&a[..a.len() - 4])) else { continue };
        if arg > 7 || x < 16 {
            continue;
        }
        // On to the call: X unused.
        let mut j = o + 1;
        let mut seen = 0;
        while j < n && seen < MAX_AHEAD && (kinds[j] == LineKind::Nop || straight(kinds[j]) && !mentions_fp(&lines[j], x)) {
            seen += (kinds[j] != LineKind::Nop) as usize;
            j += 1;
        }
        if j >= n || kinds[j] != LineKind::Call {
            continue;
        }
        // Back to the whole write of X: no use of ARG, no symbols.
        let mut s = o;
        let mut seen = 0;
        let start = loop {
            if s == 0 || seen == MAX_BACK {
                break None;
            }
            s -= 1;
            if kinds[s] == LineKind::Nop {
                continue;
            }
            seen += 1;
            if !straight(kinds[s]) || mentions_fp(&lines[s], arg) || symbolic(&lines[s]) {
                break None;
            }
            let Some((m, ops)) = split_insn(&lines[s]) else { continue };
            let (dest, srcs) = first_and_rest(ops);
            // (Not a lane: `fmov v22.d[1], x0`.)
            let whole = !dest.contains('[') && fp_operand(dest.split('.').next().unwrap_or("")) == Some(x);
            if whole && WHOLE_WRITES.contains(&m) && !mentions_fp(srcs, x) {
                break Some(s);
            }
        };
        let Some(s) = start else { continue };
        for k in s..o {
            if kinds[k] != LineKind::Nop && mentions_fp(&lines[k], x) {
                lines[k] = rename_fp(&lines[k], x, arg);
                kinds[k] = classify_line(&lines[k]);
            }
        }
        kinds[o] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// Whether the flags may be read starting at line `k` (following labels and
/// straight-line code) before anything sets them again.
fn flags_read_from(lines: &[String], kinds: &[LineKind], mut k: usize, n: usize) -> bool {
    let mut seen = 0;
    while k < n && seen < 8 {
        if matches!(kinds[k], LineKind::Nop | LineKind::Label) || lines[k].trim_start().starts_with('.') {
            k += 1;
            continue;
        }
        let Some((m, _)) = split_insn(&lines[k]) else { return true };
        if m.starts_with("b.") || reads_flags(m) {
            return true;
        }
        if sets_flags(m) || matches!(m, "b" | "ret" | "bl" | "blr" | "br") {
            return false;
        }
        seen += 1;
        k += 1;
    }
    true
}

/// Bytes a `tbz`/`tbnz` may reach, a little inside its +/-32KB.
const TBZ_SAFE_BYTES: usize = 32000;

/// `and D, A, #2^b` then `cbz`/`cbnz D` (D dead afterwards): `tbz`/`tbnz A,
/// #b` (`and x0, x0, #1; cbz x0, L` in sqlite3PcacheRelease). Runs after
/// everything that copies code, with the target within reach by an upper
/// bound on the bytes between: 16 for a `mov` of an immediate (the
/// assembler's movz/movk expansion), 4 for any other instruction, the
/// data directives' sizes, an alignment's whole span, and 64 at each label
/// a later branch jumps back to, for the loop alignment emitted after this.
/// The built-in assembler does not check the range of a resolved `tbz`, so
/// any other directive in between rules the fold out.
fn fuse_bit_test_into_tbz(lines: &mut [String], kinds: &mut [LineKind], n: usize) {
    // A macro (from inline asm) makes one line any number of instructions.
    if lines.iter().any(|l| l.trim_start().starts_with(".macro")) {
        return;
    }
    let live = live_out_all(lines, kinds, n);
    let mut labels: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for k in 0..n {
        if kinds[k] == LineKind::Label {
            if let Some(name) = label_name(&lines[k]) {
                labels.insert(name.to_string(), k);
            }
        }
    }
    let mut loop_heads = std::collections::HashSet::new();
    for j in 0..n {
        if matches!(kinds[j], LineKind::Branch | LineKind::CondBranch | LineKind::CmpBranch) {
            if let Some(&i) = split_insn(&lines[j]).and_then(|(_, ops)| labels.get(last_operand(ops))) {
                if i < j {
                    loop_heads.insert(i);
                }
            }
        }
    }
    // Upper bound on the bytes before each line.
    const UNKNOWN: usize = 1 << 30;
    let mut at = vec![0usize; n + 1];
    for k in 0..n {
        let t = lines[k].trim_start();
        let directive = t.split_whitespace().next().unwrap_or("");
        let arg = || t[directive.len()..].split(',').next().unwrap_or("").trim_fast().parse::<u32>().ok();
        let size = match kinds[k] {
            LineKind::Nop => 0,
            LineKind::Label => if loop_heads.contains(&k) { 64 } else { 0 },
            // Several statements on one line (inline asm).
            _ if t.contains(';') => UNKNOWN,
            _ if directive.starts_with(".cfi") => 0,
            _ if matches!(directive, ".loc" | ".file" | ".size" | ".type" | ".globl" | ".global" | ".hidden" | ".private_extern") => 0,
            _ if matches!(directive, ".word" | ".long" | ".4byte") => 4,
            _ if matches!(directive, ".quad" | ".xword" | ".8byte") => 8,
            _ if matches!(directive, ".p2align" | ".align") => arg().filter(|&p| p < 16).map_or(UNKNOWN, |p| 1 << p),
            _ if directive == ".balign" => arg().map_or(UNKNOWN, |b| b as usize),
            _ if directive.starts_with('.') => UNKNOWN,
            _ if directive == "mov" && t.contains('#') => 16,
            _ => 4,
        };
        at[k + 1] = at[k] + size;
    }
    for i in 0..n {
        let Some(("and", ops)) = split_insn(&lines[i]) else { continue };
        let p: Vec<&str> = ops.split(',').map(str::trim).collect();
        let [d, a, imm] = p[..] else { continue };
        let (Some(dr), Some(ar), Some(v)) = (gpr_operand(d), gpr_operand(a), parse_imm(imm)) else { continue };
        if !v.is_power_of_two() || d.as_bytes()[0] != a.as_bytes()[0] {
            continue;
        }
        let bit = v.trailing_zeros();
        let mut j = i + 1;
        while j < n && kinds[j] == LineKind::Nop {
            j += 1;
        }
        if j >= n {
            continue;
        }
        let Some((m @ ("cbz" | "cbnz"), bops)) = split_insn(&lines[j]) else { continue };
        let (reg, target) = first_and_rest(bops);
        let target = target.trim_fast();
        // A 32-bit test of a bit in the upper half sees zero: left alone.
        if gpr_operand(reg) != Some(dr) || (reg.starts_with('w') && bit >= 32) || live[j] & (1 << dr) != 0 {
            continue;
        }
        let Some(&t) = labels.get(target) else { continue };
        if at[t.max(j)] - at[t.min(j)] > TBZ_SAFE_BYTES {
            continue;
        }
        let src = if bit < 32 { wreg_name(ar).to_string() } else { a.to_string() };
        let op = if m == "cbz" { "tbz" } else { "tbnz" };
        lines[j] = format!("    {} {}, #{}, {}", op, src, bit, target);
        kinds[j] = classify_line(&lines[j]);
        kinds[i] = LineKind::Nop;
    }
    // `cmp R, #0` then `b.lt`/`b.ge` (`b.mi`/`b.pl`), the flags read on
    // neither path: a test of R's sign bit (`if (rc < 0)`).
    for i in 0..n {
        let Some(("cmp", ops)) = split_insn(&lines[i]) else { continue };
        let (r, imm) = first_and_rest(ops);
        if gpr_operand(r).is_none_or(|x| x > 30) || imm.trim_fast() != "#0" {
            continue;
        }
        let mut j = i + 1;
        while j < n && kinds[j] == LineKind::Nop {
            j += 1;
        }
        if j >= n {
            continue;
        }
        let Some((m, target)) = split_insn(&lines[j]) else { continue };
        let op = match m {
            "b.lt" | "b.mi" => "tbnz",
            "b.ge" | "b.pl" => "tbz",
            _ => continue,
        };
        let target = target.trim_fast();
        let Some(&t) = labels.get(target) else { continue };
        if flags_read_from(lines, kinds, j + 1, n) || flags_read_from(lines, kinds, t, n)
            || at[t.max(j)] - at[t.min(j)] > TBZ_SAFE_BYTES
        {
            continue;
        }
        let bit = if r.starts_with('w') { 31 } else { 63 };
        lines[j] = format!("    {} {}, #{}, {}", op, r, bit, target);
        kinds[j] = classify_line(&lines[j]);
        kinds[i] = LineKind::Nop;
    }
    // `cmp R, #128` then `b.lo`/`b.lt` (`b.hs`/`b.ge`), R a byte loaded
    // (or masked) earlier in the block, the flags read on neither path: a
    // test of its top bit, `tbz R, #7` (`tbnz`). A varint's continuation
    // bit in btreeParseCellPtr (`if( *pIter>=0x80 )`). The same for #32768
    // and a halfword, bit 15.
    for i in 0..n {
        let Some(("cmp", ops)) = split_insn(&lines[i]) else { continue };
        let (r, imm) = first_and_rest(ops);
        let Some(rn) = gpr_operand(r) else { continue };
        let bit = match imm.trim_fast() {
            "#128" => 7,
            "#32768" => 15,
            _ => continue,
        };
        let mut j = i + 1;
        while j < n && kinds[j] == LineKind::Nop {
            j += 1;
        }
        if j >= n {
            continue;
        }
        let Some((m, target)) = split_insn(&lines[j]) else { continue };
        let op = match m {
            "b.lo" | "b.lt" => "tbz",
            "b.hs" | "b.ge" => "tbnz",
            _ => continue,
        };
        // R's definition, earlier in this block, keeps only the low bits.
        let mut narrow = false;
        for k in (0..i).rev() {
            match kinds[k] {
                LineKind::Nop => continue,
                LineKind::Label | LineKind::Branch | LineKind::CondBranch | LineKind::CmpBranch
                | LineKind::Call | LineKind::Ret => break,
                _ => {}
            }
            if line_info(&lines[k], kinds[k], &|_| None).defs & (1 << rn) == 0 {
                continue;
            }
            narrow = match split_insn(&lines[k]) {
                Some((lm @ ("ldrb" | "ldrh"), lops)) => {
                    let d = first_and_rest(lops).0;
                    d.starts_with('w') && gpr_operand(d) == Some(rn) && (lm == "ldrb") == (bit == 7)
                }
                Some(("and", aops)) => {
                    let p: Vec<&str> = aops.split(',').map(str::trim).collect();
                    let mask = if bit == 7 { 0xff } else { 0xffff };
                    p.len() == 3 && gpr_operand(p[0]) == Some(rn) && parse_imm(p[2]) == Some(mask)
                }
                _ => false,
            };
            break;
        }
        if !narrow {
            continue;
        }
        let target = target.trim_fast();
        let Some(&t) = labels.get(target) else { continue };
        if flags_read_from(lines, kinds, j + 1, n) || flags_read_from(lines, kinds, t, n)
            || at[t.max(j)] - at[t.min(j)] > TBZ_SAFE_BYTES
        {
            continue;
        }
        lines[j] = format!("    {} {}, #{}, {}", op, wreg_name(rn), bit, target);
        kinds[j] = classify_line(&lines[j]);
        kinds[i] = LineKind::Nop;
    }
    // `mov T, #k; and D, A, T; cbz|cbnz D, L`, k two bits of the low half
    // that no logical immediate encodes, D and T dead afterwards: a test of
    // each bit, one instruction fewer. `pMem->flags & (MEM_Agg|MEM_Dyn)` in
    // sqlite3VdbeExec. cbnz is two tbnz to L. cbz jumps over the second test
    // when the first bit is set, the third line becoming that label.
    let live = live_out_all(lines, kinds, n);
    let next = |kinds: &[LineKind], mut k: usize| {
        k += 1;
        while k < n && kinds[k] == LineKind::Nop {
            k += 1;
        }
        k
    };
    let mut fresh = 0usize;
    for i in 0..n {
        let Some(("mov", ops)) = split_insn(&lines[i]) else { continue };
        let (t, imm) = first_and_rest(ops);
        let (Some(tr), Some(v)) = (gpr_operand(t), parse_imm(imm.trim_fast())) else { continue };
        if v.count_ones() != 2 || v >> 32 != 0 {
            continue;
        }
        let j = next(kinds, i);
        if j >= n {
            continue;
        }
        let Some(("and", aops)) = split_insn(&lines[j]) else { continue };
        let p: Vec<&str> = aops.split(',').map(str::trim).collect();
        let [d, x, y] = p[..] else { continue };
        let (Some(dr), Some(xr), Some(yr)) = (gpr_operand(d), gpr_operand(x), gpr_operand(y)) else { continue };
        let ar = match (xr == tr, yr == tr) {
            (true, false) => yr,
            (false, true) => xr,
            _ => continue,
        };
        let k = next(kinds, j);
        if k >= n || ar > 28 {
            continue;
        }
        let Some((m @ ("cbz" | "cbnz"), bops)) = split_insn(&lines[k]) else { continue };
        let (reg, target) = first_and_rest(bops);
        let target = target.trim_fast().to_string();
        if gpr_operand(reg) != Some(dr) || live[k] & (1 << dr | 1 << tr) != 0 {
            continue;
        }
        let Some(&l) = labels.get(&target) else { continue };
        if at[l.max(k)] - at[l.min(k)] > TBZ_SAFE_BYTES {
            continue;
        }
        let (low, high) = (v.trailing_zeros(), 63 - v.leading_zeros());
        let a = wreg_name(ar);
        if m == "cbnz" {
            lines[i] = format!("    tbnz {}, #{}, {}", a, low, target);
            lines[j] = format!("    tbnz {}, #{}, {}", a, high, target);
            kinds[k] = LineKind::Nop;
        } else {
            let over = format!(".Lbit_{fresh}");
            fresh += 1;
            lines[i] = format!("    tbnz {}, #{}, {}", a, low, over);
            lines[j] = format!("    tbz {}, #{}, {}", a, high, target);
            lines[k] = format!("{over}:");
            kinds[k] = classify_line(&lines[k]);
        }
        kinds[i] = classify_line(&lines[i]);
        kinds[j] = classify_line(&lines[j]);
    }
}

/// `and D, A, B` then `cmp D, #0` (D dead afterwards): `tst A, B`. cmp #0
/// sets C and tst clears it, so every read of these flags (selects in the
/// same block, or a final `b.cc` whose paths read them no further) must
/// test only N, Z or V: `and x13, x13, #128; cmp w13, #0; cset x10, ne`.
/// A 32-bit compare of a 64-bit `and` tests the low halves.
fn fuse_and_into_tst(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let live = live_out_all(lines, kinds, n);
    let mut labels: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for k in 0..n {
        if kinds[k] == LineKind::Label {
            if let Some(name) = label_name(&lines[k]) {
                labels.insert(name.to_string(), k);
            }
        }
    }
    let next = |kinds: &[LineKind], mut k: usize| {
        while k < n && kinds[k] == LineKind::Nop {
            k += 1;
        }
        k
    };
    let carry_free = |cc: &str| matches!(cc, "eq" | "ne" | "mi" | "pl" | "vs" | "vc" | "ge" | "lt" | "gt" | "le");
    for i in 0..n {
        let Some(("and", ops)) = split_insn(&lines[i]) else { continue };
        let (dest, srcs) = first_and_rest(ops);
        let Some(d) = gpr_operand(dest) else { continue };
        // The compare may follow a few lines that leave D be (`and x14, x14,
        // #128; mov x9, #1; cmp x14, #0`). The test then takes the `and`'s
        // place, or, when those lines use the flags themselves, the compare's,
        // which needs the `and`'s sources unchanged until there
        // (vdbeSorterCompareInt's `and x13, x13, #128; tst x14, #128; mov x9,
        // #1; csinv x14, x9, xzr, eq; cmp w13, #0`).
        let src_regs = regs_in(srcs);
        let (mut flags_used, mut srcs_written) = (false, false);
        let mut j = next(kinds, i + 1);
        for _ in 0..4 {
            if j >= n || lines[j].trim_start().starts_with("cmp ") {
                break;
            }
            let info = line_info(&lines[j], kinds[j], &|_| None);
            let m = split_insn(&lines[j]).map_or("", |(m, _)| m);
            if (info.uses | info.defs) & (1 << d) != 0 || !matches!(info.flow, Flow::Next) || info.uses == ALL_REGS
                || matches!(kinds[j], LineKind::Label | LineKind::Call) {
                break;
            }
            flags_used |= sets_flags(m) || reads_flags(m);
            srcs_written |= info.defs & src_regs != 0;
            j = next(kinds, j + 1);
        }
        if j >= n || live[j] & (1 << d) != 0 || (flags_used && srcs_written) {
            continue;
        }
        // A 64-bit compare of a 32-bit `and` has N clear where the 32-bit
        // test copies bit 31: then only Z may be read.
        let z_only = dest.starts_with('w') && lines[j].trim_fast() == format!("cmp x{}, #0", d);
        let tst = if z_only || lines[j].trim_fast() == format!("cmp {}, #0", dest) {
            srcs.trim_fast().to_string()
        } else if dest.starts_with('x') && lines[j].trim_fast() == format!("cmp {}, #0", wreg_name(d)) {
            // The low halves: x registers, or a 64-bit mask within the low
            // 32 bits (one run of ones, so also a 32-bit one unless all ones).
            let p: Vec<&str> = srcs.split(',').map(str::trim).collect();
            let [a, b] = p[..] else { continue };
            let narrow = |x: &str| match gpr_operand(x) {
                Some(r) if x.starts_with('x') => Some(wreg_name(r).to_string()),
                _ => parse_imm(x).filter(|&v| v < 0xffff_ffff).map(|_| x.to_string()),
            };
            let (Some(a), Some(b)) = (narrow(a), narrow(b)) else { continue };
            format!("{}, {}", a, b)
        } else {
            continue;
        };
        // Every read of the flags up to the next write must ignore C.
        let carry_free = |cc: &str| if z_only { matches!(cc, "eq" | "ne") } else { carry_free(cc) };
        let mut k = j + 1;
        let ok = loop {
            if k >= n {
                break false;
            }
            if kinds[k] == LineKind::Nop {
                k += 1;
                continue;
            }
            if matches!(kinds[k], LineKind::Call | LineKind::Ret) {
                break true;
            }
            if kinds[k] == LineKind::Label {
                break false;
            }
            let Some((m, o)) = split_insn(&lines[k]) else { break false };
            let target_line = labels.get(o.trim_fast()).copied();
            let target_quiet = target_line.is_some_and(|t| !flags_read_from(lines, kinds, t + 1, n));
            if let Some(cc) = m.strip_prefix("b.") {
                break carry_free(cc) && !flags_read_from(lines, kinds, k + 1, n) && target_quiet;
            }
            if m == "b" {
                break target_quiet;
            }
            // A register test branches without the flags: on along the
            // fallthrough, if its target leaves them unread too.
            if kinds[k] == LineKind::CmpBranch {
                if labels.get(last_operand(o)).is_none_or(|&t| flags_read_from(lines, kinds, t + 1, n)) {
                    break false;
                }
                k += 1;
                continue;
            }
            if reads_flags(m) {
                let cc = o.rsplit(',').next().unwrap_or("").trim_fast();
                if !carry_free(cc) || matches!(m, "adc" | "adcs" | "sbc" | "sbcs" | "ngc" | "ngcs") {
                    break false;
                }
            }
            if sets_flags(m) {
                break true;
            }
            if !matches!(line_info(&lines[k], kinds[k], &|_| None).flow, Flow::Next) {
                break false;
            }
            k += 1;
        };
        if !ok {
            continue;
        }
        let (at, gone) = if flags_used { (j, i) } else { (i, j) };
        lines[at] = format!("    tst {}", tst);
        kinds[at] = classify_line(&lines[at]);
        kinds[gone] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// `and`/`add`/`sub D, A, B` followed within 4 straight-line instructions (no
/// flag reads/writes, D unmodified) by `cmp D, #0` becomes `ands`/`adds`/`subs
/// D, A, B`, dropping the redundant `cmp`.
///
/// Flag soundness:
/// - `ands` sets N, Z identically to `cmp D, #0` and clears V=0, C=0 (whereas
///   `cmp #0` sets C=1), so every flag reader up to the next flag write must
///   ignore C (`eq`/`ne`/`mi`/`pl`/`vs`/`vc`/`ge`/`lt`/`gt`/`le`).
/// - `adds`/`subs` set N, Z identically to `cmp D, #0` but set C and V from the
///   arithmetic, so every flag reader must depend only on N and Z: `eq`/`ne`/
///   `mi`/`pl` stay as-is, and `lt`/`ge` (which tested `N!=0`/`N==0` when V=0)
///   are rewritten to `mi`/`pl`. `gt`/`le` and unsigned conditions are rejected.
fn fuse_arith_cmp_zero(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let mut labels: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for k in 0..n {
        if kinds[k] == LineKind::Label {
            if let Some(name) = label_name(&lines[k]) {
                labels.insert(name.to_string(), k);
            }
        }
    }
    let next = |kinds: &[LineKind], mut k: usize| {
        while k < n && kinds[k] == LineKind::Nop {
            k += 1;
        }
        k
    };
    let is_cc_insn = |m: &str| {
        matches!(
            m,
            "csel" | "csinc" | "csinv" | "csneg" | "cset" | "csetm" | "cinc" | "cinv" | "cneg"
        )
    };
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        let Some((mnem @ ("and" | "add" | "sub"), ops)) = split_insn(&lines[i]) else { continue };
        let (dest, srcs) = first_and_rest(ops);
        let Some(d) = gpr_operand(dest) else { continue };
        if srcs.contains('@')
            || srcs.contains(':')
            || srcs.split(|c: char| !c.is_ascii_alphanumeric()).any(|tok| tok == "sp")
        {
            continue;
        }
        let target_cmp = format!("cmp {}, #0", dest);
        let mut j = next(kinds, i + 1);
        let mut found = None;
        for _ in 0..5 {
            if j >= n {
                break;
            }
            if lines[j].trim_fast() == target_cmp {
                found = Some(j);
                break;
            }
            let info = line_info(&lines[j], kinds[j], &|_| None);
            let m = split_insn(&lines[j]).map_or("", |(m, _)| m);
            if (info.defs & (1 << d)) != 0
                || !matches!(info.flow, Flow::Next)
                || info.uses == ALL_REGS
                || matches!(kinds[j], LineKind::Label | LineKind::Call)
                || sets_flags(m)
                || reads_flags(m)
            {
                break;
            }
            j = next(kinds, j + 1);
        }
        let Some(cmp_idx) = found else { continue };
        let is_and = mnem == "and";
        let map_cc = |cc: &str| -> Option<&'static str> {
            if is_and {
                match cc {
                    "eq" => Some("eq"),
                    "ne" => Some("ne"),
                    "mi" => Some("mi"),
                    "pl" => Some("pl"),
                    "vs" => Some("vs"),
                    "vc" => Some("vc"),
                    "ge" => Some("ge"),
                    "lt" => Some("lt"),
                    "gt" => Some("gt"),
                    "le" => Some("le"),
                    _ => None,
                }
            } else {
                match cc {
                    "eq" => Some("eq"),
                    "ne" => Some("ne"),
                    "mi" | "lt" => Some("mi"),
                    "pl" | "ge" => Some("pl"),
                    _ => None,
                }
            }
        };
        let mut rewrites: Vec<(usize, &'static str, bool)> = Vec::new();
        let mut k = cmp_idx + 1;
        let ok = loop {
            if k >= n {
                break false;
            }
            if kinds[k] == LineKind::Nop {
                k += 1;
                continue;
            }
            if matches!(kinds[k], LineKind::Call | LineKind::Ret) {
                break true;
            }
            if kinds[k] == LineKind::Label {
                break false;
            }
            let Some((m, o)) = split_insn(&lines[k]) else { break false };
            let target_line = labels.get(o.trim_fast()).copied();
            let target_quiet = target_line.is_some_and(|t| !flags_read_from(lines, kinds, t + 1, n));
            if let Some(cc) = m.strip_prefix("b.") {
                let Some(new_cc) = map_cc(cc) else { break false };
                if new_cc != cc {
                    rewrites.push((k, new_cc, true));
                }
                break !flags_read_from(lines, kinds, k + 1, n) && target_quiet;
            }
            if m == "b" {
                break target_quiet;
            }
            if kinds[k] == LineKind::CmpBranch {
                if labels.get(last_operand(o)).is_none_or(|&t| flags_read_from(lines, kinds, t + 1, n)) {
                    break false;
                }
                k += 1;
                continue;
            }
            if reads_flags(m) {
                if !is_cc_insn(m) {
                    break false;
                }
                let cc = o.rsplit(',').next().unwrap_or("").trim_fast();
                let Some(new_cc) = map_cc(cc) else { break false };
                if new_cc != cc {
                    rewrites.push((k, new_cc, false));
                }
            }
            if sets_flags(m) {
                break true;
            }
            if !matches!(line_info(&lines[k], kinds[k], &|_| None).flow, Flow::Next) {
                break false;
            }
            k += 1;
        };
        if !ok {
            continue;
        }
        lines[i] = format!("    {}s {}", mnem, ops.trim_fast());
        kinds[i] = classify_line(&lines[i]);
        kinds[cmp_idx] = LineKind::Nop;
        for (idx, new_cc, is_branch) in rewrites {
            if is_branch {
                let Some((_, target)) = split_insn(&lines[idx]) else { continue };
                lines[idx] = format!("    b.{} {}", new_cc, target.trim_fast());
            } else if let Some((prefix, _)) = lines[idx].rsplit_once(',') {
                lines[idx] = format!("{}, {}", prefix, new_cc);
            }
            kinds[idx] = classify_line(&lines[idx]);
        }
        changed = true;
    }
    changed
}

/// `ldr|ldrsw xA, [m]` then `mov wB, wA`, A dead after it or B itself: the
/// copy keeps the low 32 bits, which a 32-bit load of the same address
/// gives (little-endian) with the upper half cleared, as `mov wB` leaves
/// it: `ldr wB, [m]`. (`ldrsw x11, [x26, #8]; mov w11, w11` and a spilled
/// `int` reloaded through x0 in sqlite3VdbeExec.)
fn narrow_load_for_copy(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let live = live_out_all(lines, kinds, n);
    for i in 0..n {
        // A deleted line keeps its text: a load forwarded away by
        // forward_held_slots must not come back as `ldr wB` of a slot whose
        // store went too.
        if kinds[i] == LineKind::Nop {
            continue;
        }
        let load = lines[i].clone();
        let Some(("ldr" | "ldrsw", ops)) = split_insn(&load) else { continue };
        let (dst, mem) = first_and_rest(ops);
        let mem = mem.trim_fast();
        // One plain address: no writeback, no pair.
        if !dst.starts_with('x') || !mem.starts_with('[') || !mem.ends_with(']') || mem.contains('!') {
            continue;
        }
        // A 32-bit load scales a register index by 4 at most and reaches
        // 16380 (or -256 unscaled) with an immediate.
        let parts: Vec<&str> = mem[1..mem.len() - 1].split(',').map(str::trim).collect();
        let fits = match parts[..] {
            [_] => true,
            [_, off] if off.starts_with('#') => {
                off[1..].parse::<i64>().is_ok_and(|k| (-256..=255).contains(&k) || (0..=16380).contains(&k) && k % 4 == 0)
            }
            [_, idx] => gpr_operand(idx).is_some(),
            [_, _, ext] => ext.ends_with("#2") || matches!(ext, "sxtw" | "uxtw"),
            _ => false,
        };
        if !fits {
            continue;
        }
        let Some(a) = gpr_operand(dst) else { continue };
        let mut j = i + 1;
        while j < n && kinds[j] == LineKind::Nop {
            j += 1;
        }
        if j >= n {
            continue;
        }
        let Some(("mov", mops)) = split_insn(&lines[j]) else { continue };
        let (d, s) = first_and_rest(mops);
        let (Some(b), Some(sr)) = (gpr_operand(d), gpr_operand(s.trim_fast())) else { continue };
        if !d.starts_with('w') || !s.trim_fast().starts_with('w') || sr != a {
            continue;
        }
        // A still read after the copy: those reads take wB instead when
        // each reads only wA, before A dies or is written, with B unchanged.
        // A reload of the same address into A on the way is dropped.
        let mut renames = Vec::new();
        let mut drops = Vec::new();
        // A last read that also rewrites wA (`add w0, w0, #1`): its sources
        // take wB, its destination stays.
        let mut last_update = None;
        if b != a {
            let x_mention = |text: &str| text.split([',', ' ', '\t', '[', ']', '!', '{', '}'])
                .any(|t| t.starts_with('x') && gpr_operand(t) == Some(a));
            let addr = regs_in(mem);
            // The copy writes B, and the load A: either in the address
            // makes a reload read elsewhere.
            let mut same = addr & ((1 << a) | (1 << b)) == 0;
            let mut k = j + 1;
            let ok = loop {
                // Nothing reads A after the copy (`mov w11, w10; b L`, the
                // walk stopping at the branch otherwise).
                if k == j + 1 && live[j] & (1 << a) == 0 {
                    break true;
                }
                if k >= n {
                    break false;
                }
                if kinds[k] == LineKind::Nop {
                    k += 1;
                    continue;
                }
                if same && lines[k] == lines[i] {
                    drops.push(k);
                    if live[k] & (1 << a) == 0 {
                        break true;
                    }
                    k += 1;
                    continue;
                }
                if matches!(kinds[k], LineKind::Label | LineKind::Call | LineKind::Ret | LineKind::Branch
                    | LineKind::CondBranch | LineKind::CmpBranch) {
                    break false;
                }
                let info = line_info(&lines[k], kinds[k], &|_| None);
                if info.uses == ALL_REGS || !matches!(info.flow, Flow::Next) || info.defs & (1 << b) != 0 {
                    break false;
                }
                let reads = info.uses & (1 << a) != 0;
                if reads && !x_mention(&lines[k]) && info.defs & (1 << a) != 0 {
                    let updates = matches!(classify_access(&lines[k], kinds[k]), Access::Write { .. })
                        && split_insn(&lines[k]).is_some_and(|(m, o)| {
                            !m.starts_with("st") && !o.contains('[') && gpr_operand(first_and_rest(o).0) == Some(a)
                        });
                    if updates {
                        last_update = Some(k);
                        break true;
                    }
                }
                if reads && (x_mention(&lines[k]) || info.defs & (1 << a) != 0) {
                    break false;
                }
                if reads {
                    renames.push(k);
                } else if info.defs & (1 << a) != 0 {
                    break true;
                }
                if live[k] & (1 << a) == 0 {
                    break true;
                }
                // A store, or a new address, ends the reloads that can go.
                let m = split_insn(&lines[k]).map_or("", |(m, _)| m);
                if m.starts_with("st") || info.defs & addr != 0 {
                    same = false;
                }
                k += 1;
            };
            if !ok {
                continue;
            }
        }
        for &k in &renames {
            lines[k] = rename_gpr(&lines[k], a, b);
            kinds[k] = classify_line(&lines[k]);
        }
        if let Some(k) = last_update {
            if let Some((m, o)) = split_insn(&lines[k]) {
                let (dest, srcs) = first_and_rest(o);
                lines[k] = format!("    {} {},{}", m, dest, rename_gpr(srcs, a, b));
                kinds[k] = classify_line(&lines[k]);
            }
        }
        for &k in &drops {
            kinds[k] = LineKind::Nop;
        }
        lines[i] = format!("    ldr {}, {}", wreg_name(b), mem);
        kinds[i] = classify_line(&lines[i]);
        kinds[j] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// `sxtw xA, wA` right after a write of wA that leaves bit 31 clear, so the
/// value is already its own sign extension: a byte or halfword load or
/// zero extension, a mask below 2^31, a logical right shift, or a field
/// narrower than 32 bits (`ldrh w12, [x0, #24]; sxtw x12, w12`).
fn drop_sxtw_of_nonnegative(lines: &[String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let mut prev: Option<usize> = None;
    for (i, kind) in kinds.iter_mut().enumerate().take(n) {
        if *kind == LineKind::Nop {
            continue;
        }
        if let (LineKind::Sxtw { dst, src }, Some(p)) = (*kind, prev) {
            let clear = dst == src && split_insn(&lines[p]).is_some_and(|(m, ops)| {
                let o: Vec<&str> = ops.split(',').map(str::trim).collect();
                let imm = |k: usize| o.get(k).and_then(|s| parse_imm(s));
                o.first() == Some(&wreg_name(dst)) && match m {
                    "ldrb" | "ldrh" | "uxtb" | "uxth" => true,
                    "and" => o.len() == 3 && imm(2).is_some_and(|k| k <= 0x7fff_ffff),
                    "lsr" => o.len() == 3 && imm(2).is_some_and(|k| k >= 1),
                    "ubfx" => o.len() == 4 && imm(3).is_some_and(|w| w <= 31),
                    _ => false,
                }
            });
            if clear {
                *kind = LineKind::Nop;
                changed = true;
                continue;
            }
        }
        prev = (*kind != LineKind::Label).then_some(i);
    }
    changed
}

/// A byte X (last written by `ldrb`/`uxtb` or a mask by 0xff) less k,
/// masked to a byte and compared with m before a conditional branch:
/// `sub xT, xX, #k; and xT, xT, #0xff; cmp wT, #m; b.lt L`, T dead after.
/// With k + m below 256, X - k (from -k to 255 - k) compares with m as
/// its masked value does once the comparison is unsigned (a negative X - k
/// is above m both ways), so the mask goes: lengthFunc's ASCII scan, the
/// test 1 <= c <= 127 as `(u8)(c - 1) < 127`.
fn drop_byte_mask_before_compare(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let live = live_out_all(lines, kinds, n);
    let next = |kinds: &[LineKind], mut k: usize| {
        k += 1;
        while k < n && kinds[k] == LineKind::Nop {
            k += 1;
        }
        k
    };
    for i in 0..n {
        let Some(("and", aops)) = split_insn(&lines[i]) else { continue };
        let p: Vec<&str> = aops.split(',').map(str::trim).collect();
        let [td, ts, mask] = p[..] else { continue };
        let (Some(t), Some(t2)) = (gpr_operand(td), gpr_operand(ts)) else { continue };
        if t != t2 || !td.starts_with('x') || !ts.starts_with('x') || parse_imm(mask) != Some(0xff) {
            continue;
        }
        // The subtraction right before.
        let mut s = i;
        while s > 0 && kinds[s - 1] == LineKind::Nop {
            s -= 1;
        }
        if s == 0 {
            continue;
        }
        s -= 1;
        let Some(("sub", sops)) = split_insn(&lines[s]) else { continue };
        let q: Vec<&str> = sops.split(',').map(str::trim).collect();
        let [sd, sx, kimm] = q[..] else { continue };
        let (Some(sdn), Some(x), Some(k)) = (gpr_operand(sd), gpr_operand(sx), parse_imm(kimm)) else { continue };
        if sdn != t || x == t || !sd.starts_with('x') || !(0..256).contains(&k) {
            continue;
        }
        // X's last write, a few straight-line lines back, makes it a byte.
        let mut b = s;
        let mut seen = 0;
        let byte = loop {
            if b == 0 || seen == 8 {
                break false;
            }
            b -= 1;
            if kinds[b] == LineKind::Nop {
                continue;
            }
            seen += 1;
            if !matches!(classify_access(&lines[b], kinds[b]), Access::Write { .. } | Access::ReadOnly) {
                break false;
            }
            let info = line_info(&lines[b], kinds[b], &|_| None);
            if info.defs & (1 << x) == 0 {
                continue;
            }
            let Some((m, o)) = split_insn(&lines[b]) else { break false };
            let (d, rest) = first_and_rest(o);
            break gpr_operand(d) == Some(x) && match m {
                "ldrb" => !o.contains("]!") && !o.contains("],"),
                "uxtb" => true,
                "and" => parse_imm(last_operand(rest)).is_some_and(|v| (0..=0xff).contains(&v)),
                _ => false,
            };
        };
        if !byte {
            continue;
        }
        // The compare and its branch.
        let c = next(kinds, i);
        if c >= n {
            continue;
        }
        let Some(("cmp", cops)) = split_insn(&lines[c]) else { continue };
        let (cr, cimm) = first_and_rest(cops);
        let Some(m) = parse_imm(cimm.trim_fast()) else { continue };
        if gpr_operand(cr) != Some(t) || !cr.starts_with('w') || !(0..256).contains(&m) || k + m >= 256 || live[c] & (1 << t) != 0 {
            continue;
        }
        let j = next(kinds, c);
        if j >= n {
            continue;
        }
        let branch = lines[j].clone();
        let Some((bm, target)) = split_insn(&branch) else { continue };
        let Some(cc) = bm.strip_prefix("b.") else { continue };
        let ucc = match cc {
            "lt" | "lo" => "lo",
            "ge" | "hs" => "hs",
            "le" | "ls" => "ls",
            "gt" | "hi" => "hi",
            "eq" | "ne" => cc,
            _ => continue,
        };
        let target = target.trim_fast();
        let Some(tl) = (0..n).find(|&l| kinds[l] == LineKind::Label && label_name(&lines[l]) == Some(target)) else { continue };
        if flags_read_from(lines, kinds, j + 1, n) || flags_read_from(lines, kinds, tl, n) {
            continue;
        }
        lines[c] = format!("    cmp {}, #{}", xreg_name(t), m);
        kinds[c] = classify_line(&lines[c]);
        lines[j] = format!("    b.{} {}", ucc, target);
        kinds[j] = classify_line(&lines[j]);
        kinds[i] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// `and D, S, #(2^n - 1)` compared below a power of two `2^k` (k < n), D
/// dead after, the one conditional branch reading the flags (on neither
/// path read again): D is below 2^k when its bits k..n-1 are clear, `tst S,
/// #mask` with lt/lo as eq and ge/hs as ne. btreeParseCellPtr's
/// `if( pInfo->nSize<4 )` of a u16: `and x11, x11, #0xffff; cmp w11, #4;
/// b.ge L` is `tst w11, #0xfffc; b.ne L`. A 32-bit `and` or compare tests
/// the low halves.
fn fold_low_mask_bound_into_tst(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let live = live_out_all(lines, kinds, n);
    let next = |kinds: &[LineKind], mut k: usize| {
        k += 1;
        while k < n && kinds[k] == LineKind::Nop {
            k += 1;
        }
        k
    };
    for i in 0..n {
        let and_line = lines[i].clone();
        let Some(("and", aops)) = split_insn(&and_line) else { continue };
        let p: Vec<&str> = aops.split(',').map(str::trim).collect();
        let [dd, ss, mask] = p[..] else { continue };
        let Some(m) = parse_imm(mask) else { continue };
        let (Some(d), Some(s)) = (gpr_operand(dd), gpr_operand(ss)) else { continue };
        // A low mask of n >= 2 bits, short of the sign bit of either width.
        if m < 3 || m & (m + 1) != 0 || m >= 1 << 31 || d > 28 || s > 28 || dd.starts_with('w') != ss.starts_with('w') {
            continue;
        }
        let c = next(kinds, i);
        if c >= n {
            continue;
        }
        let cmp_line = lines[c].clone();
        let Some(("cmp", cops)) = split_insn(&cmp_line) else { continue };
        let (cr, imm) = first_and_rest(cops);
        let Some(bound) = parse_imm(imm.trim_fast()) else { continue };
        if gpr_operand(cr) != Some(d) || bound < 2 || !bound.is_power_of_two() || bound > m || live[c] & (1 << d) != 0 {
            continue;
        }
        let j = next(kinds, c);
        if j >= n || kinds[j] != LineKind::CondBranch {
            continue;
        }
        let branch = lines[j].clone();
        let Some((bcc, target)) = split_insn(&branch) else { continue };
        let ucc = match bcc {
            "b.lt" | "b.lo" => "eq",
            "b.ge" | "b.hs" => "ne",
            _ => continue,
        };
        let target = target.trim_fast();
        let Some(tl) = (0..n).find(|&l| kinds[l] == LineKind::Label && label_name(&lines[l]) == Some(target)) else { continue };
        if flags_read_from(lines, kinds, j + 1, n) || flags_read_from(lines, kinds, tl, n) {
            continue;
        }
        let wide = dd.starts_with('x') && cr.starts_with('x');
        let sreg = if wide { xreg_name(s) } else { wreg_name(s) };
        lines[c] = format!("    tst {}, #{:#x}", sreg, m & !(bound - 1));
        kinds[c] = classify_line(&lines[c]);
        lines[j] = format!("    b.{} {}", ucc, target);
        kinds[j] = classify_line(&lines[j]);
        kinds[i] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// `cmp R, #0` then `csel D, xzr, xR, lt` (D = max(R, 0)), the flags read
/// no further: `bic D, R, R, asr #31` (#63 for a 64-bit R), which clears
/// R where its sign is set; a 32-bit R gives D zero-extended, the same
/// number since it is never negative. And for a 64-bit R, `csel D, xR,
/// xzr, lt` (min(R, 0)) as `and D, R, R, asr #63`. sqlite3VdbeExec's
/// `if( n<0 ) n = 0`.
fn fold_sign_clamp_into_bic(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    for i in 0..n {
        let Some(("cmp", ops)) = split_insn(&lines[i]) else { continue };
        let (rr, imm) = first_and_rest(ops);
        let Some(r) = gpr_operand(rr) else { continue };
        if imm.trim_fast() != "#0" {
            continue;
        }
        let mut j = i + 1;
        while j < n && kinds[j] == LineKind::Nop {
            j += 1;
        }
        if j >= n {
            continue;
        }
        let Some(("csel", cops)) = split_insn(&lines[j]) else { continue };
        let p: Vec<&str> = cops.split(',').map(str::trim).collect();
        let [d, a, b, "lt"] = p[..] else { continue };
        let Some(dn) = gpr_operand(d) else { continue };
        let op = match (a, b) {
            ("xzr", x) if gpr_operand(x) == Some(r) && x.starts_with('x') => "bic",
            (x, "xzr") if gpr_operand(x) == Some(r) && x.starts_with('x') => "and",
            _ => continue,
        };
        // (A 32-bit min would leave a negative D zero-extended, not the
        // sign-extended value csel copied: 64-bit only.)
        if !d.starts_with('x') || (op == "and" && rr.starts_with('w')) || flags_read_from(lines, kinds, j + 1, n) {
            continue;
        }
        let (dd, src, bit) = if rr.starts_with('w') { (wreg_name(dn), wreg_name(r), 31) } else { (xreg_name(dn), xreg_name(r), 63) };
        lines[j] = format!("    {} {}, {}, {}, asr #{}", op, dd, src, src, bit);
        kinds[j] = classify_line(&lines[j]);
        kinds[i] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// Bytes a plain `ldr`/`str` family line moves: `ldrh` 2, `ldr wN` 4,
/// `str qN` 16.
fn access_bytes(mnemonic: &str, reg: &str) -> Option<u32> {
    match mnemonic {
        "ldrb" | "strb" | "ldrsb" => Some(1),
        "ldrh" | "strh" | "ldrsh" => Some(2),
        "ldrsw" => Some(4),
        "ldr" | "str" => match reg.as_bytes().first()? {
            b'b' => Some(1),
            b'h' => Some(2),
            b'w' | b's' => Some(4),
            b'x' | b'd' => Some(8),
            b'q' => Some(16),
            _ => None,
        },
        _ => None,
    }
}

/// `lsl xA, xB, #s` whose every use, until A is dead in the same
/// straight-line code, is the index of a register-offset access of 2^s
/// bytes (`[xC, xA]`) or the second operand of an `add`: each takes xB
/// shifted itself (`[xC, xB, lsl #s]`, `add xD, xE, xB, lsl #s`), and the
/// lsl goes. sqlite3VdbeExec's OP_Column, `aOffset[i]` and `&aType[i]` from
/// one `i * 4`.
fn fold_shift_into_uses(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let mut live: Option<Vec<RegSet>> = None;
    for i in 0..n {
        let Some(("lsl", ops)) = split_insn(&lines[i]) else { continue };
        let p: Vec<&str> = ops.split(',').map(str::trim).collect();
        let [aa, bb, ss] = p[..] else { continue };
        let (Some(a), Some(b)) = (gpr_operand(aa), gpr_operand(bb)) else { continue };
        let Some(s) = ss.strip_prefix('#').and_then(|v| v.parse::<u32>().ok()) else { continue };
        if !aa.starts_with('x') || !bb.starts_with('x') || !(1..=4).contains(&s) || a == b {
            continue;
        }
        let lv = live.get_or_insert_with(|| live_out_all(lines, kinds, n));
        let mut rewrites: Vec<(usize, String)> = Vec::new();
        let mut ok = false;
        for k in i + 1..n {
            match kinds[k] {
                LineKind::Nop => continue,
                LineKind::Label | LineKind::Branch | LineKind::CondBranch | LineKind::CmpBranch
                | LineKind::Call | LineKind::Ret => break,
                _ => {}
            }
            let info = line_info(&lines[k], kinds[k], &|_| None);
            if info.uses & (1 << a) != 0 {
                let Some((m, kops)) = split_insn(&lines[k]) else { break };
                let (first, rest) = first_and_rest(kops);
                let rest = rest.trim_fast();
                let new = if let (Some(size), Some(inner)) = (access_bytes(m, first), rest.strip_prefix('[').and_then(|r| r.strip_suffix(']'))) {
                    // A register-offset access indexed by A alone.
                    let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
                    match parts[..] {
                        // (A store's data may not be A; a load's dest may.)
                        [base, idx] if gpr_operand(idx) == Some(a) && idx.starts_with('x') && gpr_operand(base) != Some(a)
                            && size == 1 << s && (m.starts_with("ld") || gpr_operand(first) != Some(a)) =>
                            format!("    {} {}, [{}, {}, lsl #{}]", m, first, base, bb, s),
                        _ => break,
                    }
                } else if m == "add" {
                    let q: Vec<&str> = kops.split(',').map(str::trim).collect();
                    match q[..] {
                        [d, e, x] if gpr_operand(x) == Some(a) && gpr_operand(e) != Some(a) && x.starts_with('x') && d.starts_with('x') && e.starts_with('x') =>
                            format!("    add {}, {}, {}, lsl #{}", d, e, bb, s),
                        [d, x, e] if gpr_operand(x) == Some(a) && gpr_operand(e) != Some(a) && x.starts_with('x') && d.starts_with('x') && e.starts_with('x') =>
                            format!("    add {}, {}, {}, lsl #{}", d, e, bb, s),
                        _ => break,
                    }
                } else {
                    break;
                };
                rewrites.push((k, new));
                // The last use: A dead after it, or written by it.
                if lv[k] & (1 << a) == 0 || info.defs & (1 << a) != 0 {
                    ok = true;
                    break;
                }
            } else if info.defs & (1 << a) != 0 {
                break;
            }
            // B must hold its value through the last use.
            if info.defs & (1 << b) != 0 {
                break;
            }
        }
        if !ok || rewrites.is_empty() {
            continue;
        }
        for (k, new) in rewrites {
            lines[k] = new;
            kinds[k] = classify_line(&lines[k]);
        }
        kinds[i] = LineKind::Nop;
        // B now lives on to the last use: liveness again for the next.
        live = None;
        changed = true;
    }
    changed
}

/// `movz T, #32768, lsl #16` (INT_MIN) compared with a 32-bit R for
/// equality, T dead after, the one conditional branch reading the flags:
/// R - 1 overflows exactly when R is INT_MIN, so `cmp R, #1` with eq as vs
/// and ne as vc. The same for `lsl #48` and a 64-bit R. sqlite3AbsInt32's
/// `if( x==(int)0x80000000 )` in allocateBtreePage's search loop.
fn fold_min_compare_into_overflow(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let mut live: Option<Vec<RegSet>> = None;
    let next = |kinds: &[LineKind], mut k: usize| {
        k += 1;
        while k < n && kinds[k] == LineKind::Nop {
            k += 1;
        }
        k
    };
    for i in 0..n {
        let Some(("movz", mops)) = split_insn(&lines[i]) else { continue };
        let p: Vec<&str> = mops.split(',').map(str::trim).collect();
        let [tt, "#32768", shift] = p[..] else { continue };
        let wide = match shift {
            "lsl #16" => false,
            "lsl #48" => true,
            _ => continue,
        };
        let Some(t) = gpr_operand(tt) else { continue };
        let c = next(kinds, i);
        if c >= n {
            continue;
        }
        let Some(("cmp", cops)) = split_insn(&lines[c]) else { continue };
        let (rr, other) = first_and_rest(cops);
        let other = other.trim_fast();
        let (Some(r), Some(o)) = (gpr_operand(rr), gpr_operand(other)) else { continue };
        if o != t || r == t || rr.starts_with('x') != wide || other.starts_with('x') != wide {
            continue;
        }
        let j = next(kinds, c);
        if j >= n || kinds[j] != LineKind::CondBranch {
            continue;
        }
        let Some((bcc, target)) = split_insn(&lines[j]) else { continue };
        let vcc = match bcc {
            "b.eq" => "vs",
            "b.ne" => "vc",
            _ => continue,
        };
        let target = target.trim_fast().to_string();
        let Some(tl) = (0..n).find(|&l| kinds[l] == LineKind::Label && label_name(&lines[l]) == Some(target.as_str())) else { continue };
        if flags_read_from(lines, kinds, j + 1, n) || flags_read_from(lines, kinds, tl, n) {
            continue;
        }
        let live = live.get_or_insert_with(|| live_out_all(lines, kinds, n));
        if live[c] & (1 << t) != 0 {
            continue;
        }
        lines[c] = format!("    cmp {}, #1", rr);
        kinds[c] = classify_line(&lines[c]);
        lines[j] = format!("    b.{} {}", vcc, target);
        kinds[j] = classify_line(&lines[j]);
        kinds[i] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// `and xD, xS, #0xffff` (or `#0xff`) read only by a register compare
/// a few lines on, D dead after it: the compare zero-extends S itself,
/// `cmp wX, wS, uxth`. sqlite3BtreeNext's `pCur->ix` bump, `add x10, x12,
/// #1; strh w10, [x20, #86]; and x10, x10, #0xffff; ldrh w13, [x11, #24];
/// cmp w10, w13; b.lt L`. The extended operand must be the second, so a
/// mask compared first swaps the operands, and the one conditional branch
/// reading the flags (on neither path read again) mirrors its condition.
fn fold_mask_into_compare(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let live = live_out_all(lines, kinds, n);
    let mut labels: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for k in 0..n {
        if kinds[k] == LineKind::Label {
            if let Some(name) = label_name(&lines[k]) {
                labels.insert(name.to_string(), k);
            }
        }
    }
    let next = |kinds: &[LineKind], mut k: usize| {
        k += 1;
        while k < n && kinds[k] == LineKind::Nop {
            k += 1;
        }
        k
    };
    for i in 0..n {
        let Some(("and", aops)) = split_insn(&lines[i]) else { continue };
        let p: Vec<&str> = aops.split(',').map(str::trim).collect();
        let [dd, ss, mask] = p[..] else { continue };
        let ext = match parse_imm(mask) {
            Some(0xff) => "uxtb",
            Some(0xffff) => "uxth",
            _ => continue,
        };
        let (Some(d), Some(sr)) = (gpr_operand(dd), gpr_operand(ss)) else { continue };
        if d > 28 || sr > 30 {
            continue;
        }
        // Up to three straight-line lines on, leaving D and S alone.
        let mut c = next(kinds, i);
        let mut seen = 0;
        while c < n && seen < 3 && !lines[c].trim_start().starts_with("cmp ") {
            let info = line_info(&lines[c], kinds[c], &|_| None);
            if (info.uses | info.defs) & (1 << d) != 0 || info.defs & (1 << sr) != 0
                || !matches!(info.flow, Flow::Next) || info.uses == ALL_REGS || matches!(kinds[c], LineKind::Label | LineKind::Call) {
                c = n;
                break;
            }
            seen += 1;
            c = next(kinds, c);
        }
        if c >= n {
            continue;
        }
        let Some(("cmp", cops)) = split_insn(&lines[c]) else { continue };
        let q: Vec<&str> = cops.split(',').map(str::trim).collect();
        let [x, y] = q[..] else { continue };
        if !x.starts_with('w') || !y.starts_with('w') || live[c] & (1 << d) != 0 {
            continue;
        }
        let (Some(xn), Some(yn)) = (gpr_operand(x), gpr_operand(y)) else { continue };
        let ws = wreg_name(sr);
        if yn == d && xn != d {
            lines[c] = format!("    cmp {}, {}, {}", x, ws, ext);
        } else if xn == d && yn != d {
            // Swapped: the branch right after mirrors its condition.
            let j = next(kinds, c);
            if j >= n {
                continue;
            }
            let branch = lines[j].clone();
            let Some((bm, target)) = split_insn(&branch) else { continue };
            let Some(cc) = bm.strip_prefix("b.") else { continue };
            let mirrored = match cc {
                "eq" | "ne" => cc,
                "lt" => "gt", "gt" => "lt", "le" => "ge", "ge" => "le",
                "lo" => "hi", "hi" => "lo", "ls" => "hs", "hs" => "ls",
                _ => continue,
            };
            let target = target.trim_fast();
            let Some(&t) = labels.get(target) else { continue };
            if flags_read_from(lines, kinds, j + 1, n) || flags_read_from(lines, kinds, t, n) {
                continue;
            }
            lines[c] = format!("    cmp {}, {}, {}", y, ws, ext);
            lines[j] = format!("    b.{} {}", mirrored, target);
            kinds[j] = classify_line(&lines[j]);
        } else {
            continue;
        }
        kinds[c] = classify_line(&lines[c]);
        kinds[i] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// `tst R, #2^k` whose one reader is the `cset D, ne` right after: D is bit
/// k of R, `ubfx wD, wR, #k, #1` (`and wD, wR, #1` for bit 0). getPageNormal's
/// `noContent = (flags & PAGER_GET_NOCONTENT)!=0`.
fn fold_bit_test_into_extract(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    for i in 0..n {
        let Some(("tst", tops)) = split_insn(&lines[i]) else { continue };
        let (r, imm) = first_and_rest(tops);
        let Some(bit) = parse_imm(imm.trim_fast()).filter(|b| b.is_power_of_two()) else { continue };
        let Some(rn) = gpr_operand(r) else { continue };
        let mut c = i + 1;
        while c < n && kinds[c] == LineKind::Nop {
            c += 1;
        }
        if c >= n {
            continue;
        }
        let Some(("cset", cops)) = split_insn(&lines[c]) else { continue };
        let (d, cc) = first_and_rest(cops);
        let Some(dn) = gpr_operand(d) else { continue };
        if cc.trim_fast() != "ne" || !flags_dead_after(lines, kinds, c + 1, n) {
            continue;
        }
        let k = bit.trailing_zeros();
        let (dd, rr) = if r.starts_with('w') { (wreg_name(dn), wreg_name(rn)) } else { (xreg_name(dn), xreg_name(rn)) };
        lines[i] = if k == 0 { format!("    and {}, {}, #1", dd, rr) } else { format!("    ubfx {}, {}, #{}, #1", dd, rr, k) };
        kinds[i] = classify_line(&lines[i]);
        kinds[c] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// Bits a line that writes R (its first operand) may leave set in R, when
/// that is narrower than the register: a byte or halfword load or
/// extension, `cset`, a mask, a bitfield extract, and any 32-bit write.
fn narrow_bits(line: &str, r: u8) -> Option<u64> {
    let (m, ops) = split_insn(line)?;
    if m.starts_with("st") {
        return None;
    }
    let p: Vec<&str> = ops.split(',').map(str::trim).collect();
    if gpr_operand(p[0]) != Some(r) {
        return None;
    }
    let word = if p[0].starts_with('w') { 0xffff_ffff } else { u64::MAX };
    let bits = match (m, &p[..]) {
        ("ldrb" | "ldurb" | "uxtb", _) => 0xff,
        ("ldrh" | "ldurh" | "uxth", _) => 0xffff,
        ("cset", _) => 1,
        ("and", [_, _, k]) => parse_imm(k).unwrap_or(u64::MAX),
        ("ubfx", [_, _, _, w]) => parse_imm(w).filter(|&w| w < 64).map_or(u64::MAX, |w| (1 << w) - 1),
        _ => u64::MAX,
    };
    Some(bits & word).filter(|&b| b != u64::MAX)
}

/// A zero-extending mask (`and D, S, #M`, `uxtb`, `uxth`, `mov wD, wS`) of
/// a value whose straight-line def leaves no bit outside M set: `and x10,
/// x10, #15; and x10, x10, #0xff`, or `cset x0, ne; and x26, x0, #0xff`.
/// The mask goes when D is S; else the def writes D instead when S dies at
/// the mask and nothing between names either; else it is a copy.
fn drop_mask_of_narrow_value(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let mut live: Option<Vec<RegSet>> = None;
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        let Some((m, ops)) = split_insn(&lines[i]) else { continue };
        let p: Vec<&str> = ops.split(',').map(str::trim).collect();
        let (dd, ss, mask) = match (m, &p[..]) {
            ("and", [d, s, k]) => match parse_imm(k) {
                Some(k) => (*d, *s, if d.starts_with('w') { k & 0xffff_ffff } else { k }),
                None => continue,
            },
            ("uxtb", [d, s]) => (*d, *s, 0xff),
            ("uxth", [d, s]) => (*d, *s, 0xffff),
            ("mov", [d, s]) if d.starts_with('w') && s.starts_with('w') => (*d, *s, 0xffff_ffff),
            _ => continue,
        };
        let (Some(d), Some(s)) = (gpr_operand(dd), gpr_operand(ss)) else { continue };
        if d > 28 || s > 28 {
            continue;
        }
        // S's def, back through straight-line code that leaves S alone.
        let mut between: RegSet = 0;
        let mut def = None;
        let mut k = i;
        let mut seen = 0;
        while k > 0 && seen < 8 {
            k -= 1;
            if kinds[k] == LineKind::Nop {
                continue;
            }
            let info = line_info(&lines[k], kinds[k], &|_| None);
            if !matches!(info.flow, Flow::Next) || info.uses == ALL_REGS || matches!(kinds[k], LineKind::Label | LineKind::Call) {
                break;
            }
            if info.defs & (1 << s) != 0 {
                def = Some(k);
                break;
            }
            between |= info.uses | info.defs;
            seen += 1;
        }
        let Some(k) = def else { continue };
        if narrow_bits(&lines[k], s).is_none_or(|b| b & !mask != 0) {
            continue;
        }
        if d == s {
            lines[i].clear();
            kinds[i] = LineKind::Nop;
            live = None;
        } else {
            let live_out = live.get_or_insert_with(|| live_out_all(lines, kinds, n));
            let (km, kops) = split_insn(&lines[k]).unwrap();
            let (kd, krest) = first_and_rest(kops);
            if live_out[i] & (1 << s) == 0 && between & ((1 << s) | (1 << d)) == 0 {
                let name = if kd.starts_with('w') { wreg_name(d) } else { xreg_name(d) };
                lines[k] = format!("    {} {},{}", km, name, krest);
                kinds[k] = classify_line(&lines[k]);
                lines[i].clear();
                kinds[i] = LineKind::Nop;
            } else {
                lines[i] = format!("    mov {}, {}", xreg_name(d), xreg_name(s));
                kinds[i] = classify_line(&lines[i]);
            }
            live = None;
        }
        changed = true;
    }
    changed
}

/// The 32-bit form of a 64-bit `line` whose result's low half depends only
/// on the low halves of its operands (add, sub, mul, madd, msub, neg, mvn,
/// lsl, and register-only and/orr/eor/bic, shifted operands `lsl #k`), or
/// None.
fn low_half_form(line: &str) -> Option<String> {
    let (m, ops) = split_insn(line)?;
    if !matches!(m, "add" | "sub" | "mul" | "madd" | "msub" | "neg" | "mvn" | "lsl" | "and" | "orr" | "eor" | "bic") {
        return None;
    }
    let p: Vec<&str> = ops.split(',').map(str::trim).collect();
    // A shift by a register counts mod 64 in the x form and mod 32 in the
    // w form: (uint32_t)(1 << 32) is 0, but lsl w0, w9, w0 makes it 1.
    if m == "lsl" && !p.get(2).is_some_and(|c| c.starts_with('#')) {
        return None;
    }
    let mut out = Vec::with_capacity(p.len());
    for op in &p {
        if let Some(r) = gpr_operand(op).filter(|_| op.starts_with('x')) {
            out.push(wreg_name(r).to_string());
        } else if *op == "xzr" {
            out.push("wzr".to_string());
        } else if let Some(imm) = op.strip_prefix('#') {
            let v = parse_imm(op)?;
            let ok = match m {
                "add" | "sub" => v <= 4095,
                "lsl" => v < 32,
                _ => false,
            };
            if !ok || imm.is_empty() {
                return None;
            }
            out.push(op.to_string());
        } else if let Some(k) = op.strip_prefix("lsl #") {
            k.parse::<u32>().ok().filter(|&k| k < 32)?;
            out.push(op.to_string());
        } else {
            return None;
        }
    }
    Some(format!("    {} {}", m, out.join(", ")))
}

/// `mov wA, wA` (a zero extension) right after a 32-bit write of wA, which
/// has already cleared the upper half: `sub w13, w13, w10; mov w13, w13`.
/// After a 64-bit write of xA whose low half depends only on its operands'
/// low halves, that write becomes its 32-bit form (lz_hash's `mul x13, x13,
/// x0; mov w13, w13` is `mul w13, w13, w0`).
fn drop_redundant_zero_extend(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let mut prev: Option<usize> = None;
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        if let Some(("mov", ops)) = split_insn(&lines[i]) {
            let (a, b) = first_and_rest(ops);
            let b = b.trim_fast();
            if a.starts_with('w') && a == b {
                if let Some(p) = prev {
                    let info = line_info(&lines[p], kinds[p], &|_| None);
                    let wrote = split_insn(&lines[p]).is_some_and(|(m, o)| !m.starts_with("st") && first_and_rest(o).0 == a);
                    if wrote && matches!(info.flow, Flow::Next) && info.uses != ALL_REGS && gpr_operand(a).is_some_and(|r| info.defs & (1 << r) != 0)
                        && !matches!(kinds[p], LineKind::Call | LineKind::Label) {
                        kinds[i] = LineKind::Nop;
                        changed = true;
                        continue;
                    }
                    let wrote_x = split_insn(&lines[p]).is_some_and(|(_, o)| {
                        let d = first_and_rest(o).0;
                        d.starts_with('x') && gpr_operand(d) == gpr_operand(a)
                    });
                    if wrote_x && info.defs.count_ones() == 1 {
                        if let Some(w) = low_half_form(&lines[p]) {
                            lines[p] = w;
                            kinds[p] = classify_line(&lines[p]);
                            kinds[i] = LineKind::Nop;
                            changed = true;
                            continue;
                        }
                    }
                }
            }
        }
        prev = (kinds[i] != LineKind::Label).then_some(i);
    }
    changed
}

/// `mov xR, #0` whose only read, R dying there, is an operand of a
/// conditional select: the select reads the zero register instead
/// (`csel x0, x13, xzr, hs`, as for `m >= w ? m - w : 0`). `#1` or `#-1`
/// as a `csel` source becomes the increment or inverse of the zero register:
/// `mov x9, #1; csel x14, x2, x9, ne` is `csinc x14, x2, xzr, ne`.
fn zero_reg_into_select(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let live = live_out_all(lines, kinds, n);
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        let Some(("mov", ops)) = split_insn(&lines[i]) else { continue };
        let (r, imm) = first_and_rest(ops);
        let imm = imm.trim_fast();
        if !matches!(imm, "#0" | "#1" | "#-1") {
            continue;
        }
        let Some(rn) = gpr_operand(r) else { continue };
        let mut j = i + 1;
        let mut skipped = 0;
        while j < n && skipped < 4 {
            if kinds[j] == LineKind::Nop {
                j += 1;
                continue;
            }
            let info = line_info(&lines[j], kinds[j], &|_| None);
            if info.uses & (1 << rn) != 0 || !matches!(info.flow, Flow::Next) || matches!(kinds[j], LineKind::Label | LineKind::Call) {
                break;
            }
            if info.defs & (1 << rn) != 0 {
                j = n;
                break;
            }
            skipped += 1;
            j += 1;
        }
        if j >= n || skipped >= 4 {
            continue;
        }
        let Some((m @ ("csel" | "csinc" | "csinv" | "csneg"), sops)) = split_insn(&lines[j]) else { continue };
        let p: Vec<&str> = sops.split(',').map(str::trim).collect();
        let [d, a, b, cond] = p[..] else { continue };
        // The select's first two sources only, at the select's width.
        let zero = if d.starts_with('w') { "wzr" } else { "xzr" };
        let swap = |x: &str| if gpr_operand(x) == Some(rn) { zero.to_string() } else { x.to_string() };
        if gpr_operand(d) == Some(rn) || gpr_operand(cond).is_some() || (gpr_operand(a) != Some(rn) && gpr_operand(b) != Some(rn))
            || live[j] & (1 << rn) != 0 {
            continue;
        }
        if imm != "#0" {
            let op = if imm == "#1" { "csinc" } else { "csinv" };
            let (Some(inv), "csel") = (invert_condition(cond), m) else { continue };
            lines[j] = match (gpr_operand(a) == Some(rn), gpr_operand(b) == Some(rn)) {
                (false, true) => format!("    {} {}, {}, {}, {}", op, d, a, zero, cond),
                (true, false) => format!("    {} {}, {}, {}, {}", op, d, b, zero, inv),
                _ => continue,
            };
            kinds[j] = classify_line(&lines[j]);
            kinds[i] = LineKind::Nop;
            changed = true;
            continue;
        }
        lines[j] = format!("    {} {}, {}, {}, {}", m, d, swap(a), swap(b), cond);
        kinds[j] = classify_line(&lines[j]);
        kinds[i] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// `neg A, B` whose only read, A dying there, is a `csel` between A and
/// B: a conditional negation, `cneg D, B, cc` (the condition inverted
/// when B is the first source). vdbeSorterCompareInt's `neg x0, x12;
/// cmp x10, #0; csel x12, x0, x12, ne` for `if (desc) res = -res`.
fn fold_neg_into_cneg(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let live = live_out_all(lines, kinds, n);
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        let Some(("neg", ops)) = split_insn(&lines[i]) else { continue };
        let (a, b) = first_and_rest(ops);
        let b = b.trim_fast();
        let (Some(an), Some(bn)) = (gpr_operand(a), gpr_operand(b)) else { continue };
        if an == bn || an > 28 || bn > 30 || a.as_bytes()[0] != b.as_bytes()[0] {
            continue;
        }
        // Up to four straight-line lines that leave A and B alone.
        let mut j = i + 1;
        let mut skipped = 0;
        while j < n && skipped < 4 {
            if kinds[j] == LineKind::Nop {
                j += 1;
                continue;
            }
            let info = line_info(&lines[j], kinds[j], &|_| None);
            if info.uses & (1 << an) != 0 || !matches!(info.flow, Flow::Next) || matches!(kinds[j], LineKind::Label | LineKind::Call) {
                break;
            }
            if info.defs & ((1 << an) | (1 << bn)) != 0 {
                j = n;
                break;
            }
            skipped += 1;
            j += 1;
        }
        if j >= n || skipped >= 4 {
            continue;
        }
        let Some(("csel", sops)) = split_insn(&lines[j]) else { continue };
        let p: Vec<&str> = sops.split(',').map(str::trim).collect();
        let [d, x, y, cond] = p[..] else { continue };
        if d.as_bytes()[0] != a.as_bytes()[0] || x.as_bytes()[0] != a.as_bytes()[0] || y.as_bytes()[0] != a.as_bytes()[0]
            || (live[j] & (1 << an) != 0 && gpr_operand(d) != Some(an)) {
            continue;
        }
        let cc = match (gpr_operand(x), gpr_operand(y)) {
            (Some(xn), Some(yn)) if xn == an && yn == bn => cond.to_string(),
            (Some(xn), Some(yn)) if xn == bn && yn == an => match invert_condition(cond) {
                Some(c) => c.to_string(),
                None => continue,
            },
            _ => continue,
        };
        lines[j] = format!("    cneg {}, {}, {}", d, b, cc);
        kinds[j] = classify_line(&lines[j]);
        kinds[i] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// Fold conditional increments into `csinc` / `cinc`:
/// - Pattern A: `add T, Y, #1; ...; csel D, T, X, cc` (or `csel D, X, T, cc`)
///   with `T` dead after the select (or `D == T`) becomes `csinc D, X, Y, !cc`
///   (or `cinc D, Y, cc` when `X == Y`), or `csinc D, X, Y, cc`.
/// - Pattern B: `cset T, cc; ...; add D, N, T` (or `add D, T, N`) with `T`
///   dead after the add (or `D == T`) and no flag write in between becomes
///   `cinc D, N, cc`.
fn fold_inc_into_csinc(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let live = live_out_all(lines, kinds, n);
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        let Some((mnem, ops)) = split_insn(&lines[i]) else { continue };
        match mnem {
            "add" => {
                let p: Vec<&str> = ops.split(',').map(str::trim).collect();
                let [t, y, imm] = p[..] else { continue };
                if imm != "#1" {
                    continue;
                }
                let (Some(tn), Some(yn)) = (gpr_operand(t), gpr_operand(y)) else { continue };
                if tn == yn || t.as_bytes()[0] != y.as_bytes()[0] {
                    continue;
                }
                let width = t.as_bytes()[0];
                let mut j = i + 1;
                let mut skipped = 0;
                while j < n && skipped < 4 {
                    if kinds[j] == LineKind::Nop {
                        j += 1;
                        continue;
                    }
                    let info = line_info(&lines[j], kinds[j], &|_| None);
                    if info.uses & (1 << tn) != 0 || !matches!(info.flow, Flow::Next)
                        || matches!(kinds[j], LineKind::Label | LineKind::Call)
                    {
                        break;
                    }
                    if info.defs & ((1 << tn) | (1 << yn)) != 0 {
                        j = n;
                        break;
                    }
                    skipped += 1;
                    j += 1;
                }
                if j >= n || skipped >= 4 {
                    continue;
                }
                let Some(("csel", sops)) = split_insn(&lines[j]) else { continue };
                let sp: Vec<&str> = sops.split(',').map(str::trim).collect();
                let [d, a, b, cond] = sp[..] else { continue };
                if d.as_bytes()[0] != width || a.as_bytes()[0] != width || b.as_bytes()[0] != width
                    || a == "sp" || b == "sp" || d == "sp"
                    || (live[j] & (1 << tn) != 0 && gpr_operand(d) != Some(tn))
                {
                    continue;
                }
                let new_line = match (gpr_operand(a) == Some(tn), gpr_operand(b) == Some(tn)) {
                    (true, false) => {
                        let Some(inv) = invert_condition(cond) else { continue };
                        if b == y {
                            format!("    cinc {}, {}, {}", d, y, cond)
                        } else {
                            format!("    csinc {}, {}, {}, {}", d, b, y, inv)
                        }
                    }
                    (false, true) => {
                        format!("    csinc {}, {}, {}, {}", d, a, y, cond)
                    }
                    _ => continue,
                };
                lines[j] = new_line;
                kinds[j] = classify_line(&lines[j]);
                kinds[i] = LineKind::Nop;
                changed = true;
            }
            "cset" => {
                let p: Vec<&str> = ops.split(',').map(str::trim).collect();
                let [t, cond] = p[..] else { continue };
                let Some(tn) = gpr_operand(t) else { continue };
                if invert_condition(cond).is_none() {
                    continue;
                }
                let mut j = i + 1;
                let mut skipped = 0;
                while j < n && skipped < 4 {
                    if kinds[j] == LineKind::Nop {
                        j += 1;
                        continue;
                    }
                    let info = line_info(&lines[j], kinds[j], &|_| None);
                    let m = split_insn(&lines[j]).map_or("", |(m, _)| m);
                    if info.uses & (1 << tn) != 0 || !matches!(info.flow, Flow::Next)
                        || matches!(kinds[j], LineKind::Label | LineKind::Call)
                    {
                        break;
                    }
                    if info.defs & (1 << tn) != 0 || sets_flags(m) {
                        j = n;
                        break;
                    }
                    skipped += 1;
                    j += 1;
                }
                if j >= n || skipped >= 4 {
                    continue;
                }
                let Some(("add", aops)) = split_insn(&lines[j]) else { continue };
                let ap: Vec<&str> = aops.split(',').map(str::trim).collect();
                let [d, x, y] = ap[..] else { continue };
                let Some(dn) = gpr_operand(d) else { continue };
                let width = d.as_bytes()[0];
                if x.as_bytes()[0] != width || y.as_bytes()[0] != width {
                    continue;
                }
                if live[j] & (1 << tn) != 0 && dn != tn {
                    continue;
                }
                let other = match (gpr_operand(x), gpr_operand(y)) {
                    (Some(xn), Some(yn)) if xn == tn && yn != tn => y,
                    (Some(xn), Some(yn)) if yn == tn && xn != tn => x,
                    _ => continue,
                };
                lines[j] = format!("    cinc {}, {}, {}", d, other, cond);
                kinds[j] = classify_line(&lines[j]);
                kinds[i] = LineKind::Nop;
                changed = true;
            }
            _ => {}
        }
    }
    changed
}

/// `mvn T, Y; ...; csel D, T, X, cc` (or `csel D, X, T, cc`) with `T` dead
/// after the select (or `D == T`) becomes `csinv D, X, Y, !cc` (or `csinv D,
/// X, Y, cc`).
fn fold_mvn_into_csinv(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let live = live_out_all(lines, kinds, n);
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        let Some(("mvn", ops)) = split_insn(&lines[i]) else { continue };
        let p: Vec<&str> = ops.split(',').map(str::trim).collect();
        let [t, y] = p[..] else { continue };
        let (Some(tn), Some(yn)) = (gpr_operand(t), gpr_operand(y)) else { continue };
        if tn == yn || t.as_bytes()[0] != y.as_bytes()[0] {
            continue;
        }
        let width = t.as_bytes()[0];
        let mut j = i + 1;
        let mut skipped = 0;
        while j < n && skipped < 4 {
            if kinds[j] == LineKind::Nop {
                j += 1;
                continue;
            }
            let info = line_info(&lines[j], kinds[j], &|_| None);
            if info.uses & (1 << tn) != 0
                || !matches!(info.flow, Flow::Next)
                || matches!(kinds[j], LineKind::Label | LineKind::Call)
            {
                break;
            }
            if info.defs & ((1 << tn) | (1 << yn)) != 0 {
                j = n;
                break;
            }
            skipped += 1;
            j += 1;
        }
        if j >= n || skipped >= 4 {
            continue;
        }
        let Some(("csel", sops)) = split_insn(&lines[j]) else { continue };
        let sp: Vec<&str> = sops.split(',').map(str::trim).collect();
        let [d, a, b, cond] = sp[..] else { continue };
        if d.as_bytes()[0] != width
            || a.as_bytes()[0] != width
            || b.as_bytes()[0] != width
            || a == "sp"
            || b == "sp"
            || d == "sp"
            || (live[j] & (1 << tn) != 0 && gpr_operand(d) != Some(tn))
        {
            continue;
        }
        let new_line = match (gpr_operand(a) == Some(tn), gpr_operand(b) == Some(tn)) {
            (true, false) => {
                let Some(inv) = invert_condition(cond) else { continue };
                format!("    csinv {}, {}, {}, {}", d, b, y, inv)
            }
            (false, true) => {
                format!("    csinv {}, {}, {}, {}", d, a, y, cond)
            }
            _ => continue,
        };
        lines[j] = new_line;
        kinds[j] = classify_line(&lines[j]);
        kinds[i] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// `sub T, A, B; ...; cmp A, B` (straight-line, up to 4 intervening instructions
/// that neither touch flags nor modify A/B, with T distinct from A and B)
/// becomes `subs T, A, B`, dropping the redundant `cmp`: zlib `slide_hash`'s
/// `m >= w ? m - w : 0` and saturating subtracts.
fn fuse_sub_cmp_into_subs(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        let Some(("sub", ops)) = split_insn(&lines[i]) else { continue };
        let p: Vec<&str> = ops.split(',').map(str::trim).collect();
        let [t, a, b] = p[..] else { continue };
        let (Some(tn), Some(an)) = (gpr_operand(t), gpr_operand(a)) else { continue };
        let width = a.as_bytes()[0];
        if t.as_bytes()[0] != width || tn == an {
            continue;
        }
        let b_reg = if b.starts_with('#') {
            None
        } else {
            let Some(bn) = gpr_operand(b) else { continue };
            if b.as_bytes()[0] != width || tn == bn {
                continue;
            }
            Some(bn)
        };
        let ab_mask: RegSet = (1 << an) | b_reg.map_or(0, |r| 1 << r);
        let mut j = i + 1;
        let mut skipped = 0;
        let mut found = None;
        while j < n && skipped < 5 {
            if kinds[j] == LineKind::Nop {
                j += 1;
                continue;
            }
            if let Some(("cmp", cops)) = split_insn(&lines[j]) {
                let cp: Vec<&str> = cops.split(',').map(str::trim).collect();
                if cp.len() == 2 && cp[0] == a && cp[1] == b {
                    found = Some(j);
                    break;
                }
            }
            let info = line_info(&lines[j], kinds[j], &|_| None);
            let m = split_insn(&lines[j]).map_or("", |(m, _)| m);
            if !matches!(info.flow, Flow::Next) || matches!(kinds[j], LineKind::Label | LineKind::Call)
                || sets_flags(m) || reads_flags(m) || (info.defs & ab_mask) != 0
            {
                break;
            }
            skipped += 1;
            j += 1;
        }
        if let Some(cmp_idx) = found {
            lines[i] = format!("    subs {}, {}, {}", t, a, b);
            kinds[i] = classify_line(&lines[i]);
            kinds[cmp_idx] = LineKind::Nop;
            changed = true;
        }
    }
    changed
}

/// A constant built again into the register that still holds it
///   movz x0, #985; movk x0, #1, lsl #16; mul w1, w1, w0
///   movz x0, #985; movk x0, #1, lsl #16; add w1, w1, w0
/// in straight-line code with nothing writing the register in between: the
/// second build goes (and `mul` then `add` of the same w0 fuse into madd).
fn reuse_constants(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    // The lines building a constant at i: mov/movz/movn #imm, then movks of
    // the same register. (register, last line index)
    let group = |lines: &[String], kinds: &[LineKind], i: usize| -> Option<(u8, Vec<usize>)> {
        let (m, ops) = split_insn(&lines[i])?;
        let (reg, imm) = first_and_rest(ops);
        if !matches!(m, "mov" | "movz" | "movn") || !imm.trim_fast().starts_with('#') {
            return None;
        }
        let r = gpr_operand(reg)?;
        let mut idx = vec![i];
        let mut k = i + 1;
        while k < n {
            if kinds[k] == LineKind::Nop {
                k += 1;
                continue;
            }
            match split_insn(&lines[k]) {
                Some(("movk", o)) if first_and_rest(o).0 == reg => idx.push(k),
                _ => break,
            }
            k += 1;
        }
        Some((r, idx))
    };
    let mut changed = false;
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        let Some((r, first)) = group(lines, kinds, i) else { continue };
        let text: Vec<String> = first.iter().map(|&k| lines[k].trim_fast().to_string()).collect();
        let mut j = *first.last().unwrap() + 1;
        let mut seen = 0;
        while j < n && seen < 32 {
            if kinds[j] == LineKind::Nop {
                j += 1;
                continue;
            }
            if let Some((r2, again)) = group(lines, kinds, j) {
                if r2 == r && again.len() == text.len() && again.iter().zip(&text).all(|(&k, t)| lines[k].trim_fast() == t) {
                    for &k in &again {
                        kinds[k] = LineKind::Nop;
                    }
                    changed = true;
                    j = *again.last().unwrap() + 1;
                    continue;
                }
            }
            let info = line_info(&lines[j], kinds[j], &|_| None);
            // (A line the model does not know, such as `adc x1, x3, x5`,
            // writes nothing as far as line_info says: stop there.)
            if !matches!(info.flow, Flow::Next) || matches!(kinds[j], LineKind::Label | LineKind::Call)
                || info.defs & (1 << r) != 0 || info.uses == ALL_REGS {
                break;
            }
            seen += 1;
            j += 1;
        }
    }
    changed
}

/// `mul T, A, B` then `add D, C, T` (either order) or `sub D, C, T`, with T
/// dead afterwards: `madd D, A, B, C` / `msub D, A, B, C`. A load that leaves
/// T, A and B alone may stand between them, the product then being taken at
/// the add: a GEP whose base lives on the stack reloads it there
/// (`pOp = &aOp[pOp->p2 - 1]` in sqlite3VdbeExec).
fn fuse_mul_into_madd(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let live = live_out_all(lines, kinds, n);
    let next = |kinds: &[LineKind], mut k: usize| {
        k += 1;
        while k < n && kinds[k] == LineKind::Nop {
            k += 1;
        }
        k
    };
    for i in 0..n {
        let Some(("mul", ops)) = split_insn(&lines[i]) else { continue };
        let m: Vec<&str> = ops.split(',').map(str::trim).collect();
        let [t, a, b] = m[..] else { continue };
        let Some(tr) = gpr_operand(t) else { continue };
        let mut j = next(kinds, i);
        if j >= n {
            continue;
        }
        if let Some(("ldr", lops)) = split_insn(&lines[j]) {
            let (rt, mem) = first_and_rest(lops);
            let keeps = |f: &str| gpr_operand(f) != gpr_operand(rt);
            if gpr_operand(rt).is_some() && mem.trim_end().ends_with(']') && !mentions_reg(lops, tr) && keeps(a) && keeps(b) {
                j = next(kinds, j);
                if j >= n {
                    continue;
                }
            }
        }
        let Some((op @ ("add" | "sub"), aops)) = split_insn(&lines[j]) else { continue };
        let s: Vec<&str> = aops.split(',').map(str::trim).collect();
        let [d, x, y] = s[..] else { continue };
        // Same register width throughout, plain registers only.
        let w = t.starts_with('w');
        if [d, x, y, a, b].iter().any(|r| r.starts_with('w') != w || gpr_operand(r).is_none()) {
            continue;
        }
        let c = match (op, x == t, y == t) {
            ("add", true, false) => y,
            ("add", false, true) | ("sub", false, true) => x,
            _ => continue,
        };
        if live[j] & (1 << tr) != 0 && gpr_operand(d) != Some(tr) {
            continue;
        }
        let fused = if op == "add" { "madd" } else { "msub" };
        lines[j] = format!("    {} {}, {}, {}, {}", fused, d, a, b, c);
        kinds[j] = classify_line(&lines[j]);
        kinds[i] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// A load or store through a bare base register paired with a step of that
/// register (`add`/`sub xB, xB, #k`) within a few straight-line instructions
/// that do not mention `xB` becomes one writeback access: access then step
/// becomes post-indexed `[xB], #±k`, and step then access becomes pre-indexed
/// `[xB, #±k]!` (skipped when the access could otherwise pair with an adjacent
/// load or store into `ldp`/`stp`). Never folds when the loaded or stored
/// register is also the base register (ARMv8-A constrains `n == t` with
/// writeback as unpredictable).
fn fold_step_into_access(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    const MAX_SKIP: usize = 6;
    fn parse_ld2_bare(line: &str) -> Option<(&str, &str, u8, i64)> {
        let ("ld2", ops) = split_insn(line)? else { return None };
        let (list, mem) = ops.rsplit_once(',')?;
        let list = list.trim_fast();
        if !list.starts_with('{') || !list.ends_with('}') {
            return None;
        }
        let base = mem.trim_fast().strip_prefix('[').and_then(|m| m.strip_suffix(']'))?;
        let b = base.strip_prefix('x').and(gpr_operand(base))?;
        let req = if list.contains(".16b") || list.contains(".8h") || list.contains(".4s") || list.contains(".2d") {
            32
        } else if list.contains(".8b") || list.contains(".4h") || list.contains(".2s") {
            16
        } else {
            return None;
        };
        Some((list, base, b, req))
    }
    fn parse_bare_access(line: &str) -> Option<(&str, &str, &str, u8)> {
        let (mn @ ("ldr" | "ldrsw" | "ldrb" | "ldrh" | "ldrsb" | "ldrsh" | "str" | "strb" | "strh"), ops) =
            split_insn(line)? else { return None };
        let (rt, mem) = first_and_rest(ops);
        let base = mem.trim_fast().strip_prefix('[').and_then(|m| m.strip_suffix(']'))?;
        let b = base.strip_prefix('x').and(gpr_operand(base))?;
        if gpr_operand(rt) == Some(b) {
            return None;
        }
        Some((mn, rt, base, b))
    }
    let parse_step = |line: &str| -> Option<(u8, i64)> {
        let (op @ ("add" | "sub"), sops) = split_insn(line)? else { return None };
        let s: Vec<&str> = sops.split(',').map(str::trim).collect();
        let [d, x, k] = s[..] else { return None };
        if d != x || !d.starts_with('x') {
            return None;
        }
        let b = gpr_operand(d)?;
        let k = parse_imm(k)?;
        let step = if op == "add" && (1..=255).contains(&k) {
            k as i64
        } else if op == "sub" && (1..=256).contains(&k) {
            -(k as i64)
        } else {
            return None;
        };
        Some((b, step))
    };
    let can_skip = |line: &str, kind: LineKind, b: u8| -> bool {
        if matches!(kind, LineKind::Label | LineKind::Call | LineKind::Branch
            | LineKind::CondBranch | LineKind::CmpBranch | LineKind::Ret) {
            return false;
        }
        let info = line_info(line, kind, &|_| None);
        matches!(info.flow, Flow::Next)
            && info.uses & (1 << b) == 0
            && info.defs & (1 << b) == 0
            && !mentions_reg(line, b)
    };
    let would_block_pair = |lines: &[String], kinds: &[LineKind], j: usize, mn: &str, rt: &str, base: &str| -> bool {
        if !matches!(mn, "ldr" | "str") || gpr_operand(rt).is_none() {
            return false;
        }
        let Some(width) = rt.chars().next().filter(|&c| c == 'x' || c == 'w') else { return false };
        let size = if width == 'x' { 8i64 } else { 4i64 };
        let mut k = j + 1;
        let mut seen = 0;
        while k < n && seen < 4 {
            if kinds[k] == LineKind::Nop {
                k += 1;
                continue;
            }
            if matches!(kinds[k], LineKind::Label | LineKind::Call | LineKind::Branch
                | LineKind::CondBranch | LineKind::CmpBranch | LineKind::Ret) {
                break;
            }
            if let Some((km, kops)) = split_insn(&lines[k]) {
                if km == mn {
                    let (krt, kmem) = first_and_rest(kops);
                    if krt.starts_with(width) && gpr_operand(krt).is_some() {
                        if let Some(inner) = kmem.trim_fast().strip_prefix('[').and_then(|m| m.strip_suffix(']')) {
                            if let Some((kb, koff)) = inner.split_once(',') {
                                if kb.trim_fast() == base
                                    && koff.trim_fast().strip_prefix('#').and_then(|v| v.parse::<i64>().ok())
                                        .is_some_and(|off| off == size || off == -size)
                                {
                                    return true;
                                }
                            }
                        }
                    }
                }
            }
            seen += 1;
            k += 1;
        }
        false
    };

    let mut changed = false;
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        if let Some((_, _, b, req)) = parse_ld2_bare(&lines[i]) {
            let mut j = i + 1;
            let mut skipped = 0;
            let mut found: Option<usize> = None;
            while j < n {
                if kinds[j] == LineKind::Nop {
                    j += 1;
                    continue;
                }
                if let Some((b2, step)) = parse_step(&lines[j]) {
                    if b2 == b {
                        if step == req {
                            found = Some(j);
                        }
                        break;
                    }
                }
                if skipped == MAX_SKIP || !can_skip(&lines[j], kinds[j], b) {
                    break;
                }
                skipped += 1;
                j += 1;
            }
            if let Some(j) = found {
                let (list, base, _, req) = parse_ld2_bare(&lines[i]).unwrap();
                lines[i] = format!("    ld2 {}, [{}], #{}", list, base, req);
                kinds[i] = classify_line(&lines[i]);
                lines[j].clear();
                kinds[j] = LineKind::Nop;
                changed = true;
            }
        } else if let Some((_, _, _, b)) = parse_bare_access(&lines[i]) {
            let mut j = i + 1;
            let mut skipped = 0;
            let mut found: Option<(usize, i64)> = None;
            while j < n {
                if kinds[j] == LineKind::Nop {
                    j += 1;
                    continue;
                }
                if let Some((b2, step)) = parse_step(&lines[j]) {
                    if b2 == b {
                        found = Some((j, step));
                        break;
                    }
                }
                if skipped == MAX_SKIP || !can_skip(&lines[j], kinds[j], b) {
                    break;
                }
                skipped += 1;
                j += 1;
            }
            if let Some((j, step)) = found {
                let (mn, rt, base, _) = parse_bare_access(&lines[i]).unwrap();
                lines[i] = format!("    {} {}, [{}], #{}", mn, rt, base, step);
                kinds[i] = classify_line(&lines[i]);
                lines[j].clear();
                kinds[j] = LineKind::Nop;
                changed = true;
            }
        } else if let Some((b, step)) = parse_step(&lines[i]) {
            let mut j = i + 1;
            let mut skipped = 0;
            let mut found: Option<usize> = None;
            while j < n {
                if kinds[j] == LineKind::Nop {
                    j += 1;
                    continue;
                }
                if let Some((mn, rt, base, b2)) = parse_bare_access(&lines[j]) {
                    if b2 == b {
                        if !would_block_pair(lines, kinds, j, mn, rt, base) {
                            found = Some(j);
                        }
                        break;
                    }
                }
                if skipped == MAX_SKIP || !can_skip(&lines[j], kinds[j], b) {
                    break;
                }
                skipped += 1;
                j += 1;
            }
            if let Some(j) = found {
                let (mn, rt, base, _) = parse_bare_access(&lines[j]).unwrap();
                lines[j] = format!("    {} {}, [{}, #{}]!", mn, rt, base, step);
                kinds[j] = classify_line(&lines[j]);
                lines[i].clear();
                kinds[i] = LineKind::Nop;
                changed = true;
            }
        }
    }
    changed
}

/// An immediate operand (`#63`, `#0x3f`).
fn parse_imm(op: &str) -> Option<u64> {
    let v = op.strip_prefix('#')?;
    match v.strip_prefix("0x") {
        Some(hex) => u64::from_str_radix(hex, 16).ok(),
        None => v.parse().ok(),
    }
}

/// `mov wA, wB` (a zero extension) whose one read, the next instruction,
/// can take wB with the extension folded in, A dead after it:
///   add|sub xC, xD, xA            -> add|sub xC, xD, wB, uxtw
///   lsr xC, xA, #k                -> lsr wC, wB, #k
/// (`s->window + cur_match` with an unsigned cur_match, and `chain_length
/// >> 2`, in longest_match.)
fn fold_zero_extension_into_user(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let live = live_out_all(lines, kinds, n);
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        let Some(("mov", ops)) = split_insn(&lines[i]) else { continue };
        let [a, b] = ops.split(',').map(str::trim).collect::<Vec<_>>()[..] else { continue };
        if !a.starts_with('w') || !b.starts_with('w') {
            continue;
        }
        let (Some(ar), Some(br)) = (gpr_operand(a), gpr_operand(b)) else { continue };
        if ar == br || ar > 28 || br > 28 {
            continue;
        }
        let mut j = i + 1;
        while j < n && kinds[j] == LineKind::Nop {
            j += 1;
        }
        if j >= n {
            continue;
        }
        let Some((mn, jops)) = split_insn(&lines[j]) else { continue };
        let q: Vec<&str> = jops.split(',').map(str::trim).collect();
        let xa = xreg_name(ar);
        let new = match (mn, &q[..]) {
            ("add" | "sub", [c, d, x]) if *x == xa && c.starts_with('x') && d.starts_with('x')
                && gpr_operand(c).is_some() && gpr_operand(d).is_some_and(|r| r != ar) =>
                format!("    {} {}, {}, {}, uxtw", mn, c, d, wreg_name(br)),
            ("add", [c, x, d]) if *x == xa && c.starts_with('x') && d.starts_with('x')
                && gpr_operand(c).is_some() && gpr_operand(d).is_some_and(|r| r != ar) =>
                format!("    add {}, {}, {}, uxtw", c, d, wreg_name(br)),
            ("lsr", [c, x, k]) if *x == xa && c.starts_with('x') => {
                let (Some(cr), Some(shift)) = (gpr_operand(c), parse_imm(k)) else { continue };
                if shift < 32 {
                    format!("    lsr {}, {}, {}", wreg_name(cr), wreg_name(br), k)
                } else if shift < 64 {
                    format!("    mov {}, #0", c)
                } else {
                    continue;
                }
            }
            _ => continue,
        };
        let dest = gpr_operand(q[0]);
        if dest.is_none() || (live[j] & (1 << ar) != 0 && dest != Some(ar)) {
            continue;
        }
        lines[j] = new;
        kinds[j] = classify_line(&lines[j]);
        lines[i].clear();
        kinds[i] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// `lsr T, S, #k` immediately followed by `and D, T, #(2^w - 1)` (T dead
/// afterwards unless it is D) becomes `ubfx D, S, #k, #w`: a bit-field
/// extraction (`(m >> 6) & 63`) in one instruction. An `asr` the same,
/// as the field lies below the sign copies it brings in (jsonTranslateBlobToText's
/// `(x >> 4) & 0xff` of a signed value).
fn fuse_shift_mask_into_ubfx(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let live = live_out_all(lines, kinds, n);
    for i in 0..n {
        let Some(("lsr" | "asr", ops)) = split_insn(&lines[i]) else { continue };
        let p: Vec<&str> = ops.split(',').map(str::trim).collect();
        let [t, s, k] = p[..] else { continue };
        let (Some(tr), Some(sr), Some(k)) = (gpr_operand(t), gpr_operand(s), parse_imm(k)) else { continue };
        let width = if t.starts_with('w') { 32 } else { 64 };
        if s.starts_with('w') != (width == 32) {
            continue;
        }
        let mut j = i + 1;
        while j < n && kinds[j] == LineKind::Nop {
            j += 1;
        }
        if j >= n {
            continue;
        }
        let Some(("and", aops)) = split_insn(&lines[j]) else { continue };
        let a: Vec<&str> = aops.split(',').map(str::trim).collect();
        let [d, x, m] = a[..] else { continue };
        let (Some(dr), Some(m)) = (gpr_operand(d), parse_imm(m)) else { continue };
        if gpr_operand(x) != Some(tr) || m == 0 || m & (m + 1) != 0 {
            continue;
        }
        let w = 64 - m.leading_zeros() as u64;
        // A 32-bit shift brings in zeros above bit 31, as does a w-form
        // result.
        let limit = if d.starts_with('w') { 32 } else { width };
        if k + w > limit.min(width) {
            continue;
        }
        if live[j] & (1 << tr) != 0 && dr != tr {
            continue;
        }
        // A field within the low 32 bits extracts in w form (writing wD
        // clears the upper half), so 32-bit copies of S can feed it.
        let (d, src) = if k + w <= 32 { (wreg_name(dr), wreg_name(sr)) } else { (xreg_name(dr), xreg_name(sr)) };
        lines[j] = format!("    ubfx {}, {}, #{}, #{}", d, src, k, w);
        kinds[j] = classify_line(&lines[j]);
        kinds[i] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// The signed overflow test of an add or subtract, branched on, as the
/// overflow builtins lower it, six lines in a row:
///   add S, A, B; eor P, S, A; eor Q, S, B; and T, P, Q; asr T, T, #63; tbnz wT, #0, L
///   sub S, A, B; eor P, A, B; eor Q, S, A; ...
/// (the eors either way round) is the add or subtract's own overflow flag:
/// `adds S, A, B; b.vs L` (`b.vc` for tbz). P, Q and T must die there and
/// nothing after read the flags. sqlite3AddInt64 in OP_Add.
fn fuse_overflow_test_into_flags(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let mut live: Option<Vec<RegSet>> = None;
    for i in 0..n {
        let Some((op @ ("add" | "sub"), ops)) = split_insn(&lines[i]) else { continue };
        let regs = |ops: &str| -> Option<Vec<u8>> { ops.split(',').map(|o| gpr_operand(o.trim_fast())).collect() };
        let Some(r) = regs(ops) else { continue };
        let [s, a, b] = r[..] else { continue };
        let x = ops.trim_start().starts_with('x');
        if s == a || s == b || a == b || s > 28 {
            continue;
        }
        // The five lines after, Nops aside.
        let mut at = [0usize; 5];
        let mut k = i;
        for slot in at.iter_mut() {
            k += 1;
            while k < n && kinds[k] == LineKind::Nop {
                k += 1;
            }
            *slot = k.min(n);
        }
        if at[3] >= n {
            continue;
        }
        let insn = |k: usize| split_insn(&lines[k]).filter(|(_, o)| o.trim_start().starts_with(if x { 'x' } else { 'w' }));
        let (Some(("eor", e1)), Some(("eor", e2)), Some(("and", an)), Some((mn @ ("asr" | "ubfx" | "lsr"), sh))) =
            (insn(at[0]), insn(at[1]), insn(at[2]), insn(at[3])) else { continue };
        let (Some(e1), Some(e2), Some(an)) = (regs(e1), regs(e2), regs(an)) else { continue };
        let (&[p, p1, p2], &[q, q1, q2], &[t, t1, t2]) = (&e1[..], &e2[..], &an[..]) else { continue };
        let pair = |u: u8, v: u8, (y, z): (u8, u8)| (u, v) == (y, z) || (u, v) == (z, y);
        // Each eor reads S, A and B as the add left them.
        if q1 == p || q2 == p || p == q {
            continue;
        }
        let want = if op == "add" { [(s, a), (s, b)] } else { [(a, b), (s, a)] };
        let fits = (pair(p1, p2, want[0]) && pair(q1, q2, want[1])) || (pair(p1, p2, want[1]) && pair(q1, q2, want[0]));
        if !fits || !pair(t1, t2, (p, q)) {
            continue;
        }
        let top = if x { "#63" } else { "#31" };
        // The sign bit of T: kept in place (asr) for a tbz/tbnz of bit 0, or
        // extracted to D (ubfx #63, #1 or lsr #63) for a cbz/cbnz or a value.
        let shift = sh.split(',').map(str::trim).collect::<Vec<_>>();
        let (d, test) = match (mn, &shift[..]) {
            ("asr", &[dd, _, k]) if gpr_operand(dd) == Some(t) && k == top => (t, ["tbz", "tbnz"]),
            ("ubfx", &[dd, _, k, "#1"]) | ("lsr", &[dd, _, k]) if k == top => match gpr_operand(dd) {
                Some(d) => (d, ["cbz", "cbnz"]),
                None => continue,
            },
            _ => continue,
        };
        if gpr_operand(shift[1]) != Some(t) {
            continue;
        }
        let head = format!("    {}s {}", op, ops.trim_fast());
        let live = live.get_or_insert_with(|| live_out_all(lines, kinds, n));
        let temps: RegSet = 1 << p | 1 << q | 1 << t;
        let branch = lines.get(at[4]).and_then(|l| split_insn(l)).and_then(|(m, o)| {
            let tp: Vec<&str> = o.split(',').map(str::trim).collect();
            let target = match (&tp[..], test[0] == "tbz") {
                (&[r, "#0", target], true) | (&[r, target], false) if gpr_operand(r) == Some(d) => target,
                _ => return None,
            };
            let cc = if m == test[1] { "vs" } else if m == test[0] { "vc" } else { return None };
            (live[at[4]] & (temps | 1 << d) == 0 && flags_dead_after(lines, kinds, at[4] + 1, n))
                .then(|| format!("    b.{} {}", cc, target))
        });
        let last = match branch {
            Some(b) => {
                lines[at[4]] = b;
                at[4]
            }
            // The flag as a value: cset.
            None if mn != "asr" && live[at[3]] & temps & !(1 << d) == 0 && flags_dead_after(lines, kinds, at[3] + 1, n) => {
                lines[at[3]] = format!("    cset {}, vs", wreg_name(d));
                at[3]
            }
            None => continue,
        };
        kinds[last] = classify_line(&lines[last]);
        lines[i] = head;
        kinds[i] = classify_line(&lines[i]);
        for &k in &at[..4] {
            if k != last {
                kinds[k] = LineKind::Nop;
            }
        }
        changed = true;
    }
    changed
}

/// Whether register `r` holds a 32-bit result: the last write before line
/// `i`, in the same straight-line run, is by a `w` destination, which clears
/// the upper half.
fn upper32_zero_before(lines: &[String], kinds: &[LineKind], i: usize, r: u8) -> bool {
    for k in (0..i).rev() {
        match kinds[k] {
            LineKind::Nop => continue,
            LineKind::Label | LineKind::Branch | LineKind::Call | LineKind::Ret => return false,
            _ => {}
        }
        let Some((op, ops)) = split_insn(&lines[k]) else { return false };
        if op.starts_with("ldp") || op.starts_with("stp") || ops.contains("]!") || ops.contains("], ") {
            // Pairs and writeback write more than their first operand.
            if ops.split(',').any(|o| gpr_operand(o.trim_fast().trim_start_matches('[').trim_end_matches(']')) == Some(r)) {
                return false;
            }
            continue;
        }
        if op.starts_with("str") || matches!(op, "cmp" | "cmn" | "tst" | "ccmp" | "ccmn" | "fcmp") {
            continue;
        }
        let first = ops.split(',').next().unwrap_or("").trim_fast();
        if gpr_operand(first) == Some(r) {
            return first.starts_with('w');
        }
    }
    false
}

/// `lsl T, A, #l; orr D, T, A, lsr #r` with l + r the register's width is one
/// `ror D, A, #r`, as is the same with the shifts swapped (T dead after unless
/// it is D). Hashes and ciphers are full of these: BLAKE3's portable code had
/// 436 for clang and none here.
///
/// Values of 32 bits are in `x` form in the `orr`, whose `lsr` then reads the
/// upper half too, so there A must be a 32-bit result:
/// `(uint32_t)x << 25 | x >> 7` of a 64-bit x is the same two instructions and
/// no rotate. A copy `mov B, A` just before may leave the `orr` reading B.
fn fold_shifts_into_rotate(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let mut live: Option<Vec<RegSet>> = None;
    for i in 0..n {
        let Some((first_op @ ("lsl" | "lsr"), ops)) = split_insn(&lines[i]) else { continue };
        let p: Vec<&str> = ops.split(',').map(str::trim).collect();
        let [tt, aa, k] = p[..] else { continue };
        let (Some(t), Some(a)) = (gpr_operand(tt), gpr_operand(aa)) else { continue };
        let Some(k1) = k.strip_prefix('#').and_then(|v| v.parse::<u32>().ok()) else { continue };
        let wide = tt.starts_with('x');
        if wide != aa.starts_with('x') || k1 == 0 {
            continue;
        }
        let mut j = i + 1;
        while j < n && kinds[j] == LineKind::Nop {
            j += 1;
        }
        if j >= n {
            continue;
        }
        let Some(("orr", oops)) = split_insn(&lines[j]) else { continue };
        let q: Vec<&str> = oops.split(',').map(str::trim).collect();
        let [d, x, y, sh] = q[..] else { continue };
        let (Some(dr), Some(xr), Some(b)) = (gpr_operand(d), gpr_operand(x), gpr_operand(y)) else { continue };
        if xr != t {
            continue;
        }
        let Some((op2, k2)) = sh.split_once(" #") else { continue };
        let Ok(k2) = k2.parse::<u32>() else { continue };
        let other = if first_op == "lsl" { "lsr" } else { "lsl" };
        let bits = if wide { 64 } else { 32 };
        if op2 != other || k1 + k2 != bits {
            continue;
        }
        // The orr's width: an x orr of 32-bit values, or the shift's own.
        let x_orr = d.starts_with('x');
        if x_orr != x.starts_with('x') || x_orr != y.starts_with('x') || (wide && !x_orr) {
            continue;
        }
        if !wide && x_orr && first_op != "lsl" {
            continue;
        }
        // The same value on both sides, directly or through a copy just before.
        let same = b == a && t != a;
        let copied = {
            let mut c = i;
            while c > 0 && kinds[c - 1] == LineKind::Nop {
                c -= 1;
            }
            c > 0 && split_insn(&lines[c - 1]).is_some_and(|(op, ops)| {
                op == "mov" && {
                    let m: Vec<&str> = ops.split(',').map(str::trim).collect();
                    matches!(m[..], [mb, ma] if gpr_operand(mb) == Some(b) && gpr_operand(ma) == Some(a) && mb.starts_with(&ma[..1]))
                }
            })
        };
        if !same && !copied {
            continue;
        }
        if !wide && x_orr && !upper32_zero_before(lines, kinds, i, b) {
            continue;
        }
        if dr != t {
            let live = live.get_or_insert_with(|| live_out_all(lines, kinds, n));
            if live[j] & (1 << t) != 0 {
                continue;
            }
        }
        let right = if first_op == "lsl" { k2 } else { k1 };
        let reg = |r: u8| format!("{}{}", if wide { 'x' } else { 'w' }, r);
        lines[j] = format!("    ror {}, {}, #{}", reg(dr), reg(b), right);
        kinds[j] = classify_line(&lines[j]);
        kinds[i] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// `asr T, A, #63; add D, A, T, lsr #63` (T dead after unless it is D), the
/// rounding of a signed halving, adds A's sign bit, which is `A, lsr #63`
/// itself: `add D, A, A, lsr #63` (32-bit: #31). vdbeRecordCompareString's
/// `(serial_type - 12) / 2`.
fn fold_sign_into_halving(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let mut live: Option<Vec<RegSet>> = None;
    for i in 0..n {
        let Some(("asr", ops)) = split_insn(&lines[i]) else { continue };
        let p: Vec<&str> = ops.split(',').map(str::trim).collect();
        let [tt, aa, k] = p[..] else { continue };
        let top = if tt.starts_with('x') { "#63" } else { "#31" };
        let (Some(t), Some(a)) = (gpr_operand(tt), gpr_operand(aa)) else { continue };
        if k != top || t == a || tt.starts_with('x') != aa.starts_with('x') {
            continue;
        }
        let mut j = i + 1;
        while j < n && kinds[j] == LineKind::Nop {
            j += 1;
        }
        if j >= n {
            continue;
        }
        let Some(("add", aops)) = split_insn(&lines[j]) else { continue };
        let q: Vec<&str> = aops.split(',').map(str::trim).collect();
        let [d, x, y, sh] = q[..] else { continue };
        let Some(dr) = gpr_operand(d) else { continue };
        if gpr_operand(x) != Some(a) || x != aa || y != tt || sh != format!("lsr {}", top) {
            continue;
        }
        if dr != t {
            let live = live.get_or_insert_with(|| live_out_all(lines, kinds, n));
            if live[j] & (1 << t) != 0 {
                continue;
            }
        }
        lines[j] = format!("    add {}, {}, {}, {}", d, x, x, sh);
        kinds[j] = classify_line(&lines[j]);
        kinds[i] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// Whether the last write of register `r` before line `i`, in the same
/// straight-line run, leaves bits 16 and up of it zero (`ldrh`, `ldrb`,
/// `uxth`, `uxtb`, a mask or field of at most 16 bits, a 32-bit shift right
/// by 16 or more).
fn upper16_zero_before(lines: &[String], kinds: &[LineKind], i: usize, r: u8) -> bool {
    for k in (0..i).rev() {
        if kinds[k] == LineKind::Nop {
            continue;
        }
        match classify_access(&lines[k], kinds[k]) {
            Access::Barrier => return false,
            Access::Write { .. } => {}
            _ => continue,
        }
        let Some((mn, ops)) = split_insn(&lines[k]) else { return false };
        let p: Vec<&str> = ops.split(',').map(str::trim).collect();
        if gpr_operand(p[0]) != Some(r) {
            continue;
        }
        let w_form = p[0].starts_with('w');
        return match (mn, &p[..]) {
            ("ldrh" | "ldrb" | "ldurh" | "ldurb", _) => w_form,
            ("uxth" | "uxtb", _) => true,
            ("and", [_, _, m]) => parse_imm(m).is_some_and(|m| m <= 0xffff),
            ("ubfx", [_, _, _, w]) => parse_imm(w).is_some_and(|w| w <= 16),
            ("lsr", [_, _, s]) => w_form && parse_imm(s).is_some_and(|s| s >= 16),
            _ => false,
        };
    }
    false
}

/// get2byte's two byte loads, merged high byte first:
///   ldrb wA, [B, #k]; ldrb wC, [B, #k+1]; orr D, C, A, lsl #8
/// with A and C read by the `orr` only, and dead after it (A perhaps a
/// signed byte, `ldrsb xA` or `ldrb` and `sxtb`): one halfword
/// load and a byte swap, `ldrh wC, [B, #k]; rev16 wD, wC` (freeSpace and
/// pageFindSlot walking a page's free-block list). The halfword load goes
/// where the later byte load was, so nothing between the two may store,
/// write B, or touch A or C.
fn fuse_byte_pair_into_halfword(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let live = live_out_all(lines, kinds, n);
    // `ldrb wR, [B]` or `[B, #k]`, or `ldrsb xR`: (R, B, k, signed).
    let byte_load = |line: &str| -> Option<(u8, u8, i64, bool)> {
        let (m @ ("ldrb" | "ldrsb"), ops) = split_insn(line)? else { return None };
        let signed = m == "ldrsb";
        let (r, mem) = first_and_rest(ops);
        let mem = mem.trim_fast().strip_prefix('[')?.strip_suffix(']')?;
        let (b, k) = match mem.split_once(',') {
            Some((b, k)) => (b.trim_fast(), parse_imm(k.trim_fast())?),
            None => (mem.trim_fast(), 0),
        };
        (r.starts_with(if signed { 'x' } else { 'w' }) && b.starts_with('x')).then_some(())?;
        Some((gpr_operand(r)?, gpr_operand(b)?, i64::try_from(k).ok()?, signed))
    };
    for o in 0..n {
        let orr = lines[o].clone();
        let Some(("orr", ops)) = split_insn(&orr) else { continue };
        let p: Vec<&str> = ops.split(',').map(str::trim).collect();
        let [d, c, a, "lsl #8"] = p[..] else { continue };
        let (Some(dn), Some(cn), Some(an)) = (gpr_operand(d), gpr_operand(c), gpr_operand(a)) else { continue };
        if cn == an || dn > 28 {
            continue;
        }
        // The two loads, a few straight-line lines back, and for a signed
        // high byte (OP_Column's 2-byte integer) its `sxtb A, wA`.
        let mut sx: Option<usize> = None;
        let (mut la, mut lc) = (None, None);
        let mut signed_a = false;
        let mut k = o;
        let mut seen = 0;
        while k > 0 && seen < 6 && (la.is_none() || lc.is_none()) {
            k -= 1;
            if kinds[k] == LineKind::Nop {
                continue;
            }
            seen += 1;
            if !matches!(classify_access(&lines[k], kinds[k]), Access::Write { .. } | Access::ReadOnly) {
                break;
            }
            match byte_load(&lines[k]) {
                Some((r, b, off, sg)) if r == an && la.is_none() && !(sg && sx.is_some()) => {
                    la = Some((k, b, off));
                    signed_a = sg;
                }
                Some((r, b, off, false)) if r == cn && lc.is_none() => lc = Some((k, b, off)),
                _ => {
                    if la.is_none() && sx.is_none() {
                        if let Some(("sxtb", so)) = split_insn(&lines[k]) {
                            let (sd, ss) = first_and_rest(so);
                            if gpr_operand(sd) == Some(an) && gpr_operand(ss.trim_fast()) == Some(an) && ss.trim_fast().starts_with('w') {
                                sx = Some(k);
                            }
                        }
                    }
                }
            }
        }
        let (Some((ka, ba, offa)), Some((kc, bc, offc))) = (la, lc) else { continue };
        // Little-endian, the shifted byte the higher one (lz_hash's
        // `p[0] | p[1] << 8`): the halfword as it is, no swap.
        let little = offa == offc + 1 && sx.is_none() && !signed_a;
        if ba != bc || (offc != offa + 1 && !little) || ba == an || ba == cn {
            continue;
        }
        let offa = if little { offc } else { offa };
        let (first, last) = (ka.min(kc), ka.max(kc));
        // Between the first load and the `orr`: no store, nothing writing B,
        // and A and C left to the loads and the `orr`.
        let regs = (1u32 << an) | (1 << cn);
        let ok = (first + 1..o).filter(|&l| l != ka && l != kc && Some(l) != sx && kinds[l] != LineKind::Nop).all(|l| {
            let info = line_info(&lines[l], kinds[l], &|_| None);
            let m = split_insn(&lines[l]).map_or("", |(m, _)| m);
            !m.starts_with("st") && info.defs & (1 << ba) == 0 && (info.uses | info.defs) & regs == 0
                && matches!(info.flow, Flow::Next) && info.uses != ALL_REGS
        });
        let dead = |r: u8| r == dn || live[o] & (1 << r) == 0;
        if !ok || !dead(an) || !dead(cn) {
            continue;
        }
        let mem = if offa == 0 {
            format!("[{}]", xreg_name(ba))
        } else {
            format!("[{}, #{}]", xreg_name(ba), offa)
        };
        // (An odd or negative offset assembles to the unscaled ldurh.)
        if !(offa >= 0 && offa % 2 == 0 && offa <= 8190 || (-256..=255).contains(&offa)) {
            continue;
        }
        let load = "ldrh";
        if signed_a {
            // The signed high byte's own load: the halfword at the first
            // load, swapped at the second, sign-extended by the `orr`.
            lines[first] = format!("    {} {}, {}", load, wreg_name(cn), mem);
            kinds[first] = classify_line(&lines[first]);
            lines[last] = format!("    rev16 {}, {}", wreg_name(cn), wreg_name(cn));
            kinds[last] = classify_line(&lines[last]);
            lines[o] = format!("    sxth {}, {}", d, wreg_name(cn));
            kinds[o] = classify_line(&lines[o]);
            changed = true;
            continue;
        }
        if let Some(ks) = sx {
            // Signed: the halfword at the first load (nothing between
            // stores or moves B), swapped at the next of the sign extension
            // and the other load, and sign-extended by the `orr`.
            if ks < ka {
                continue;
            }
            let (mid, other) = (ks.min(last), ks.max(last));
            lines[first] = format!("    {} {}, {}", load, wreg_name(cn), mem);
            kinds[first] = classify_line(&lines[first]);
            lines[mid] = format!("    rev16 {}, {}", wreg_name(cn), wreg_name(cn));
            kinds[mid] = classify_line(&lines[mid]);
            kinds[other] = LineKind::Nop;
            lines[o] = format!("    sxth {}, {}", d, wreg_name(cn));
            kinds[o] = classify_line(&lines[o]);
            changed = true;
            continue;
        }
        // The halfword goes into the register of the later load.
        let r = if last == kc { cn } else { an };
        lines[last] = format!("    {} {}, {}", load, wreg_name(r), mem);
        kinds[last] = classify_line(&lines[last]);
        kinds[first] = LineKind::Nop;
        lines[o] = if little {
            format!("    mov {}, {}", wreg_name(dn), wreg_name(r))
        } else {
            format!("    rev16 {}, {}", wreg_name(dn), wreg_name(r))
        };
        kinds[o] = classify_line(&lines[o]);
        changed = true;
    }
    changed
}

/// `rev wT, wS` then `lsr wD, wT, #16` (or `ubfx wD, wT, #16, #16`), a
/// 16-bit byte swap, with T dead afterwards and the upper half of S zero
/// (get2byte's `ldrh`): `rev16 wD, wS`, which swaps the bytes of each half
/// in place.
fn fuse_rev_into_rev16(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let mut live: Option<Vec<RegSet>> = None;
    for i in 0..n {
        let Some(("rev", ops)) = split_insn(&lines[i]) else { continue };
        let p: Vec<&str> = ops.split(',').map(str::trim).collect();
        let [t, s] = p[..] else { continue };
        if !t.starts_with('w') || !s.starts_with('w') {
            continue;
        }
        let (Some(tr), Some(sr)) = (gpr_operand(t), gpr_operand(s)) else { continue };
        let mut j = i + 1;
        while j < n && kinds[j] == LineKind::Nop {
            j += 1;
        }
        if j >= n {
            continue;
        }
        let Some((mn, sops)) = split_insn(&lines[j]) else { continue };
        let q: Vec<&str> = sops.split(',').map(str::trim).collect();
        let shift16 = match (mn, &q[..]) {
            ("lsr", [_, _, k]) => parse_imm(k) == Some(16),
            ("ubfx", [_, _, k, w]) => parse_imm(k) == Some(16) && parse_imm(w) == Some(16),
            _ => false,
        };
        if !shift16 || !q[0].starts_with('w') || gpr_operand(q[1]) != Some(tr) || !q[1].starts_with('w') {
            continue;
        }
        let Some(dr) = gpr_operand(q[0]) else { continue };
        if !upper16_zero_before(lines, kinds, i, sr) {
            continue;
        }
        let live = live.get_or_insert_with(|| live_out_all(lines, kinds, n));
        if dr != tr && live[j] & (1 << tr) != 0 {
            continue;
        }
        lines[j] = format!("    rev16 {}, {}", wreg_name(dr), wreg_name(sr));
        kinds[j] = classify_line(&lines[j]);
        kinds[i] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// A sign-extending byte or halfword load whose next instruction masks the
/// loaded register to bits the load itself gives (`ldrsb x12, [x20, x21];
/// and x12, x12, #0xff`, a `char` read as `unsigned char`): the load
/// zero-extends instead, and a mask of the whole byte or halfword (or
/// `uxtb`/`uxth`) goes. Another destination for the mask needs the loaded
/// register dead after it, and then becomes a move.
fn fuse_signed_load_mask(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let mut live: Option<Vec<RegSet>> = None;
    for i in 0..n {
        let Some((m, ops)) = split_insn(&lines[i]) else { continue };
        let (unsigned, full) = match m {
            "ldrsb" => ("ldrb", 0xff),
            "ldursb" => ("ldurb", 0xff),
            "ldrsh" => ("ldrh", 0xffff),
            "ldursh" => ("ldurh", 0xffff),
            _ => continue,
        };
        let (d, mem) = first_and_rest(ops);
        let Some(dr) = gpr_operand(d) else { continue };
        let mut j = i + 1;
        while j < n && kinds[j] == LineKind::Nop {
            j += 1;
        }
        if j >= n {
            continue;
        }
        let Some((mn, jops)) = split_insn(&lines[j]) else { continue };
        let q: Vec<&str> = jops.split(',').map(str::trim).collect();
        let mask = match (mn, &q[..]) {
            ("and", [_, _, k]) => parse_imm(k).filter(|&k| k <= full),
            ("uxtb", [_, _]) => Some(0xff),
            ("uxth", [_, _]) if full == 0xffff => Some(0xffff),
            _ => None,
        };
        let Some(mask) = mask else { continue };
        if gpr_operand(q[1]) != Some(dr) {
            continue;
        }
        let Some(er) = gpr_operand(q[0]) else { continue };
        if er != dr {
            let live = live.get_or_insert_with(|| live_out_all(lines, kinds, n));
            if live[j] & (1 << dr) != 0 {
                continue;
            }
        }
        lines[i] = format!("    {} {}, {}", unsigned, wreg_name(dr), mem.trim_fast());
        kinds[i] = classify_line(&lines[i]);
        if mask == full {
            if er == dr {
                kinds[j] = LineKind::Nop;
            } else {
                lines[j] = format!("    mov {}, {}", wreg_name(er), wreg_name(dr));
                kinds[j] = classify_line(&lines[j]);
            }
        }
        changed = true;
    }
    changed
}

/// `sxtb|uxtb|sxth|uxth A, wB` immediately followed by a byte or halfword
/// store of wA that the extension does not change (`strb` after a byte or
/// halfword extension, `strh` after a halfword one), with A dead afterwards:
/// the store takes wB and the extension goes. A mask of the low byte or
/// halfword (`and A, B, #0xffff`) counts as uxtb or uxth.
fn fold_extend_into_narrow_store(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let live = live_out_all(lines, kinds, n);
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        let Some((m, ops)) = split_insn(&lines[i]) else { continue };
        let (a, rest) = first_and_rest(ops);
        let (ext, b) = match m {
            "sxtb" | "uxtb" | "sxth" | "uxth" => (m, rest.trim_fast()),
            "and" => match rest.split(',').map(str::trim).collect::<Vec<_>>()[..] {
                [b, "#0xff" | "#255"] => ("uxtb", b),
                [b, "#0xffff" | "#65535"] => ("uxth", b),
                _ => continue,
            },
            _ => continue,
        };
        let (Some(ar), Some(br)) = (gpr_operand(a), gpr_operand(b)) else { continue };
        let mut j = i + 1;
        while j < n && kinds[j] == LineKind::Nop {
            j += 1;
        }
        if j >= n {
            continue;
        }
        let Some((st, sops)) = split_insn(&lines[j]) else { continue };
        let fits = match st {
            "strb" | "sturb" => true,
            "strh" | "sturh" => ext.ends_with('h'),
            _ => false,
        };
        let (v, addr) = first_and_rest(sops);
        let wb_overlap = (addr.contains("]!") || addr.contains("],")) && mentions_reg(addr, br);
        if !fits || gpr_operand(v) != Some(ar) || mentions_reg(addr, ar) || wb_overlap || live[j] & (1 << ar) != 0 {
            continue;
        }
        lines[j] = format!("    {} {},{}", st, wreg_name(br), addr);
        kinds[j] = classify_line(&lines[j]);
        lines[i].clear();
        kinds[i] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// `sxtw xA, wB` whose every read, until A dies, can take wB with the
/// extension folded into the instruction:
///   add|sub xC, xD, xA [, lsl #s]      -> add|sub xC, xD, wB, sxtw [#s]
///   ldr|str R, [xD, xA [, lsl #s]]     -> [xD, wB, sxtw [#s]]
///   madd|msub xC, xA, xM, xN           -> smaddl|smsubl xC, wB, wM, xN
///     (xM last named by a move of a 32-bit constant, after the sxtw)
///   cbz|cbnz xA, L                     -> cbz|cbnz wB, L
///   and xC, xA, #k (k < 2^32)          -> and wC, wB, #k
///   a 32-bit read of wA                -> wB
/// B must keep its value until A's last read. The sxtw then goes. (A may be
/// B: `sxtw x0, w0; cbnz x0, L` tests w0.)
fn fold_sxtw_into_users(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let live = live_out_all(lines, kinds, n);
    for i in 0..n {
        let LineKind::Sxtw { dst: a, src: b } = kinds[i] else { continue };
        if a > 28 || b > 28 || live[i] & (1 << a) == 0 {
            continue;
        }
        let mut rewrites: Vec<(usize, String)> = Vec::new();
        let mut prev = i;
        let mut ok = false;
        for k in i + 1..n {
            if kinds[k] == LineKind::Nop || access_is_transparent(&lines[k], kinds[k]) {
                continue;
            }
            if live[prev] & (1 << a) == 0 {
                ok = true;
                break;
            }
            let Some((mnemonic, ops)) = split_insn(&lines[k]) else { break };
            // A compare-and-branch that is A's last read on both paths.
            if kinds[k] == LineKind::CmpBranch && live[k] & (1 << a) == 0 {
                if let Some(new) = rewrite_sxtw_use(mnemonic, ops, false, a, b, &|r| last_mention(lines, kinds, i + 1, k, r)) {
                    rewrites.push((k, new));
                    ok = true;
                }
                break;
            }
            let access = classify_access(&lines[k], kinds[k]);
            if access == Access::Barrier {
                break;
            }
            let (dest, srcs) = match access {
                Access::Write { .. } if !mnemonic.starts_with("str") => {
                    let (d, s) = first_and_rest(ops);
                    (gpr_operand(d), s)
                }
                _ => (None, ops),
            };
            if mentions_reg(srcs, a) {
                match rewrite_sxtw_use(mnemonic, ops, dest.is_some(), a, b, &|r| last_mention(lines, kinds, i + 1, k, r)) {
                    Some(new) => rewrites.push((k, new)),
                    None => break,
                }
            }
            if dest == Some(a) {
                ok = true;
                break;
            }
            if dest == Some(b) && live[k] & (1 << a) != 0 {
                break;
            }
            prev = k;
        }
        if !ok {
            continue;
        }
        for (k, new) in rewrites {
            lines[k] = new;
            kinds[k] = classify_line(&lines[k]);
        }
        kinds[i] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// The last line of from..to naming register r, if any.
fn last_mention<'l>(lines: &'l [String], kinds: &[LineKind], from: usize, to: usize, r: u8) -> Option<&'l str> {
    (from..to).rev().find(|&k| kinds[k] != LineKind::Nop && mentions_reg(&lines[k], r)).map(|k| lines[k].as_str())
}

/// One read of xA rewritten to read wB sign-extended (see
/// fold_sxtw_into_users), or None. `setter` gives the last line naming a
/// register since the sxtw.
fn rewrite_sxtw_use<'l>(mnemonic: &str, ops: &str, first_is_dest: bool, a: u8, b: u8, setter: &dyn Fn(u8) -> Option<&'l str>) -> Option<String> {
    let (xa, wa, wb) = (xreg_name(a), wreg_name(a), wreg_name(b));
    let p: Vec<&str> = ops.split(',').map(str::trim).collect();
    let shift_amount = |s: &str| s.strip_prefix("lsl #").and_then(|k| k.parse::<u8>().ok()).filter(|&k| k <= 4);
    match mnemonic {
        "add" | "sub" if !ops.contains('[') => {
            let (c, d, x) = (p.first()?, p.get(1)?, p.get(2)?);
            let (d, x) = if *x == xa { (*d, *x) } else if mnemonic == "add" && *d == xa && p.len() == 3 { (*x, *d) } else { return None };
            if !c.starts_with('x') || !d.starts_with('x') || gpr_operand(d) == Some(a) || x != xa {
                return None;
            }
            let ext = match p.get(3) {
                None => "sxtw".to_string(),
                Some(s) => format!("sxtw #{}", shift_amount(s)?),
            };
            (p.len() <= 4).then(|| format!("    {} {}, {}, {}, {}", mnemonic, c, d, wb, ext))
        }
        "cbz" | "cbnz" => {
            let [x, target] = p[..] else { return None };
            (x == xa).then(|| format!("    {} {}, {}", mnemonic, wb, target))
        }
        // A shift of the extended value is a signed field of B: bits k..31
        // for `asr #k` (`(lo + hi) >> 1` of ints), B placed at k for `lsl #k`.
        "asr" | "lsl" if p.len() == 3 && p[1] == xa && p[0].starts_with('x') => {
            let k = parse_imm(p[2]).filter(|&k| (1..32).contains(&k))?;
            let xb = xreg_name(b);
            Some(if mnemonic == "asr" {
                format!("    sbfx {}, {}, #{}, #{}", p[0], xb, k, 32 - k)
            } else {
                format!("    sbfiz {}, {}, #{}, #32", p[0], xb, k)
            })
        }
        // A mask within the low 32 bits clears the extension anyway (the
        // 32-bit and zeroes the high half).
        "and" if p.len() == 3 && p[1] == xa => {
            let (c, k) = (gpr_operand(p[0])?, parse_imm(p[2])?);
            (p[0].starts_with('x') && k <= u32::MAX as u64
                && crate::backend::arm::assembler::encoder::encode_bitmask_imm(k, false).is_some())
                .then(|| format!("    and {}, {}, {}", wreg_name(c), wb, p[2]))
        }
        "madd" | "msub" => {
            let [c, m1, m2, acc] = p[..] else { return None };
            let other = if m1 == xa && m2 != xa { m2 } else if m2 == xa && m1 != xa { m1 } else { return None };
            if acc == xa || !c.starts_with('x') {
                return None;
            }
            // The other factor must be a sign-extended 32-bit constant.
            let o = gpr_operand(other)?;
            let (pm, pops) = split_insn(setter(o)?)?;
            let (pd, pv) = first_and_rest(pops);
            let k = parse_imm(pv.trim_fast()).map(|v| v as i64)
                .or_else(|| pv.trim_fast().strip_prefix("#-").and_then(|v| v.parse::<i64>().ok()).map(|v| -v))?;
            if pm != "mov" || pd != other || !(i32::MIN as i64..=i32::MAX as i64).contains(&k) {
                return None;
            }
            let fused = if mnemonic == "madd" { "smaddl" } else { "smsubl" };
            Some(format!("    {} {}, {}, {}, {}", fused, c, wb, wreg_name(o), acc))
        }
        _ if ops.contains('[') => {
            // Register-offset address: [xD, xA] or [xD, xA, lsl #s].
            let open = ops.find('[')?;
            let close = ops.find(']')?;
            let (before, inner, after) = (&ops[..open], &ops[open + 1..close], &ops[close..]);
            // A stored register may be wA (a 32-bit read), never xA; a
            // loaded one is written, not read.
            if reads_x_form(before, a) || after != "]" {
                return None;
            }
            let before = if first_is_dest { before.to_string() } else { replace_whole_word(before, wa, wb) };
            let q: Vec<&str> = inner.split(',').map(str::trim).collect();
            if q.len() < 2 || q[1] != xa || mentions_reg(q[0], a) || !q[0].starts_with('x') {
                return None;
            }
            let ext = match q.get(2) {
                None => "sxtw".to_string(),
                Some(s) => format!("sxtw #{}", shift_amount(s)?),
            };
            (q.len() <= 3).then(|| format!("    {} {}[{}, {}, {}]", mnemonic, before, q[0], wb, ext))
        }
        // Only 32-bit reads of A otherwise: the low half is the same.
        _ if first_is_dest => {
            let (d, rest) = first_and_rest(ops);
            (!reads_x_form(rest, a)).then(|| format!("    {} {},{}", mnemonic, d, replace_whole_word(rest, wa, wb)))
        }
        _ if !reads_x_form(ops, a) => Some(format!("    {} {}", mnemonic, replace_whole_word(ops, wa, wb))),
        _ => None,
    }
}

/// Delete register writes that are overwritten before any read.
fn eliminate_dead_writes(lines: &[String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        if classify_access(&lines[i], kinds[i]) != (Access::Write { deletable: true }) {
            continue;
        }
        let (_, ops) = split_insn(&lines[i]).unwrap_or(("", ""));
        let Some(r) = gpr_operand(first_and_rest(ops).0) else { continue };
        if reg_dead_after(lines, kinds, i + 1, n, r) {
            kinds[i] = LineKind::Nop;
            changed = true;
        }
    }
    changed
}

// ── Redundant sign extension ─────────────────────────────────────────────────
//
// Codegen keeps signed 32-bit values sign-extended in their x register, and
// an IR cast to 64 bits emits another `sxtw`. Track, through straight-line
// code, which registers already hold the sign extension of their low 32 bits;
// `sxtw xD, wS` of such a register is a plain copy (or nothing when D == S).

/// Whether writing `line` (destination register `dest` operand text) leaves
/// the destination equal to the sign extension of its low 32 bits.
fn writes_sign_extended(mnemonic: &str, dest: &str, srcs: &str, sext: &[bool; 29]) -> bool {
    let x_dest = dest.starts_with('x');
    match mnemonic {
        "sxtw" | "ldrsw" | "cset" | "csetm" => x_dest,
        // Byte/halfword sign extensions into an x register, and zero
        // extensions of at most 16 bits into either width.
        "sxtb" | "sxth" | "ldrsb" | "ldrsh" => x_dest,
        "uxtb" | "uxth" | "ldrb" | "ldrh" => true,
        // A count of at most 64.
        "clz" => true,
        // Results below 2^31: masking with a small non-negative immediate,
        // and 32-bit logical right shifts by at least one.
        "and" => {
            let imm = last_operand(srcs).strip_prefix('#').and_then(|v| v.parse::<i64>().ok());
            imm.is_some_and(|v| (0..=i32::MAX as i64).contains(&v))
        }
        "lsr" if !x_dest => {
            let imm = last_operand(srcs).strip_prefix('#').and_then(|v| v.parse::<i64>().ok());
            imm.is_some_and(|v| (1..32).contains(&v))
        }
        // A signed field of at most 32 bits, and an arithmetic right shift
        // of a sign-extended register.
        "sbfx" if x_dest => {
            let width = last_operand(srcs).strip_prefix('#').and_then(|v| v.parse::<i64>().ok());
            width.is_some_and(|w| (1..=32).contains(&w))
        }
        "asr" if x_dest => {
            let src = first_and_rest(srcs).0;
            last_operand(srcs).starts_with('#') && src.starts_with('x') && gpr_operand(src).is_some_and(|s| sext[s as usize])
        }
        // Selects between two sign-extended registers (or zero).
        "csel" if x_dest => {
            let (a, rest) = first_and_rest(srcs);
            let b = first_and_rest(rest).0;
            let ok = |r: &str| r == "xzr" || (r.starts_with('x') && gpr_operand(r).is_some_and(|n| sext[n as usize]));
            ok(a) && ok(b)
        }
        "mov" => {
            let src = srcs.trim_fast();
            if let Some(imm) = src.strip_prefix('#') {
                let imm = imm.trim_fast();
                let value = match imm.strip_prefix("0x").or_else(|| imm.strip_prefix("-0x")) {
                    Some(hex) => i64::from_str_radix(hex, 16).ok().map(|v| if imm.starts_with('-') { -v } else { v }),
                    None => imm.parse::<i64>().ok(),
                };
                return match value {
                    Some(v) if x_dest => (i32::MIN as i64..=i32::MAX as i64).contains(&v),
                    Some(v) => (0..=i32::MAX as i64).contains(&v),
                    None => false,
                };
            }
            x_dest && gpr_operand(src).is_some_and(|s| src.starts_with('x') && sext[s as usize])
        }
        _ => false,
    }
}

/// `sxtb xD, wS` / `sxth xD, wS` where S's last write in this straight-line
/// run already sign-extended a byte (halfword) to 64 bits (`ldrsb xS`,
/// `sxtb xS`; for halfwords also `ldrsh xS`, `sxth xS`): a move, or nothing.
fn eliminate_redundant_narrow_extends(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    // Per register: the width (1 or 2 bytes) its value is known to be
    // sign-extended from, as a 64-bit value.
    let mut ext: [Option<u8>; 29] = [None; 29];
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        if matches!(kinds[i], LineKind::Label) || classify_access(&lines[i], kinds[i]) == Access::Barrier {
            ext = [None; 29];
            continue;
        }
        let Some((m, ops)) = split_insn(&lines[i]) else { continue };
        let (dest, srcs) = first_and_rest(ops);
        let width = match m { "sxtb" | "ldrsb" => Some(1u8), "sxth" | "ldrsh" => Some(2), _ => None };
        if let (Some(w), "sxtb" | "sxth", Some(d), Some(s)) = (width, m, gpr_operand(dest), gpr_operand(srcs.trim_fast())) {
            if dest.starts_with('x') && ext[s as usize].is_some_and(|known| known <= w) {
                if d == s {
                    kinds[i] = LineKind::Nop;
                } else {
                    lines[i] = format!("    mov {}, {}", xreg_name(d), xreg_name(s));
                    kinds[i] = classify_line(&lines[i]);
                }
                changed = true;
                ext[d as usize] = ext[s as usize];
                continue;
            }
        }
        // Record what this line leaves in the registers it writes.
        let info = line_info(&lines[i], kinds[i], &|_| None);
        for r in 0..29 {
            if info.defs & (1 << r) != 0 {
                ext[r] = None;
            }
        }
        if let (Some(w), Some(d)) = (width, gpr_operand(dest)) {
            if dest.starts_with('x') {
                ext[d as usize] = Some(w);
            }
        }
    }
    changed
}

/// A repeated `add xA, sp, #k` (or `x29`) with nothing in between, in
/// straight-line code, writing xA or the base: nothing. Codegen rematerializes
/// a stack array's address for every access through it.
fn eliminate_repeated_frame_addrs(lines: &[String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    // Per register: the frame address line it holds.
    let mut holds: [Option<usize>; 29] = [None; 29];
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        if matches!(kinds[i], LineKind::Label) || classify_access(&lines[i], kinds[i]) == Access::Barrier {
            holds = [None; 29];
            continue;
        }
        let frame_addr = split_insn(&lines[i]).and_then(|(m, ops)| {
            let p: Vec<&str> = ops.split(',').map(str::trim).collect();
            (m == "add" && p.len() == 3 && matches!(p[1], "sp" | "x29") && p[2].starts_with('#') && p[0].starts_with('x'))
                .then(|| gpr_operand(p[0]))
                .flatten()
        });
        if let Some(a) = frame_addr {
            if holds[a as usize].is_some_and(|k| lines[k] == lines[i]) {
                kinds[i] = LineKind::Nop;
                changed = true;
                continue;
            }
        }
        let info = line_info(&lines[i], kinds[i], &|_| None);
        // Writing sp or x29 (directly, or by writeback) invalidates every
        // address; `line_info` tracks x0-x28 only.
        let dest = split_insn(&lines[i]).map(|(_, ops)| first_and_rest(ops).0);
        if matches!(dest, Some("sp" | "x29" | "w29")) || lines[i].contains("]!") || lines[i].contains("], #") {
            holds = [None; 29];
        }
        for (r, slot) in holds.iter_mut().enumerate() {
            if info.defs & (1 << r) != 0 {
                *slot = None;
            }
        }
        if let Some(a) = frame_addr {
            holds[a as usize] = Some(i);
        }
    }
    changed
}

/// The bit count `b` of an immediate `#2^b - 1` (b = 8, 16 or 32).
fn low_mask_bits(imm: &str) -> Option<u8> {
    let imm = imm.trim_fast().strip_prefix('#')?;
    let v = match imm.strip_prefix("0x") {
        Some(hex) => u64::from_str_radix(hex, 16).ok()?,
        None => imm.parse::<u64>().ok()?,
    };
    match v {
        0xff => Some(8),
        0xffff => Some(16),
        0xffff_ffff => Some(32),
        _ => None,
    }
}

/// `and D, S, #0xff` / `#0xffff` / `#0xffffffff` (or `uxtb`/`uxth`) where S's
/// last write in this straight-line run already left it below 2^8 / 2^16 /
/// 2^32 (`ldrb`, `ldrh`, `uxtb`, `uxth`, the same masks, any w-register
/// write): a move, or nothing. Codegen zero-extends every unsigned narrow
/// cast, including those of values just loaded with `ldrb`.
fn eliminate_redundant_zero_extends(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    // Per register: a bit count its 64-bit value is known to fit in.
    let mut bits: [Option<u8>; 29] = [None; 29];
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        if matches!(kinds[i], LineKind::Label) || classify_access(&lines[i], kinds[i]) == Access::Barrier {
            bits = [None; 29];
            continue;
        }
        let Some((m, ops)) = split_insn(&lines[i]) else { continue };
        let (dest, srcs) = first_and_rest(ops);
        let src = first_and_rest(srcs).0;
        let width = match m {
            "and" => low_mask_bits(last_operand(srcs)).filter(|_| srcs.split(',').count() == 2),
            "uxtb" => Some(8),
            "uxth" => Some(16),
            // `mov wN, wN` zero-extends xN: nothing after any w write of N
            // (an inline asm's `crc32cx wN, ...` as much as an `add`).
            "mov" if dest.starts_with('w') && dest == src && srcs.split(',').count() == 1 => Some(32),
            _ => None,
        };
        if let (Some(w), Some(d), Some(s)) = (width, gpr_operand(dest), gpr_operand(src)) {
            // An x-register source whose upper half is unknown is not
            // narrowed by a w-register write of the same bits; require an
            // x destination to read the same register width as the mask.
            if bits[s as usize].is_some_and(|known| known <= w) && (dest.starts_with('x') == src.starts_with('x')) {
                if d == s {
                    kinds[i] = LineKind::Nop;
                } else {
                    let (dn, sn) = if dest.starts_with('x') { (xreg_name(d), xreg_name(s)) }
                                   else { (wreg_name(d), wreg_name(s)) };
                    lines[i] = format!("    mov {}, {}", dn, sn);
                    kinds[i] = classify_line(&lines[i]);
                }
                changed = true;
                bits[d as usize] = bits[s as usize];
                continue;
            }
        }
        // Record what this line leaves in the registers it writes.
        let info = line_info(&lines[i], kinds[i], &|_| None);
        let copied = match (m, gpr_operand(src)) {
            ("mov", Some(s)) if srcs.split(',').count() == 1 && dest.starts_with('x') && src.starts_with('x') => bits[s as usize],
            _ => None,
        };
        // Swapping the bytes of each half keeps a zero upper half zero.
        let swapped = match (m, gpr_operand(src)) {
            ("rev16", Some(s)) if dest.starts_with('w') => bits[s as usize].filter(|&b| b <= 16),
            _ => None,
        }.map(|_| 16);
        for (r, slot) in bits.iter_mut().enumerate() {
            if info.defs & (1 << r) != 0 {
                *slot = None;
            }
        }
        if let Some(d) = gpr_operand(dest).filter(|d| info.defs & (1 << d) != 0) {
            bits[d as usize] = match m {
                "ldrb" | "uxtb" => Some(8),
                "ldrh" | "uxth" => Some(16),
                _ if width.is_some() => width,
                "mov" if copied.is_some() => copied,
                "rev16" if swapped.is_some() => swapped,
                _ if dest.starts_with('w') => Some(32),
                _ => None,
            };
        }
    }
    changed
}

fn eliminate_redundant_sxtw(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let mut sext = [false; 29];
    // Register -> the immediately preceding 32-bit bitwise op that defined it.
    let mut widenable: [Option<usize>; 29] = [None; 29];
    let mut last_wmov: Option<(u8, u8)> = None;
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        // `cbz xR` of a sign-extended R tests wR: R's upper half goes unread.
        if kinds[i] == LineKind::CmpBranch {
            if let Some((m @ ("cbz" | "cbnz"), ops)) = split_insn(&lines[i]) {
                let (r, target) = first_and_rest(ops);
                if let Some(x) = gpr_operand(r).filter(|&x| r.starts_with('x') && x <= 28 && sext[x as usize]) {
                    lines[i] = format!("    {} {}, {}", m, wreg_name(x), target.trim_fast());
                    kinds[i] = classify_line(&lines[i]);
                    changed = true;
                }
            }
        }
        let access = classify_access(&lines[i], kinds[i]);
        if access == Access::Barrier {
            sext = [false; 29];
            widenable = [None; 29];
            last_wmov = None;
            continue;
        }
        let line = lines[i].clone();
        let Some((mnemonic, ops)) = split_insn(&line) else { continue };
        let (dest, srcs) = first_and_rest(ops);
        // `mov wA, wB` then `sxtw xD, wA`: sign-extend wB directly.
        if let (LineKind::Sxtw { dst, src }, Some((a, b))) = (kinds[i], last_wmov) {
            if src == a && b <= 28 {
                lines[i] = format!("    sxtw {}, {}", xreg_name(dst), wreg_name(b));
                kinds[i] = classify_line(&lines[i]);
                changed = true;
            }
        }
        last_wmov = match kinds[i] {
            LineKind::Move { dst, src, is_32bit: true } if dst != src => Some((dst, src)),
            _ => None,
        };
        if let LineKind::Sxtw { dst, src } = kinds[i] {
            // `orr wS, wA, wB` of sign-extended A and B, then `sxtw xD, wS`:
            // the 64-bit bitwise op already gives the sign-extended result.
            // S's own upper half changes, so S must be overwritten or dead.
            let s_dead = dst == src || (src <= 28 && reg_dead_after(lines, kinds, i + 1, n, src));
            if src <= 28 && !sext[src as usize] && s_dead {
                if let Some(j) = widenable[src as usize].take() {
                    let (m, o) = split_insn(&lines[j]).unwrap_or(("", ""));
                    let widened = o.split(',').map(|r| r.trim_fast().replacen('w', "x", 1)).collect::<Vec<_>>().join(", ");
                    lines[j] = format!("    {} {}", m, widened);
                    kinds[j] = classify_line(&lines[j]);
                    sext[src as usize] = true;
                }
            }
            if dst <= 28 && src <= 28 && sext[src as usize] {
                if dst == src {
                    kinds[i] = LineKind::Nop;
                } else {
                    lines[i] = format!("    mov {}, {}", xreg_name(dst), xreg_name(src));
                    kinds[i] = classify_line(&lines[i]);
                    sext[dst as usize] = true;
                }
                changed = true;
                continue;
            }
        }
        widenable = [None; 29];
        if let Access::Write { .. } = access {
            if let Some(d) = gpr_operand(dest) {
                let new_sext = writes_sign_extended(mnemonic, dest, srcs, &sext);
                let regs: Vec<&str> = srcs.split(',').map(str::trim).collect();
                if matches!(mnemonic, "and" | "orr" | "eor") && dest.starts_with('w') && regs.len() == 2
                    && regs.iter().all(|r| r.starts_with('w') && gpr_operand(r).is_some_and(|n| sext[n as usize]))
                {
                    widenable[d as usize] = Some(i);
                }
                sext[d as usize] = new_sext;
            }
        }
        // Writeback addressing also updates the base register.
        if ops.contains("]!") || ops.contains("],") {
            sext = [false; 29];
        }
    }
    changed
}

// ── Tail calls ───────────────────────────────────────────────────────────────
//
// A call whose return leads straight to the epilogue (through fallthrough and
// jumps, nothing but callee-saved restores before the frame record's pop and
// `ret`) becomes a copy of that epilogue and a branch to the callee:
//   bl f; ... ldp x20, x21, [sp, #16]; ldp x29, x30, [sp], #32; ret
//   =>  ldp x20, x21, [sp, #16]; ldp x29, x30, [sp], #32; b f
// f then returns to our caller with what it leaves in the return registers.
// Only where the frame's address never escapes (x29 appears only in the frame
// record, sp outside an address only as `add/sub sp, sp, #N`), so f cannot be
// handed a pointer into the frame that is gone when it runs. Stack arguments
// and an indirect call's spilled target are popped by an `add sp` after the
// call, which no epilogue starts with. A function whose only calls become
// tail calls is then a leaf whose frame Phase 4 may drop, as clang emits
// SQLite's btreeParseCellPtr: no frame, `b btreeParseCellAdjustSizeForOverflow`.

use crate::ir::reexports::RETURNS_TWICE;

fn convert_tail_calls(lines: Vec<String>, kinds: Vec<LineKind>) -> (Vec<String>, Vec<LineKind>) {
    let n = lines.len();
    let mut tails: Vec<(usize, Vec<String>, String)> = Vec::new();
    for (start, end) in function_ranges(&lines, n) {
        if !frame_stays_private(&lines, &kinds, start, end) {
            continue;
        }
        let labels: std::collections::HashMap<&str, usize> = (start..end)
            .filter(|&k| kinds[k] == LineKind::Label)
            .filter_map(|k| label_name(&lines[k]).map(|l| (l, k)))
            .collect();
        let returns_w0 = (start..end).any(|k| lines[k] == RET_W0_MARKER);
        for i in start..end {
            if kinds[i] != LineKind::Call {
                continue;
            }
            let jump = match split_insn(&lines[i]) {
                Some(("bl", f)) => format!("    b {f}"),
                // A register the epilogue does not restore.
                Some(("blr", r)) if r.strip_prefix('x').and_then(|d| d.parse::<u8>().ok()).is_some_and(|d| d < 19) => format!("    br {r}"),
                _ => continue,
            };
            if let Some(epilogue) = epilogue_after(&lines, &kinds, i + 1, end, &labels, returns_w0) {
                tails.push((i, epilogue, jump));
            }
        }
    }
    if tails.is_empty() {
        return (lines, kinds);
    }
    let mut out_lines = Vec::with_capacity(n + tails.iter().map(|t| t.1.len()).sum::<usize>());
    let mut out_kinds = Vec::with_capacity(out_lines.capacity());
    let mut next = tails.into_iter().peekable();
    for (i, (line, kind)) in lines.into_iter().zip(kinds).enumerate() {
        if next.peek().is_some_and(|t| t.0 == i) {
            let (_, epilogue, jump) = next.next().unwrap();
            for l in epilogue {
                out_kinds.push(classify_line(&l));
                out_lines.push(l);
            }
            out_lines.push(jump);
            out_kinds.push(LineKind::Ret);
        } else {
            out_lines.push(line);
            out_kinds.push(kind);
        }
    }
    (out_lines, out_kinds)
}

/// Whether nothing in the function can hold an address in its frame: x29
/// only saved, set and restored, sp outside a memory operand only adjusted
/// by an immediate, and no call that returns twice.
fn frame_stays_private(lines: &[String], kinds: &[LineKind], start: usize, end: usize) -> bool {
    for k in start..end {
        if matches!(kinds[k], LineKind::Nop | LineKind::Label | LineKind::Directive) {
            continue;
        }
        let t = lines[k].trim_fast();
        if t.starts_with('.') {
            continue;
        }
        if let Some(("bl", f)) = split_insn(t) {
            if RETURNS_TWICE.contains(&f) {
                return false;
            }
        }
        let tokens = |s: &str| s.split(|c: char| !c.is_ascii_alphanumeric()).map(str::to_string).collect::<Vec<_>>();
        if tokens(t).iter().any(|w| matches!(w.as_str(), "x29" | "w29" | "fp"))
            && !(t.starts_with("stp x29, x30, [sp") || t.starts_with("ldp x29, x30, [sp") || t == "mov x29, sp") {
            return false;
        }
        // sp outside brackets.
        let mut outside = String::new();
        let mut depth = 0;
        for c in t.chars() {
            match c {
                '[' => depth += 1,
                ']' => depth -= 1,
                _ if depth == 0 => outside.push(c),
                _ => {}
            }
        }
        if tokens(&outside).iter().any(|w| w == "sp" || w == "wsp") && t != "mov x29, sp"
            && !((t.starts_with("add sp, sp, #") || t.starts_with("sub sp, sp, #")) && !t[13..].contains(',')) {
            return false;
        }
    }
    true
}

/// The epilogue a call's return reaches from line `from`: the restores of
/// callee-saved registers and the frame record's pop (`ldp x29, x30, [sp],
/// #N`, or `ldp x29, x30, [sp]` and `add sp, sp, #N`), right before `ret`.
/// In a function returning a 32-bit integer (`returns_w0`), an extension of
/// w0 into x0 on the way is left out: it only canonicalizes the upper half,
/// which the caller ignores.
fn epilogue_after(lines: &[String], kinds: &[LineKind], from: usize, end: usize,
                  labels: &std::collections::HashMap<&str, usize>, returns_w0: bool) -> Option<Vec<String>> {
    let skip = |mut k: usize| {
        while k < end && matches!(kinds[k], LineKind::Nop | LineKind::Label | LineKind::Directive) {
            k += 1;
        }
        k
    };
    let restore = |t: &str| {
        let Some((m, ops)) = split_insn(t) else { return false };
        let regs: Vec<&str> = match m {
            "ldp" => ops.splitn(3, ',').take(2).map(str::trim).collect(),
            "ldr" => ops.splitn(2, ',').take(1).map(str::trim).collect(),
            _ => return false,
        };
        let callee_saved = |r: &str| {
            r.strip_prefix('x').and_then(|d| d.parse::<u8>().ok()).is_some_and(|d| (19..=28).contains(&d))
                || r.strip_prefix('d').and_then(|d| d.parse::<u8>().ok()).is_some_and(|d| (8..=15).contains(&d))
        };
        regs.iter().all(|r| callee_saved(r)) && ops.contains("[sp, #") && ops.trim_end().ends_with(']')
    };
    let mut epilogue = Vec::new();
    let mut k = from;
    let mut hops = 0;
    loop {
        k = skip(k);
        if k >= end {
            return None;
        }
        let t = lines[k].trim_fast();
        if kinds[k] == LineKind::Branch {
            hops += 1;
            if hops > 8 {
                return None;
            }
            k = *labels.get(t.strip_prefix("b ")?.trim_fast())?;
            continue;
        }
        if let Some(rest) = t.strip_prefix("ldp x29, x30, [sp]") {
            epilogue.push(lines[k].clone());
            if rest.is_empty() {
                k = skip(k + 1);
                let add = lines.get(k)?.trim_fast();
                if k >= end || !add.starts_with("add sp, sp, #") || add[13..].contains(',') {
                    return None;
                }
                epilogue.push(lines[k].clone());
            } else if !rest.starts_with(", #") {
                return None;
            }
            k = skip(k + 1);
            return (k < end && kinds[k] == LineKind::Ret && lines[k].trim_fast() == "ret").then_some(epilogue);
        }
        if returns_w0 && matches!(t, "sxtw x0, w0" | "mov w0, w0") {
            k += 1;
            continue;
        }
        if !restore(t) {
            return None;
        }
        epilogue.push(lines[k].clone());
        k += 1;
    }
}

// ── Shrink-wrapping ──────────────────────────────────────────────────────────
//
// A function that calls out only on a slow path still builds its frame on
// every entry: SQLite's sqlite3BtreeNext saves x29, x30 and x20 to return 0
// or tail-call btreeNext on most calls. When blocks at the start of the
// function need no frame (no call, and no sp, fp, lr or callee-saved
// register outside their epilogues), branch only among themselves or to the
// block after them, and one of them leaves the function, the prologue moves
// to that block, under a new label their branches to it take, and their
// returns and tail calls drop their epilogues (the IR pass shrink_split
// lays functions out and splits values for this):
//
//   stp x29, x30, [sp, #-32]!          cbz w0, .L1
//   mov x29, sp                        mov x0, #0
//   str x20, [sp, #16]                 ret
//   cbz w0, .L1                  =>  .Lsw_0:
//   mov x0, #0                         stp x29, x30, [sp, #-32]!
//   ldr x20, [sp, #16]                 mov x29, sp
//   ldp x29, x30, [sp], #32            str x20, [sp, #16]
//   ret                              .L1:
// .L1:                                 ...
//
// The fast blocks may also branch to later blocks that nothing falls into
// (shrink_split's blocks on the edges into the slow region's other
// entries): each gets a copy of the prologue under a label of its own,
// which the fast blocks' branches there take. Nothing after the fast blocks
// may go back into them, or it would run into a prologue again
// (sqlite3_free_filename's scan for four zero bytes).
//
// The fast blocks run with the CFA at sp and the return address in x30, as
// the CFI before the moved prologue says; the blocks after it with the
// frame, as its CFI says. With several copies, the state before the first
// is remembered (`.cfi_remember_state`) and restored before each other.
// Functions with jump tables (`br`) are left alone.

/// One straight-line run of a function body: its lines (indices into the
/// line list), the label it starts with, the labels its branches go to,
/// whether it falls through to the next block, and the lines of the
/// epilogue before its `ret` or tail call, if it ends in one.
struct WrapBlock {
    lines: Vec<usize>,
    label: Option<String>,
    targets: Vec<String>,
    falls_through: bool,
    epilogue: Vec<usize>,
}

/// Whether an instruction line needs the frame: a call, or a mention of sp,
/// fp, lr or a callee-saved register (x19-x28, v8-v15 in any width).
fn needs_frame(line: &str, kind: LineKind) -> bool {
    if kind == LineKind::Call {
        return true;
    }
    line.trim_fast().split(|c: char| !c.is_ascii_alphanumeric()).any(|tok| {
        if matches!(tok, "sp" | "wsp" | "fp" | "lr") {
            return true;
        }
        let mut chars = tok.chars();
        let Some(prefix) = chars.next() else { return false };
        let Ok(n) = chars.as_str().parse::<u8>() else { return false };
        match prefix {
            'x' | 'w' => (19..=30).contains(&n),
            'v' | 'q' | 'd' | 's' | 'h' | 'b' => (8..=15).contains(&n),
            _ => false,
        }
    })
}

fn shrink_wrap(lines: Vec<String>, kinds: Vec<LineKind>) -> (Vec<String>, Vec<LineKind>) {
    let n = lines.len();
    // Line index -> what goes before it (the new label and the prologue);
    // and the lines that go (the prologue's old place, fast epilogues).
    let mut insert: std::collections::HashMap<usize, Vec<String>> = std::collections::HashMap::new();
    let mut dropped: Vec<usize> = Vec::new();
    let mut retarget: Vec<(usize, String, String)> = Vec::new();
    let mut count = 0usize;
    for (start, end) in function_ranges(&lines, n) {
        if let Some((sites, prologue, drop)) = shrink_wrap_plan(&lines, &kinds, start, end) {
            let several = sites.len() > 1;
            let last = sites.len() - 1;
            for (i, (at, retargets)) in sites.into_iter().enumerate() {
                let label = format!(".Lsw_{count}");
                count += 1;
                let mut block = vec![format!("{label}:")];
                // Each site starts without the frame: the unwind state
                // before the first prologue, remembered there and restored
                // at the others.
                if i > 0 {
                    block.push("    .cfi_restore_state".to_string());
                }
                if several && i < last {
                    block.push("    .cfi_remember_state".to_string());
                }
                block.extend(prologue.iter().map(|&k| lines[k].clone()));
                insert.insert(at, block);
                retarget.extend(retargets.into_iter().map(|(k, old)| (k, old, label.clone())));
            }
            dropped.extend(prologue);
            dropped.extend(drop);
        }
    }
    if insert.is_empty() {
        return (lines, kinds);
    }
    let (mut lines, mut kinds) = (lines, kinds);
    for k in dropped {
        kinds[k] = LineKind::Nop;
    }
    for (k, old, new) in retarget {
        lines[k] = replace_label_operand(&lines[k], &old, &new);
        kinds[k] = classify_line(&lines[k]);
    }
    let mut out_lines = Vec::with_capacity(n + insert.values().map(Vec::len).sum::<usize>());
    let mut out_kinds = Vec::with_capacity(out_lines.capacity());
    for (i, (line, kind)) in lines.into_iter().zip(kinds).enumerate() {
        if let Some(block) = insert.remove(&i) {
            for l in block {
                out_kinds.push(classify_line(&l));
                out_lines.push(l);
            }
        }
        out_lines.push(line);
        out_kinds.push(kind);
    }
    (out_lines, out_kinds)
}

/// `line` with its branch target `old` (the last operand) replaced by `new`.
fn replace_label_operand(line: &str, old: &str, new: &str) -> String {
    match line.rfind(old) {
        Some(p) if line[p + old.len()..].trim_fast().is_empty() => format!("{}{}", &line[..p], new),
        _ => line.to_string(),
    }
}

/// For one function: where the prologue goes, with the fast blocks'
/// branches there (line, label) -- the first block that needs the frame,
/// and blocks after it the fast blocks branch to that are not fallen into
/// (shrink_split's blocks on the edges into the slow region's other
/// entries) --, the prologue's lines, and the epilogue lines the fast
/// blocks drop.
#[allow(clippy::type_complexity)]
fn shrink_wrap_plan(lines: &[String], kinds: &[LineKind], start: usize, end: usize)
                    -> Option<(Vec<(usize, Vec<(usize, String)>)>, Vec<usize>, Vec<usize>)> {
    let live: Vec<usize> = (start..end).filter(|&k| kinds[k] != LineKind::Nop).collect();
    // Header: the function's label and directives, then the prologue.
    let mut i = 0;
    while i < live.len() {
        let k = live[i];
        let t = lines[k].trim_fast();
        if (kinds[k] == LineKind::Label && !t.starts_with(".L")) || t == ".cfi_startproc" || t.starts_with(".loc ")
            || t.starts_with(".globl") || t.starts_with(".p2align") || t.starts_with(".type") {
            i += 1;
            continue;
        }
        break;
    }
    let first = *live.get(i)?;
    let size: i64 = lines[first].trim_fast().strip_prefix("stp x29, x30, [sp, #-")?.strip_suffix("]!")?.parse().ok()?;
    let callee_saved_store = |t: &str| {
        let Some((m, ops)) = split_insn(t) else { return false };
        if !matches!(m, "stp" | "str") || !ops.contains("[sp, #") || ops.contains("]!") || !ops.ends_with(']') {
            return false;
        }
        let regs: Vec<&str> = ops.split(", [").next().unwrap_or("").split(", ").collect();
        regs.iter().all(|r| needs_frame(r, LineKind::Other) && !matches!(*r, "sp" | "x29" | "x30"))
    };
    let mut prologue = vec![first];
    i += 1;
    while i < live.len() {
        let k = live[i];
        let t = lines[k].trim_fast();
        let ok = t.starts_with(".cfi_def_cfa_offset") || t.starts_with(".cfi_offset") || t.starts_with(".cfi_def_cfa_register")
            || t == "mov x29, sp" || callee_saved_store(t)
            || (t.starts_with("sub sp, sp, #") && !t[13..].contains(','));
        if !ok {
            break;
        }
        prologue.push(k);
        i += 1;
    }
    if !prologue.iter().any(|&k| lines[k].trim_fast() == "mov x29, sp") {
        return None;
    }
    let pop = format!("ldp x29, x30, [sp], #{size}");
    // The body's blocks.
    let mut blocks: Vec<WrapBlock> = Vec::new();
    let mut cur = WrapBlock { lines: Vec::new(), label: None, targets: Vec::new(), falls_through: true, epilogue: Vec::new() };
    let mut open = false;
    for &k in &live[i..] {
        let t = lines[k].trim_fast();
        if t == ".cfi_endproc" || t.starts_with(".size") {
            continue;
        }
        if kinds[k] == LineKind::Label {
            if open || !cur.lines.is_empty() {
                blocks.push(std::mem::replace(&mut cur,
                    WrapBlock { lines: Vec::new(), label: None, targets: Vec::new(), falls_through: true, epilogue: Vec::new() }));
            }
            cur.label = Some(label_name(&lines[k])?.to_string());
            open = true;
            continue;
        }
        cur.lines.push(k);
        open = true;
        let terminates = match kinds[k] {
            LineKind::CondBranch | LineKind::CmpBranch => {
                cur.targets.push(last_operand(split_insn(t)?.1).to_string());
                false
            }
            LineKind::Branch => {
                let (m, target) = split_insn(t)?;
                if m != "b" {
                    return None; // br: a jump table or computed goto
                }
                if target.starts_with(".L") {
                    cur.targets.push(target.to_string());
                } else {
                    cur.epilogue = epilogue_before(lines, &cur.lines, &pop)?;
                }
                true
            }
            LineKind::Ret => {
                cur.epilogue = epilogue_before(lines, &cur.lines, &pop)?;
                true
            }
            _ => false,
        };
        if terminates {
            cur.falls_through = false;
            blocks.push(std::mem::replace(&mut cur,
                WrapBlock { lines: Vec::new(), label: None, targets: Vec::new(), falls_through: true, epilogue: Vec::new() }));
            open = false;
        }
    }
    if open {
        blocks.push(cur);
    }
    if blocks.is_empty() {
        return None;
    }
    let by_label: std::collections::HashMap<&str, usize> = blocks.iter().enumerate()
        .filter_map(|(b, blk)| blk.label.as_deref().map(|l| (l, b))).collect();
    let needs: Vec<bool> = blocks.iter().map(|blk| {
        blk.lines.iter().any(|&k| !blk.epilogue.contains(&k)
            && (lines[k].trim_fast().starts_with(".cfi_") || (!lines[k].trim_fast().starts_with('.') && needs_frame(&lines[k], kinds[k]))))
    }).collect();
    // The fast blocks: the longest run of blocks from the entry that need no
    // frame, branch only among themselves or to the block after them (where
    // the prologue goes), and of which one leaves the function.
    let succ = |b: usize| -> Option<Vec<usize>> {
        let mut s: Vec<usize> = blocks[b].targets.iter().map(|t| by_label.get(t.as_str()).copied()).collect::<Option<_>>()?;
        if blocks[b].falls_through {
            s.push(b + 1);
        }
        Some(s)
    };
    // A later block the fast blocks may enter too, with its own copy of the
    // prologue: one not fallen into, with a label.
    let other_entry = |x: usize| x < blocks.len() && !blocks[x - 1].falls_through && blocks[x].label.is_some();
    let free = needs.iter().take_while(|&&n| !n).count();
    let t = (1..=free.min(blocks.len() - 1)).rev().find(|&t| {
        let mut sites: Vec<usize> = (0..t).filter_map(succ).flatten().filter(|&x| x > t).collect();
        sites.sort_unstable();
        sites.dedup();
        blocks[..t].iter().any(|blk| !blk.epilogue.is_empty())
            && (0..t).all(|b| succ(b).is_some_and(|s| s.iter().all(|&x| x <= t || other_entry(x))))
            && sites.len() < MAX_WRAP_SITES
            // Nothing after them enters the fast blocks, whose returns lose
            // their epilogues.
            && (t..blocks.len()).all(|b| succ(b).is_some_and(|s| s.iter().all(|&x| x >= t)))
    })?;
    let mut entries: Vec<usize> = (0..t).filter_map(succ).flatten().filter(|&x| x > t).collect();
    entries.sort_unstable();
    entries.dedup();
    let mut sites = Vec::new();
    for x in std::iter::once(t).chain(entries) {
        let label = blocks[x].label.clone();
        let mut retargets = Vec::new();
        for blk in &blocks[..t] {
            for &k in &blk.lines {
                if matches!(kinds[k], LineKind::CondBranch | LineKind::CmpBranch | LineKind::Branch)
                    && label.as_deref().is_some_and(|l| last_operand(split_insn(&lines[k]).map_or("", |s| s.1)) == l) {
                    retargets.push((k, label.clone().unwrap()));
                }
            }
        }
        // The prologue goes before the block's label (or first line).
        let at = match &label {
            Some(l) => *live.iter().find(|&&k| kinds[k] == LineKind::Label && label_name(&lines[k]) == Some(l.as_str()))?,
            None => *blocks[x].lines.first()?,
        };
        sites.push((at, retargets));
    }
    let drop: Vec<usize> = blocks[..t].iter().flat_map(|blk| blk.epilogue.iter().copied()).collect();
    Some((sites, prologue, drop))
}

/// Most places a moved prologue is copied to.
const MAX_WRAP_SITES: usize = 4;

/// The epilogue right before a block's last line (its `ret` or tail call):
/// callee-saved restores and the frame record's pop, which must be there.
fn epilogue_before(lines: &[String], block: &[usize], pop: &str) -> Option<Vec<usize>> {
    let mut epilogue = Vec::new();
    let mut saw_pop = false;
    for &k in block[..block.len() - 1].iter().rev() {
        let t = lines[k].trim_fast();
        let restore = split_insn(t).is_some_and(|(m, ops)| {
            matches!(m, "ldp" | "ldr") && ops.contains("[sp, #") && ops.ends_with(']')
                && ops.split(", [").next().unwrap_or("").split(", ")
                    .all(|r| needs_frame(r, LineKind::Other) && !matches!(r, "sp" | "x29" | "x30"))
        });
        if t == pop && !saw_pop {
            saw_pop = true;
        } else if !(saw_pop && restore) {
            break;
        }
        epilogue.push(k);
    }
    saw_pop.then_some(epilogue)
}

// ── Leaf frame omission ──────────────────────────────────────────────────────
//
// A function that calls nothing and, after the other passes, never touches
// the stack, fp, or lr does not need its frame record (nor the stack slots
// that come with it in a frame of N > 16 bytes):
//   stp x29, x30, [sp, #-N]!; mov x29, sp; ...; ldp x29, x30, [sp], #N; ret
// Dropping it (and its CFI) leaves the default CFA of sp with the return
// address in x30, which is what clang emits for such leaves.

fn omit_leaf_frames(lines: &[String], kinds: &mut [LineKind], n: usize) {
    let mut i = 0;
    while i < n {
        if !is_function_start(&lines[i]) {
            i += 1;
            continue;
        }
        let start = i + 1;
        let mut end = start;
        while end < n && !lines[end].trim_fast().starts_with(".size ") && !is_function_start(&lines[end]) {
            end += 1;
        }
        omit_leaf_frame_in(lines, kinds, start, end);
        i = end;
    }
}

fn omit_leaf_frame_in(lines: &[String], kinds: &mut [LineKind], start: usize, end: usize) {
    // The frame record may sit in a larger frame (stack slots that nothing
    // uses any more): stp x29, x30, [sp, #-N]! ... ldp x29, x30, [sp], #N.
    let mut size = 0;
    let mut frame_cfi: Vec<String> = Vec::new();
    let mut epilogue = String::new();
    let mut prologue: Vec<usize> = Vec::new();
    let mut epilogues: Vec<usize> = Vec::new();
    let mut saw_stp = false;
    let mut saw_mov_fp = false;
    for k in start..end {
        if kinds[k] == LineKind::Nop {
            continue;
        }
        let t = lines[k].trim_fast();
        if !saw_stp {
            // Everything before the frame setup must be the label/directives.
            if let Some(n) = t.strip_prefix("stp x29, x30, [sp, #-").and_then(|r| r.strip_suffix("]!")) {
                let Ok(n) = n.parse::<i64>() else { return };
                size = n;
                frame_cfi = vec![format!(".cfi_def_cfa_offset {n}"), format!(".cfi_offset x29, -{n}"),
                                 format!(".cfi_offset x30, -{}", n - 8), ".cfi_def_cfa_register x29".to_string()];
                epilogue = format!("ldp x29, x30, [sp], #{n}");
                saw_stp = true;
                prologue.push(k);
                continue;
            }
            if kinds[k] == LineKind::Label || t == ".cfi_startproc" || t.starts_with(".loc ") {
                continue;
            }
            return;
        }
        if !saw_mov_fp {
            if frame_cfi.iter().any(|c| c == t) {
                prologue.push(k);
                continue;
            }
            if t == "mov x29, sp" {
                saw_mov_fp = true;
                prologue.push(k);
                continue;
            }
            return;
        }
        if t == ".cfi_def_cfa_register x29" && prologue.len() < 6 {
            prologue.push(k);
            continue;
        }
        if t == epilogue {
            epilogues.push(k);
            continue;
        }
        if kinds[k] == LineKind::Call || (t.starts_with(".cfi_") && t != ".cfi_endproc") {
            return;
        }
        let touches_frame = t.split(|c: char| !c.is_ascii_alphanumeric())
            .any(|tok| matches!(tok, "sp" | "wsp" | "x29" | "w29" | "x30" | "w30" | "fp" | "lr"));
        if touches_frame {
            return;
        }
    }
    if !saw_mov_fp || epilogues.is_empty() || size < 16 {
        return;
    }
    for k in prologue.into_iter().chain(epilogues) {
        kinds[k] = LineKind::Nop;
    }
}

// ── Leaf frame records ───────────────────────────────────────────────────────
//
// A leaf that keeps its frame for callee-saved registers (or stack slots) but
// never reads fp or lr does not need the frame record in it:
//   stp x29, x30, [sp, #-N]!          stp x20, x21, [sp, #-(N-16)]!
//   mov x29, sp                       ...
//   stp x20, x21, [sp, #16]     =>    (every [sp, #k] becomes [sp, #k-16])
//   ...                               ldp x20, x21, [sp], #(N-16)
//   ldp x20, x21, [sp, #16]           ret
//   ldp x29, x30, [sp], #N
//   ret
// as clang emits. Two instructions fewer on each side when the first save
// sits right above the record; otherwise the record's stp and ldp become a
// sub and add of sp. The CFA is then sp + N - 16 with the return address in
// x30, which no instruction changes.

fn drop_leaf_frame_records(lines: &mut [String], kinds: &mut [LineKind], n: usize) {
    let mut i = 0;
    while i < n {
        if !is_function_start(&lines[i]) {
            i += 1;
            continue;
        }
        let start = i + 1;
        let mut end = start;
        while end < n && !lines[end].trim_fast().starts_with(".size ") && !is_function_start(&lines[end]) {
            end += 1;
        }
        drop_leaf_frame_record_in(lines, kinds, start, end);
        i = end;
    }
}

/// The k of each `[sp, #k]` in a line (None if sp appears any other way
/// than that or as `add xN, sp, #k`, given as the second element).
fn sp_offsets(t: &str) -> Option<(Vec<i64>, Option<i64>)> {
    let mentions = t.split(|c: char| !c.is_ascii_alphanumeric()).filter(|tok| *tok == "sp" || *tok == "wsp").count();
    if mentions == 0 {
        return Some((Vec::new(), None));
    }
    if let Some(rest) = t.strip_prefix("add ") {
        let parts: Vec<&str> = rest.split(", ").collect();
        if let [d, "sp", k] = parts[..] {
            if d.starts_with('x') && mentions == 1 {
                return Some((Vec::new(), Some(k.strip_prefix('#')?.parse().ok()?)));
            }
        }
        return None;
    }
    let mut offs = Vec::new();
    let mut rest = t;
    while let Some(p) = rest.find("[sp, #") {
        let after = &rest[p + 6..];
        let close = after.find(']')?;
        offs.push(after[..close].parse().ok()?);
        rest = &after[close..];
    }
    // Pre- and post-indexed forms move sp: not ours to rewrite.
    if offs.len() != mentions || t.contains("]!") || t.contains("], #") {
        return None;
    }
    Some((offs, None))
}

fn drop_leaf_frame_record_in(lines: &mut [String], kinds: &mut [LineKind], start: usize, end: usize) {
    let live = |k: usize, kinds: &[LineKind]| kinds[k] != LineKind::Nop;
    // Prologue: stp x29, x30, [sp, #-N]!; CFI; mov x29, sp; .cfi_def_cfa_register x29.
    let mut k = start;
    while k < end && (!live(k, kinds) || kinds[k] == LineKind::Label || lines[k].trim_fast() == ".cfi_startproc" || lines[k].trim_fast().starts_with(".loc ")) {
        k += 1;
    }
    if k >= end {
        return;
    }
    let Some(size) = lines[k].trim_fast().strip_prefix("stp x29, x30, [sp, #-").and_then(|r| r.strip_suffix("]!")).and_then(|s| s.parse::<i64>().ok()) else { return };
    if size < 32 || size % 16 != 0 {
        return;
    }
    let record = k;
    let cfi = [format!(".cfi_def_cfa_offset {size}"), format!(".cfi_offset x29, -{size}"),
               format!(".cfi_offset x30, -{}", size - 8), ".cfi_def_cfa_register x29".to_string()];
    let mut prologue = vec![record];
    k += 1;
    let mut saw_mov = false;
    while k < end {
        let t = lines[k].trim_fast();
        if !live(k, kinds) {
            k += 1;
            continue;
        }
        if cfi.iter().any(|c| c == t) {
            prologue.push(k);
        } else if t == "mov x29, sp" && !saw_mov {
            saw_mov = true;
            prologue.push(k);
        } else {
            break;
        }
        k += 1;
    }
    if !saw_mov {
        return;
    }
    let body_start = k;
    let epilogue = format!("ldp x29, x30, [sp], #{size}");
    let mut epilogues = Vec::new();
    let mut rewrites: Vec<(usize, String)> = Vec::new();
    for j in body_start..end {
        if !live(j, kinds) {
            continue;
        }
        let t = lines[j].trim_fast();
        if t == epilogue {
            epilogues.push(j);
            continue;
        }
        if kinds[j] == LineKind::Call || (t.starts_with(".cfi_") && t != ".cfi_endproc") {
            return;
        }
        if t.split(|c: char| !c.is_ascii_alphanumeric()).any(|tok| matches!(tok, "x29" | "w29" | "x30" | "w30" | "fp" | "lr")) {
            return;
        }
        let Some((offs, add)) = sp_offsets(t) else { return };
        if offs.iter().any(|&o| o < 16) || add.is_some_and(|o| o < 16) {
            return;
        }
        if let Some(o) = add {
            let d = t.strip_prefix("add ").unwrap().split(", ").next().unwrap();
            rewrites.push((j, format!("    add {d}, sp, #{}", o - 16)));
        } else if !offs.is_empty() {
            let mut s = t.to_string();
            for o in offs {
                s = s.replacen(&format!("[sp, #{o}]"), &format!("[sp, #\u{1}{}]", o - 16), 1);
            }
            rewrites.push((j, format!("    {}", s.replace('\u{1}', ""))));
        }
    }
    if epilogues.is_empty() {
        return;
    }
    let m = size - 16;
    // The first save, right after the record, merges with the sp update when
    // each epilogue restores it just before the record's ldp, nothing between
    // but other restores.
    let Some(save_at) = (body_start..end).find(|&j| live(j, kinds) && !lines[j].trim_fast().starts_with('.')) else { return };
    let first_save = lines[save_at].trim_fast().to_string();
    // A single register's post-index reaches 255, a pair's 504.
    let saved = ["stp ", "str "].iter().find_map(|mn| {
        let regs = first_save.strip_prefix(mn)?.strip_suffix(", [sp, #16]")?;
        (!regs.contains("sp") && (*mn == "stp " || m <= 255)).then(|| (mn.trim_fast().to_string(), regs.to_string()))
    });
    let restores: Option<Vec<usize>> = saved.as_ref().and_then(|(mn, regs)| {
        let restore = format!("{} {regs}, [sp, #16]", if mn == "stp" { "ldp" } else { "ldr" });
        epilogues.iter().map(|&e| {
            let mut j = e;
            while j > body_start {
                j -= 1;
                if !live(j, kinds) {
                    continue;
                }
                let t = lines[j].trim_fast();
                if t == restore {
                    return Some(j);
                }
                if !(t.starts_with("ldp x") || t.starts_with("ldr x") || t.starts_with("ldp d") || t.starts_with("ldr d")) || !t.contains("[sp, #") {
                    return None;
                }
            }
            None
        }).collect()
    });

    for (j, s) in rewrites {
        lines[j] = s;
    }
    for &p in &prologue {
        kinds[p] = LineKind::Nop;
    }
    match (saved, restores) {
        (Some((mn, regs)), Some(restores)) => {
            lines[save_at] = format!("    {mn} {regs}, [sp, #-{m}]!\n    .cfi_def_cfa_offset {m}");
            kinds[save_at] = LineKind::Other;
            let ld = if mn == "stp" { "ldp" } else { "ldr" };
            for (&e, &r) in epilogues.iter().zip(&restores) {
                kinds[r] = LineKind::Nop;
                lines[e] = format!("    {ld} {regs}, [sp], #{m}");
            }
        }
        _ => {
            lines[record] = format!("    sub sp, sp, #{m}\n    .cfi_def_cfa_offset {m}");
            kinds[record] = LineKind::Other;
            for &e in &epilogues {
                lines[e] = format!("    add sp, sp, #{m}");
            }
        }
    }
}

// ── Condition reuse for selects ──────────────────────────────────────────────
//
// A select on a compare result is emitted as
//   cmp ...; cset xC, cc; <setup>; cmp xC, #0; csel xD, xT, xF, ne
// When nothing in between sets the flags or writes C, the csel can use the
// original condition directly (`csel xD, xT, xF, cc`) and the second compare
// goes away; the cset is left for dead-write elimination.

/// Mnemonics that write the NZCV flags.
fn sets_flags(mnemonic: &str) -> bool {
    matches!(mnemonic, "cmp" | "cmn" | "tst" | "fcmp" | "fcmpe" | "ccmp" | "ccmn" | "fccmp"
        | "fccmpe" | "adds" | "subs" | "ands" | "bics" | "adcs" | "sbcs" | "negs" | "ngcs")
}

/// Mnemonics that read the NZCV flags (besides `b.cc`).
fn reads_flags(mnemonic: &str) -> bool {
    matches!(mnemonic, "csel" | "csinc" | "csinv" | "csneg" | "cset" | "csetm" | "cinc" | "cinv"
        | "cneg" | "fcsel" | "adc" | "adcs" | "sbc" | "sbcs" | "ngc" | "ngcs" | "ccmp" | "ccmn"
        | "fccmp" | "fccmpe")
}

/// Whether the flags are dead after line `start - 1`: overwritten, or the
/// block ends, before anything reads them. Codegen never keeps flags live
/// across labels, branches, or calls.
fn flags_dead_after(lines: &[String], kinds: &[LineKind], start: usize, n: usize) -> bool {
    for k in start..n {
        match kinds[k] {
            LineKind::Nop => continue,
            LineKind::Label | LineKind::Branch | LineKind::Ret | LineKind::Call => return true,
            LineKind::CondBranch => return false,
            _ => {}
        }
        let Some((m, _)) = split_insn(&lines[k]) else { return false };
        if reads_flags(m) {
            return false;
        }
        if sets_flags(m) {
            return true;
        }
        // (movk is a barrier for register tracking, as it also reads its
        // destination, and so are the register pairs of an epilogue, but
        // they leave the flags alone.)
        match classify_access(&lines[k], kinds[k]) {
            Access::Barrier if kinds[k] != LineKind::CmpBranch && !matches!(m, "movk" | "ldp" | "stp") => return false,
            _ => {}
        }
    }
    false
}

/// `cmp A; cset C, cc`, then code that sets and reads flags of its own,
/// then `cmp C, #0`: the compare and cset move down past that code, where
/// fuse_cset_into_csel can read the compare's flags directly. In
/// sqlite3VdbeExec: `cmp w13, w14; cset x14, gt; cmp w11, #0; csel x15,
/// xzr, x11, lt; cmp x14, #0; csel x14, x15, x13, ne`. The code passed over
/// may not write the compare's registers or C, read C, or read flags it did
/// not set.
fn sink_compare_past_selects(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        let Some(("cmp", ops)) = split_insn(&lines[i]) else { continue };
        let (creg, imm) = first_and_rest(ops);
        let Some(c) = gpr_operand(creg).filter(|&c| c <= 28) else { continue };
        if imm.trim_fast() != "#0" {
            continue;
        }
        // Back to the cset of C, over plain code.
        let mut k = i;
        let mut found = None;
        while k > 0 {
            k -= 1;
            if kinds[k] == LineKind::Nop {
                continue;
            }
            if !matches!(classify_access(&lines[k], kinds[k]), Access::Write { .. } | Access::ReadOnly) {
                break;
            }
            let Some((m, o)) = split_insn(&lines[k]) else { break };
            if m == "cset" && gpr_operand(first_and_rest(o).0) == Some(c) {
                found = Some(k);
                break;
            }
            if mentions_reg(&lines[k], c) {
                break;
            }
        }
        let Some(k) = found else { continue };
        // The compare right before it.
        let mut f = k;
        while f > 0 && kinds[f - 1] == LineKind::Nop {
            f -= 1;
        }
        if f == 0 {
            continue;
        }
        f -= 1;
        let Some(("cmp" | "cmn" | "tst", fops)) = split_insn(&lines[f]) else { continue };
        let f_regs = regs_in(fops) | (1 << c);
        // What lies between sets its own flags before reading any, and
        // leaves the compare's registers and C alone.
        let mut own_flags = false;
        let mut ok = true;
        for b in k + 1..i {
            if kinds[b] == LineKind::Nop {
                continue;
            }
            let Some((m, o)) = split_insn(&lines[b]) else { ok = false; break };
            if reads_flags(m) && !own_flags {
                ok = false;
                break;
            }
            own_flags |= sets_flags(m);
            let writes = match classify_access(&lines[b], kinds[b]) {
                Access::Write { .. } if !m.starts_with("st") => regs_in(first_and_rest(o).0),
                Access::ReadOnly => 0,
                _ => {
                    ok = false;
                    break;
                }
            };
            if writes & f_regs != 0 || mentions_reg(&lines[b], c) {
                ok = false;
                break;
            }
        }
        if !ok || !own_flags {
            continue;
        }
        lines[f..i].rotate_left(k + 1 - f);
        kinds[f..i].rotate_left(k + 1 - f);
        changed = true;
    }
    changed
}

fn fuse_cset_into_csel(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    for i in 0..n {
        // `cmp xC, #0` / `cmp wC, #0` (not one already fused: its text
        // stays, and its select now has the condition it was fused into)
        if kinds[i] == LineKind::Nop {
            continue;
        }
        let Some(("cmp", ops)) = split_insn(&lines[i]) else { continue };
        let (creg, imm) = first_and_rest(ops);
        if imm.trim_fast() != "#0" {
            continue;
        }
        let Some(c) = gpr_operand(creg) else { continue };
        // Next instruction: `csel xD, xT, xF, ne|eq`.
        let mut j = i + 1;
        while j < n && kinds[j] == LineKind::Nop {
            j += 1;
        }
        if j >= n {
            continue;
        }
        let Some(("csel", sel_ops)) = split_insn(&lines[j]) else { continue };
        let sel_cc = last_operand(sel_ops);
        if sel_cc != "ne" && sel_cc != "eq" {
            continue;
        }
        // Walk back to the cset that defined C, through flag-preserving code.
        let mut k = i;
        let mut cc = None;
        while k > 0 {
            k -= 1;
            if kinds[k] == LineKind::Nop {
                continue;
            }
            let access = classify_access(&lines[k], kinds[k]);
            if access == Access::Transparent {
                continue;
            }
            let Some((m, o)) = split_insn(&lines[k]) else { break };
            if m == "cset" {
                let (d, rest) = first_and_rest(o);
                if gpr_operand(d) == Some(c) {
                    cc = Some(rest.trim_fast().to_string());
                }
                break;
            }
            let writes_c = matches!(access, Access::Write { .. }) && gpr_operand(first_and_rest(o).0) == Some(c);
            if access == Access::Barrier || sets_flags(m) || writes_c {
                break;
            }
        }
        let Some(cc) = cc else { continue };
        if !flags_dead_after(lines, kinds, j + 1, n) {
            continue;
        }
        let new_cc = if sel_cc == "ne" { Some(cc.as_str()) } else { invert_condition(&cc) };
        let Some(new_cc) = new_cc else { continue };
        let prefix = &sel_ops[..sel_ops.len() - sel_cc.len()];
        lines[j] = format!("    csel {}{}", prefix, new_cc);
        kinds[j] = classify_line(&lines[j]);
        kinds[i] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// `mov T, #2^k - 1; cmp A, T; b.hi|b.ls L` (an unsigned bound too wide for
/// a compare's immediate), T dead after the compare and the flags after the
/// branch: `lsr T, A, #k; cbnz|cbz T, L`, the bound being "no bit from k up"
/// (lz_compress's `i - cand <= 65535`).
fn fold_low_mask_bound_into_shift(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let mut live: Option<Vec<RegSet>> = None;
    let next = |kinds: &[LineKind], mut j: usize| {
        while j < n && kinds[j] == LineKind::Nop {
            j += 1;
        }
        j
    };
    for i in 0..n {
        let Some(("mov", ops)) = split_insn(&lines[i]) else { continue };
        let (t, imm) = first_and_rest(ops);
        let Some(v) = parse_imm(imm.trim_fast()) else { continue };
        let k = (v + 1).trailing_zeros();
        if v < 4096 || v.wrapping_add(1) & v != 0 || k >= 64 {
            continue;
        }
        let Some(tn) = gpr_operand(t) else { continue };
        let c = next(kinds, i + 1);
        let b = next(kinds, c + 1);
        if b >= n {
            continue;
        }
        let Some(("cmp", cops)) = split_insn(&lines[c]) else { continue };
        let (a, rhs) = first_and_rest(cops);
        let Some(an) = gpr_operand(a) else { continue };
        if gpr_operand(rhs.trim_fast()) != Some(tn) || an == tn || a.starts_with('w') != t.starts_with('w')
            || (t.starts_with('w') && k >= 32) {
            continue;
        }
        let Some((bm, bops)) = split_insn(&lines[b]) else { continue };
        let op = match bm {
            "b.hi" => "cbnz",
            "b.ls" => "cbz",
            _ => continue,
        };
        let l = live.get_or_insert_with(|| live_out_all(lines, kinds, n));
        if l[c] & (1 << tn) != 0 || !flags_dead_after(lines, kinds, b + 1, n) {
            continue;
        }
        live = None;
        let (shift, branch) = (format!("    lsr {}, {}, #{}", t, a, k), format!("    {} {}, {}", op, t, bops.trim_fast()));
        lines[i] = shift;
        lines[b] = branch;
        kinds[i] = classify_line(&lines[i]);
        kinds[b] = classify_line(&lines[b]);
        kinds[c] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// `cmp Z, B; b.hs|b.lo L` where Z was just set to zero (`mov Z, #0`, a
/// loop counter before a rotated loop's first test), the flags dead after
/// the branch: `0 >= B` unsigned is `B == 0`, so `cbz|cbnz B, L`
/// (lz_compress's match length `while (l < max ...)`, 27M runs).
fn fold_zero_compare_into_cbz(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    for c in 0..n {
        let Some(("cmp", ops)) = split_insn(&lines[c]) else { continue };
        let (z, b) = first_and_rest(ops);
        let b = b.trim_fast();
        let (Some(zn), Some(bn)) = (gpr_operand(z), gpr_operand(b)) else { continue };
        if zn == bn || z.starts_with('w') != b.starts_with('w') {
            continue;
        }
        // Z's last write, a few straight-line lines back, is `mov Z, #0`.
        let mut k = c;
        let mut zero = false;
        let mut seen = 0;
        while k > 0 && seen < 6 {
            k -= 1;
            if kinds[k] == LineKind::Nop {
                continue;
            }
            seen += 1;
            if matches!(kinds[k], LineKind::Label | LineKind::Call) {
                break;
            }
            let info = line_info(&lines[k], kinds[k], &|_| None);
            if !matches!(info.flow, Flow::Next) || info.uses == ALL_REGS {
                break;
            }
            if info.defs & (1 << zn) != 0 {
                zero = split_insn(&lines[k]).is_some_and(|(m, o)| {
                    let (d, v) = first_and_rest(o);
                    m == "mov" && gpr_operand(d) == Some(zn) && v.trim_fast() == "#0"
                });
                break;
            }
        }
        if !zero {
            continue;
        }
        let mut j = c + 1;
        while j < n && kinds[j] == LineKind::Nop {
            j += 1;
        }
        if j >= n {
            continue;
        }
        let Some((bm, bops)) = split_insn(&lines[j]) else { continue };
        let op = match bm {
            "b.hs" | "b.cs" => "cbz",
            "b.lo" | "b.cc" => "cbnz",
            _ => continue,
        };
        if !flags_dead_after(lines, kinds, j + 1, n) {
            continue;
        }
        let branch = format!("    {} {}, {}", op, b, bops.trim_fast());
        lines[j] = branch;
        kinds[j] = classify_line(&lines[j]);
        kinds[c] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// `cset C, cc`, then straight-line code that neither sets the flags nor
/// writes C, then `cbnz|cbz C, L`: the branch tests the flags instead,
/// `b.cc L` (the inverse for cbz), and the cset goes when nothing else
/// reads C. Codegen fuses a compare into its branch only when they are
/// adjacent; sqlite3VdbeExec's `cmp x0, x9; cset x6, lo; ldr x9, [sp, ...];
/// add x5, x9, #4; cbnz w6, L` (a phi copy scheduled in between) ran the
/// cset 14M times.
fn fuse_cset_into_branch(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    for i in 0..n {
        if kinds[i] != LineKind::CmpBranch {
            continue;
        }
        let Some((m @ ("cbz" | "cbnz"), ops)) = split_insn(&lines[i]) else { continue };
        let (reg, target) = first_and_rest(ops);
        let Some(c) = gpr_operand(reg) else { continue };
        let mut k = i;
        let mut cc = None;
        while k > 0 {
            k -= 1;
            match kinds[k] {
                LineKind::Nop => continue,
                LineKind::Label | LineKind::Branch | LineKind::CondBranch | LineKind::CmpBranch
                | LineKind::Call | LineKind::Ret => break,
                _ => {}
            }
            let access = classify_access(&lines[k], kinds[k]);
            if access == Access::Transparent {
                continue;
            }
            let Some((mk, o)) = split_insn(&lines[k]) else { break };
            if mk == "cset" {
                let (d, rest) = first_and_rest(o);
                if gpr_operand(d) == Some(c) {
                    cc = Some(rest.trim_fast().to_string());
                }
                break;
            }
            let writes_c = line_info(&lines[k], kinds[k], &|_| None).defs & (1 << c) != 0;
            if access == Access::Barrier || sets_flags(mk) || writes_c {
                break;
            }
        }
        let Some(cc) = cc else { continue };
        let new_cc = if m == "cbnz" { Some(cc.as_str()) } else { invert_condition(&cc) };
        let Some(new_cc) = new_cc else { continue };
        lines[i] = format!("    b.{} {}", new_cc, target.trim_fast());
        kinds[i] = classify_line(&lines[i]);
        changed = true;
    }
    changed
}

// ── 32-bit copies and shifted operands ───────────────────────────────────────
//
// `sxtw xA, wB` and `mov wA, wB` leave wA equal to wB. Later 32-bit reads of
// wA can read wB instead (making the copy dead), and `sxtw xA, wA` itself is
// a no-op for code that only reads wA. A shift feeding a single ALU op folds
// into the op's shifted-register operand.

/// Whether `ops` (operand text) reads register `r` in its 64-bit form.
fn reads_x_form(ops: &str, r: u8) -> bool {
    ops.split(|c: char| !c.is_ascii_alphanumeric())
        .any(|tok| tok.starts_with('x') && gpr_operand(tok) == Some(r))
}

/// The register ids a line reads (`srcs`) and writes (`dest`), split like
/// classify_access; None for lines that are not plain Write/ReadOnly.
fn split_rw(line: &str, kind: LineKind) -> Option<(Option<String>, String, String)> {
    let access = classify_access(line, kind);
    let (mnemonic, ops) = split_insn(line)?;
    match access {
        Access::Write { .. } => {
            let (d, s) = first_and_rest(ops);
            Some((Some(d.to_string()), s.to_string(), mnemonic.to_string()))
        }
        Access::ReadOnly => Some((None, ops.to_string(), mnemonic.to_string())),
        _ => None,
    }
}

fn propagate_w_copies(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    for i in 0..n {
        let (a, b) = match kinds[i] {
            LineKind::Sxtw { dst, src } => (dst, src),
            LineKind::Move { dst, src, is_32bit: true } => (dst, src),
            _ => continue,
        };
        if a > 28 || b > 28 || a == b {
            continue;
        }
        let (a_w, b_w) = (wreg_name(a), wreg_name(b));
        for k in i + 1..n {
            if kinds[k] == LineKind::Nop {
                continue;
            }
            if kinds[k] == LineKind::CmpBranch {
                if let Some((m @ ("cbz" | "cbnz"), ops)) = split_insn(&lines[k]) {
                    let (reg, target) = first_and_rest(ops);
                    if reg == a_w {
                        lines[k] = format!("    {} {},{}", m, b_w, target);
                        changed = true;
                    }
                }
                break;
            }
            if access_is_transparent(&lines[k], kinds[k]) {
                continue;
            }
            let Some((dest, srcs, mnemonic)) = split_rw(&lines[k], kinds[k]) else { break };
            // A 64-bit read of A needs A itself (and stops the propagation).
            if reads_x_form(&srcs, a) {
                break;
            }
            let new_srcs = replace_whole_word(&srcs, a_w, b_w);
            if new_srcs != srcs {
                lines[k] = match &dest {
                    Some(d) => format!("    {} {},{}", mnemonic, d, new_srcs),
                    None => format!("    {} {}", mnemonic, new_srcs),
                };
                kinds[k] = classify_line(&lines[k]);
                changed = true;
            }
            if let Some(d) = dest {
                if matches!(gpr_operand(&d), Some(r) if r == a || r == b) {
                    break;
                }
            }
        }
    }
    changed
}

fn access_is_transparent(line: &str, kind: LineKind) -> bool {
    classify_access(line, kind) == Access::Transparent
}

/// `sxtw xA, wA` / `mov wA, wA` where A is only read as wA until it is
/// redefined in the same block: the upper half never matters.
fn eliminate_low_half_only_extends(lines: &[String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    for i in 0..n {
        let a = match kinds[i] {
            LineKind::Sxtw { dst, src } if dst == src => dst,
            LineKind::Move { dst, src, is_32bit: true } if dst == src => dst,
            _ => continue,
        };
        if a > 28 {
            continue;
        }
        let mut safe = false;
        for k in i + 1..n {
            if kinds[k] == LineKind::Nop {
                continue;
            }
            if access_is_transparent(&lines[k], kinds[k]) {
                continue;
            }
            let Some((dest, srcs, mnemonic)) = split_rw(&lines[k], kinds[k]) else { break };
            // A register shift amount uses only its low 6 bits.
            let srcs = match (mnemonic.as_str(), srcs.rsplit_once(',')) {
                ("lsl" | "lsr" | "asr" | "ror", Some((value, amount))) if gpr_operand(amount.trim_fast()).is_some() =>
                    value.to_string(),
                _ => srcs,
            };
            if reads_x_form(&srcs, a) {
                break;
            }
            if dest.as_deref().and_then(gpr_operand) == Some(a) {
                safe = true;
                break;
            }
        }
        if safe {
            kinds[i] = LineKind::Nop;
            changed = true;
        }
    }
    changed
}

/// `lsl/lsr/asr T, S, #k` immediately followed by `add|sub|orr|and|eor D, X, T`
/// (T dead afterwards, same width) becomes `op D, X, S, <shift> #k`; so does
/// `add T, S, S` as `lsl #1` (deflate's `head + ins_h`, a halfword table
/// entry read and then written through the sum).
fn fold_shift_into_operand(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    // Rewrites here only remove reads of dead registers, so liveness computed
    // up front stays a safe over-approximation.
    let live = live_out_all(lines, kinds, n);
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        let Some((mn, ops)) = split_insn(&lines[i]) else { continue };
        let parts: Vec<&str> = ops.split(',').map(str::trim).collect();
        if parts.len() != 3 {
            continue;
        }
        let (shift, amount) = match mn {
            "lsl" | "lsr" | "asr" if parts[2].starts_with('#') => (mn, parts[2]),
            "add" if parts[1] == parts[2] => ("lsl", "#1"),
            _ => continue,
        };
        let (t_name, s_name) = (parts[0], parts[1]);
        let (Some(t), Some(s)) = (gpr_operand(t_name), gpr_operand(s_name)) else { continue };
        // The user may come a few lines later, past straight-line code that
        // neither reads T nor writes T or S.
        let mut j = i + 1;
        let mut skipped = 0;
        while j < n {
            if kinds[j] == LineKind::Nop {
                j += 1;
                continue;
            }
            if split_insn(&lines[j]).is_some_and(|(m, o)| matches!(m, "add" | "sub" | "orr" | "and" | "eor")
                                                       && o.split(',').any(|r| r.trim_fast() == t_name)) {
                break;
            }
            let info = line_info(&lines[j], kinds[j], &|_| None);
            if skipped == 4 || !matches!(info.flow, Flow::Next) || matches!(kinds[j], LineKind::Label | LineKind::Call)
                || info.uses & (1 << t) != 0 || info.defs & ((1 << t) | (1 << s)) != 0 {
                j = n;
                break;
            }
            skipped += 1;
            j += 1;
        }
        if j >= n {
            continue;
        }
        let Some((op @ ("add" | "sub" | "orr" | "and" | "eor"), op_ops)) = split_insn(&lines[j]) else { continue };
        let p: Vec<&str> = op_ops.split(',').map(str::trim).collect();
        if p.len() != 3 || p.iter().any(|r| gpr_operand(r).is_none() || r.starts_with('x') != t_name.starts_with('x')) {
            continue;
        }
        // The shifted operand must be the second source; swap for commutative ops.
        let x = if p[2] == t_name && p[1] != t_name {
            p[1]
        } else if p[1] == t_name && p[2] != t_name && op != "sub" {
            p[2]
        } else {
            continue;
        };
        let d = gpr_operand(p[0]).unwrap_or(255);
        if d != t && live[j] & (1 << t) != 0 {
            continue;
        }
        let new_line = format!("    {} {}, {}, {}, {} {}", op, p[0], x, s_name, shift, amount);
        lines[j] = new_line;
        kinds[j] = classify_line(&lines[j]);
        kinds[i] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// `adrp xT, sym; add xT, xT, :lo12:sym; add xD, xT, #K` (T dead afterwards
/// unless it is D) becomes `adrp xD, sym+K; add xD, xD, :lo12:sym+K`: the
/// constant offset of a GEP from a global goes into the relocation addend.
fn fold_offset_into_global_addr(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    // Rewrites here only remove writes of dead registers, so liveness computed
    // up front stays a safe over-approximation.
    let live = live_out_all(lines, kinds, n);
    let next = |kinds: &[LineKind], mut j: usize| {
        j += 1;
        while j < n && kinds[j] == LineKind::Nop {
            j += 1;
        }
        j
    };
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        let Some(("adrp", ops)) = split_insn(&lines[i]) else { continue };
        let (t_name, sym) = first_and_rest(ops);
        let (t_name, sym) = (t_name.to_string(), sym.trim_fast().to_string());
        let Some(t) = gpr_operand(&t_name) else { continue };
        let plain_symbol = !sym.is_empty() && regs_in(&sym) == 0
            && sym.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '$'));
        if !t_name.starts_with('x') || !plain_symbol {
            continue;
        }
        let j = next(kinds, i);
        let k = next(kinds, j);
        if k >= n {
            continue;
        }
        let lo12 = format!(":lo12:{}", sym);
        let Some(("add", add_ops)) = split_insn(&lines[j]) else { continue };
        let p: Vec<&str> = add_ops.split(',').map(str::trim).collect();
        if p.len() != 3 || p[0] != t_name || p[1] != t_name || p[2] != lo12 {
            continue;
        }
        let Some(("add", off_ops)) = split_insn(&lines[k]) else { continue };
        let q: Vec<&str> = off_ops.split(',').map(str::trim).collect();
        if q.len() != 3 || q[1] != t_name || !q[0].starts_with('x') {
            continue;
        }
        let Some(d) = gpr_operand(q[0]) else { continue };
        let Some(offset) = q[2].strip_prefix('#').and_then(|v| v.parse::<u32>().ok()) else { continue };
        if offset == 0 || offset > 4095 || (d != t && live[k] & (1 << t) != 0) {
            continue;
        }
        let dst = q[0].to_string();
        lines[i] = format!("    adrp {}, {}+{}", dst, sym, offset);
        lines[j] = format!("    add {}, {}, :lo12:{}+{}", dst, dst, sym, offset);
        kinds[i] = classify_line(&lines[i]);
        kinds[j] = classify_line(&lines[j]);
        kinds[k] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// `add xA, xB, xI[, lsl #k]` immediately followed by a load/store through
/// `[xA]` (A dead afterwards, k the access size's log2 or 0) becomes the
/// register-offset form `[xB, xI, lsl #k]`; `add xA, xB, wI, sxtw[ #k]`
/// (uxtw too) becomes `[xB, wI, sxtw[ #k]]`.
fn fold_index_into_mem(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let live = live_out_all(lines, kinds, n);
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        let Some(("add", ops)) = split_insn(&lines[i]) else { continue };
        let p: Vec<&str> = ops.split(',').map(str::trim).collect();
        // The index's extension ("lsl", "sxtw" or "uxtw") and shift.
        let (ext, shift) = match p.len() {
            3 => ("lsl", 0),
            4 => match p[3].split_once(" #").map_or((p[3], Some(0)), |(e, k)| (e, k.parse::<u32>().ok())) {
                (e @ ("lsl" | "sxtw" | "uxtw"), Some(k)) => (e, k),
                _ => continue,
            },
            _ => continue,
        };
        let index_width = if ext == "lsl" { 'x' } else { 'w' };
        if !p[..2].iter().all(|r| r.starts_with('x') && gpr_operand(r).is_some())
            || !p[2].starts_with(index_width) || gpr_operand(p[2]).is_none() {
            continue;
        }
        let a = gpr_operand(p[0]).unwrap_or(255);
        // The access may come a few lines later, past straight-line code that
        // neither reads A nor writes A or the registers it was computed from.
        let written = (1 << a) | p[1..3].iter().filter_map(|r| gpr_operand(r)).fold(0, |m, r| m | (1 << r));
        let mut j = i + 1;
        let mut skipped = 0;
        while j < n {
            if kinds[j] == LineKind::Nop {
                j += 1;
                continue;
            }
            if split_insn(&lines[j]).is_some_and(|(_, o)| first_and_rest(o).1.trim_fast() == format!("[{}]", p[0])) {
                break;
            }
            let info = line_info(&lines[j], kinds[j], &|_| None);
            if skipped == 6 || !matches!(info.flow, Flow::Next) || matches!(kinds[j], LineKind::Label | LineKind::Call)
                || info.uses & (1 << a) != 0 || info.defs & written != 0 {
                j = n;
                break;
            }
            skipped += 1;
            j += 1;
        }
        if j >= n {
            continue;
        }
        let Some((m, mops)) = split_insn(&lines[j]) else { continue };
        let (reg, addr) = first_and_rest(mops);
        if addr.trim_fast() != format!("[{}]", p[0]) {
            continue;
        }
        let is_load = m.starts_with("ld");
        let size = match (m, reg.chars().next()) {
            ("ldrb" | "ldrsb" | "strb", _) => 1,
            ("ldrh" | "ldrsh" | "strh", _) => 2,
            ("ldrsw", _) => 4,
            ("ldr" | "str", Some('x' | 'd')) => 8,
            ("ldr" | "str", Some('w' | 's')) => 4,
            ("ldr" | "str", Some('q')) => 16,
            _ => continue,
        };
        if shift != 0 && 1u32 << shift != size {
            continue;
        }
        let value_reg = gpr_operand(reg);
        // A store must not store A itself; A must be dead unless a load overwrites it.
        if !is_load && value_reg == Some(a) {
            continue;
        }
        if !(is_load && value_reg == Some(a)) && live[j] & (1 << a) != 0 {
            continue;
        }
        let mem = match (ext, shift) {
            ("lsl", 0) => format!("[{}, {}]", p[1], p[2]),
            (_, 0) => format!("[{}, {}, {}]", p[1], p[2], ext),
            _ => format!("[{}, {}, {} #{}]", p[1], p[2], ext, shift),
        };
        lines[j] = format!("    {} {}, {}", m, reg, mem);
        kinds[j] = classify_line(&lines[j]);
        kinds[i] = LineKind::Nop;
        changed = true;
    }
    changed
}

/// `add xI, xJ, xJ` (or `lsl xI, xJ, #k`) followed by an access through
/// `[xB, xI]` (I dead afterwards, 2^k the access size) becomes
/// `[xB, xJ, lsl #k]`: a hash chain's `prev[m & mask]`, whose doubled index
/// was computed into a register of its own.
fn fold_scale_into_mem(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    let live = live_out_all(lines, kinds, n);
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        let Some((mn, ops)) = split_insn(&lines[i]) else { continue };
        let p: Vec<&str> = ops.split(',').map(str::trim).collect();
        let shift = match (mn, p.len()) {
            ("add", 3) if p[1] == p[2] => 1,
            ("lsl", 3) => match p[2].strip_prefix('#').and_then(|k| k.parse::<u32>().ok()) {
                Some(k @ 1..=4) => k,
                _ => continue,
            },
            _ => continue,
        };
        // (In place, `add x1, x1, x1`, the access reads the undoubled
        // register once the add is gone.)
        if !p[..2].iter().all(|r| r.starts_with('x') && gpr_operand(r).is_some()) {
            continue;
        }
        let (a, src) = (gpr_operand(p[0]).unwrap(), gpr_operand(p[1]).unwrap());
        let written = (1 << a) | (1 << src);
        let mut j = i + 1;
        let mut skipped = 0;
        let suffix = format!(", {}]", p[0]);
        while j < n {
            if kinds[j] == LineKind::Nop {
                j += 1;
                continue;
            }
            if split_insn(&lines[j]).is_some_and(|(_, o)| first_and_rest(o).1.trim_fast().ends_with(&suffix)) {
                break;
            }
            let info = line_info(&lines[j], kinds[j], &|_| None);
            if skipped == 6 || !matches!(info.flow, Flow::Next) || matches!(kinds[j], LineKind::Label | LineKind::Call)
                || info.uses & (1 << a) != 0 || info.defs & written != 0 {
                j = n;
                break;
            }
            skipped += 1;
            j += 1;
        }
        if j >= n {
            continue;
        }
        let Some((m, mops)) = split_insn(&lines[j]) else { continue };
        let (reg, addr) = first_and_rest(mops);
        let addr = addr.trim_fast();
        let Some(base) = addr.strip_prefix('[').and_then(|r| r.strip_suffix(&suffix)) else { continue };
        if !base.starts_with('x') || base == p[0] || gpr_operand(base).is_none() {
            continue;
        }
        let is_load = m.starts_with("ld");
        let size = match (m, reg.chars().next()) {
            ("ldrh" | "ldrsh" | "strh", _) => 2,
            ("ldrsw", _) => 4,
            ("ldr" | "str", Some('x' | 'd')) => 8,
            ("ldr" | "str", Some('w' | 's')) => 4,
            ("ldr" | "str", Some('q')) => 16,
            _ => continue,
        };
        if 1u32 << shift != size {
            continue;
        }
        let value_reg = gpr_operand(reg);
        if !is_load && value_reg == Some(a) {
            continue;
        }
        if !(is_load && value_reg == Some(a)) && live[j] & (1 << a) != 0 {
            continue;
        }
        lines[j] = format!("    {} {}, [{}, {}, lsl #{}]", m, reg, base, p[1], shift);
        kinds[j] = classify_line(&lines[j]);
        kinds[i] = LineKind::Nop;
        changed = true;
    }
    changed
}

// ── Function-wide dead register write elimination ────────────────────────────
//
// `eliminate_dead_writes` only sees straight-line code. This pass computes
// GPR liveness over each function's control-flow graph (labels and branches)
// and deletes deletable writes whose destination is dead on every path.
//
// The model is conservative: any line it does not understand reads every
// register and may write every one (so passes tracking what a register
// holds forget it there; to liveness the reads already make all live);
// `ret` reads the return and callee-saved
// registers; calls read the argument registers; indirect branches, branches
// to labels outside the function, and anything after them make every
// register live. Functions that call setjmp-like routines are skipped.

/// Emitted by the prologue when x0/x1 do not carry the return value (void
/// or FP results): neither is live at `ret`. Always removed from the output.
pub(super) const RET_NONE_MARKER: &str = "    .ccc_ret_regs 0";
/// Emitted by the prologue when only x0 carries the return value.
pub(super) const RET_X0_MARKER: &str = "    .ccc_ret_regs 1";
/// As RET_X0_MARKER, for a 32-bit integer result: the upper half of x0 at
/// `ret` is the caller's to ignore (AAPCS64), so a `sxtw x0, w0` before the
/// epilogue only canonicalizes it.
pub(super) const RET_W0_MARKER: &str = "    .ccc_ret_regs w0";
/// Emitted before a call with the GP argument registers it reads (bit N for
/// xN): without it a call reads x0-x8. Always removed from the output.
pub(super) const CALL_USES_PREFIX: &str = "    .ccc_call_uses ";

/// The registers the call at k reads, from the marker its codegen left
/// shortly before it (past the indirect call's target load).
fn call_uses(lines: &[String], kinds: &[LineKind], k: usize, start: usize) -> Option<RegSet> {
    let mut i = k;
    for _ in 0..8 {
        if i == start {
            return None;
        }
        i -= 1;
        if let Some(m) = lines[i].strip_prefix(CALL_USES_PREFIX) {
            return u32::from_str_radix(m.trim_fast().trim_start_matches("0x"), 16).ok();
        }
        if matches!(kinds[i], LineKind::Label | LineKind::Call | LineKind::Branch | LineKind::CondBranch
            | LineKind::CmpBranch | LineKind::Ret) {
            return None;
        }
    }
    None
}

/// Bitmask over x0-x28.
type RegSet = u32;
const ALL_REGS: RegSet = (1 << 29) - 1;
/// x0-x8: integer arguments and the indirect-result register.
const ARG_REGS: RegSet = 0x1ff;
/// x0-x1 (return value) and x19-x28 (callee-saved).
const RET_REGS: RegSet = 0b11 | (0x3ff << 19);

/// Register set named by `text` (`xN`/`wN` tokens, N ≤ 28).
fn regs_in(text: &str) -> RegSet {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter_map(gpr_operand)
        .fold(0, |s, r| s | 1 << r)
}

#[derive(Clone, Copy)]
enum Flow {
    /// Falls through to the next line.
    Next,
    /// Jumps to a label (its line index) and maybe falls through.
    Jump { target: Option<usize>, falls_through: bool },
    /// Leaves the function (ret).
    Exit,
}

#[derive(Clone, Copy)]
struct LineInfo {
    uses: RegSet,
    defs: RegSet,
    flow: Flow,
    /// Destination GPR if this line may be deleted when it is dead.
    deletable_dest: Option<u8>,
}

fn last_operand(ops: &str) -> &str {
    ops.rsplit(',').next().unwrap_or("").trim_fast()
}

fn line_info(line: &str, kind: LineKind, label_index: &dyn Fn(&str) -> Option<usize>) -> LineInfo {
    let simple = |uses, defs| LineInfo { uses, defs, flow: Flow::Next, deletable_dest: None };
    let (mnemonic, ops) = split_insn(line).unwrap_or(("", ""));
    match kind {
        LineKind::Nop | LineKind::Label => return simple(0, 0),
        LineKind::Ret => return LineInfo { uses: RET_REGS, defs: 0, flow: Flow::Exit, deletable_dest: None },
        LineKind::Call => {
            let uses = if mnemonic == "blr" { ARG_REGS | regs_in(ops) } else { ARG_REGS };
            return simple(uses, 0);
        }
        LineKind::Branch => {
            let target = if mnemonic == "b" { label_index(ops.trim_fast()) } else { None };
            // An unknown target (indirect, tail call, outside label) needs everything.
            let uses = if target.is_some() { 0 } else { ALL_REGS };
            return LineInfo { uses, defs: 0, flow: Flow::Jump { target, falls_through: false }, deletable_dest: None };
        }
        LineKind::CondBranch | LineKind::CmpBranch => {
            let target = label_index(last_operand(ops));
            let reg_use = if kind == LineKind::CmpBranch { regs_in(first_and_rest(ops).0) } else { 0 };
            let uses = if target.is_some() { reg_use } else { ALL_REGS };
            return LineInfo { uses, defs: 0, flow: Flow::Jump { target, falls_through: true }, deletable_dest: None };
        }
        _ => {}
    }
    let (dest, srcs) = first_and_rest(ops);
    // Address materialization: `adrp`/`adr xN, sym` and `add xN, xM, :lo12:sym`.
    if matches!(mnemonic, "adrp" | "adr") {
        if let Some(d) = gpr_operand(dest) {
            return LineInfo { uses: 0, defs: 1 << d, flow: Flow::Next, deletable_dest: Some(d) };
        }
    }
    if mnemonic == "add" && last_operand(ops).starts_with(":lo12:") {
        let base = first_and_rest(srcs).0;
        if let (Some(d), Some(b)) = (gpr_operand(dest), gpr_operand(base)) {
            return LineInfo { uses: 1 << b, defs: 1 << d, flow: Flow::Next, deletable_dest: Some(d) };
        }
    }
    // A global's address from the GOT: nothing but the base is read, and any
    // symbol name is not a register. Left to the fallback below this read
    // every register, and so kept them all live on every path to it.
    if mnemonic == "ldr" && srcs.contains(":got_lo12:") {
        let base = srcs.trim_fast().strip_prefix('[').map(|m| first_and_rest(m).0);
        if let (Some(d), Some(b)) = (gpr_operand(dest), base.and_then(gpr_operand)) {
            return LineInfo { uses: 1 << b, defs: 1 << d, flow: Flow::Next, deletable_dest: Some(d) };
        }
    }
    // `movk xD, #imm, lsl #s` replaces 16 bits of D: it reads and writes D
    // only (a barrier for the rewriting passes, but not for liveness).
    if mnemonic == "movk" && !srcs.contains(':') && regs_in(srcs) == 0 {
        if let Some(d) = gpr_operand(dest) {
            return LineInfo { uses: 1 << d, defs: 1 << d, flow: Flow::Next, deletable_dest: Some(d) };
        }
    }
    // Pair loads/stores and writeback forms (callee-saved register saves and
    // restores, memcpy loops). A writeback base is read and written: it
    // stays live, and nothing else may hold a value in it across the access.
    let has_symbol = ops.contains(':') || ops.contains('@') || ops.contains('=');
    if !has_symbol {
        if let Some(bracket) = ops.find('[') {
            let (regs, addr) = (&ops[..bracket], &ops[bracket..]);
            let writeback = addr.contains("]!") || addr.contains("],");
            let base = if writeback { regs_in(addr) } else { 0 };
            match mnemonic {
                "ldp" | "ldpsw" => {
                    let (a, rest) = first_and_rest(regs);
                    let b = first_and_rest(rest).0;
                    let defs = regs_in(a) | regs_in(b);
                    return simple(regs_in(addr), (defs & !regs_in(addr)) | base);
                }
                "stp" => return simple(regs_in(ops), base),
                "ldr" | "ldrb" | "ldrh" | "ldrsb" | "ldrsh" | "ldrsw" if writeback => {
                    return simple(regs_in(addr), (regs_in(dest) & !regs_in(addr)) | base);
                }
                "str" | "strb" | "strh" if writeback => return simple(regs_in(ops), base),
                "ld2" if writeback => return simple(regs_in(addr), base),
                _ => {}
            }
        }
    }
    match classify_access(line, kind) {
        Access::Transparent => simple(0, 0),
        // Not known: it may read and write any register. (Passes that
        // track what a register holds forget it here.)
        Access::Barrier => simple(ALL_REGS, ALL_REGS),
        Access::ReadOnly => simple(regs_in(ops), 0),
        Access::Write { deletable } => match gpr_operand(dest) {
            Some(d) => LineInfo {
                uses: regs_in(srcs),
                defs: 1 << d,
                flow: Flow::Next,
                deletable_dest: deletable.then_some(d),
            },
            // Non-GPR destination (e.g. `fmov d0, x1`): only reads.
            None => simple(regs_in(srcs), 0),
        },
    }
}

// ── Argument register coalescing ─────────────────────────────────────────────
//
// The register allocator does not hand out x0-x7, so a parameter is copied
// out of its argument register at entry (`mov x11, x0`), an argument is
// computed in a temporary and copied in before the call (`mov x1, x10`),
// and a result is computed in one and copied to x0 before `ret`. SQLite ran
// about 900M more such copies than clang's code. Where a temporary T (x9-x15)
// is copied to or from an argument register A (a 64-bit copy: renaming a
// `mov wT, wA` leaves a zero-extension) and the value of T that the copy
// reads or writes is never live at once with A, that value's lines name A
// instead and the copy becomes `mov xA, xA`, which the cleanup drops.
//
// The value is a web: the writes of T that reach the copy, every read they
// reach, the writes reaching those reads, and so on, over the function's
// control flow, with the lines after which it is live. Other values T holds
// elsewhere in the function keep T: in sqlite3BtreeIndexMoveto x11 holds an
// address across branches while x0 is still a parameter, and later the cell
// count that `mov x0, x11` passes to the comparison. Not a value live into
// the function, nor one reaching a jump whose targets are unknown.
//
// They interfere when a line writes one while the other is live after it,
// except a 64-bit copy between them (both then hold the same value). A call
// changes both, so there only when both are read after it. A line liveness
// does not understand (it uses and writes everything) may not name either,
// nor may a pair or writeback access, or an exclusive store, name both.
//
// Most conflicts are the code generator's scratch uses of x0 while a
// parameter waits in a temporary: `adrp x0, sym; add x0, x0, :lo12:sym;
// ldrb w14, [x0, x12]` in SQLite's vdbeRecordCompareInt. Such a piece of A,
// written and last read within straight-line code, first moves to a free
// temporary (split_piece); the pieces moved for a pair are put back when
// the pair still conflicts. Another 0.4% of speedtest's instructions.

/// The registers a call may change (x0-x18).
const CALLER_SAVED: RegSet = (1 << 19) - 1;

/// The registers a Mach-O TLV descriptor's thunk may change (x0, x16, x17).
const TLV_CALL_CLOBBERS: RegSet = (1 << 0) | (1 << 16) | (1 << 17);

/// `text` with every `xN`/`wN` operand naming register `from` naming `to`
/// instead, at the same width (operands only: not part of a symbol).
fn rename_gpr(text: &str, from: u8, to: u8) -> String {
    let is_delim = |c: char| matches!(c, ',' | ' ' | '\t' | '[' | ']' | '!' | '{' | '}');
    let mut out = String::with_capacity(text.len() + 2);
    let mut tok_start = None;
    for (i, c) in text.char_indices().chain(std::iter::once((text.len(), ' '))) {
        if !is_delim(c) {
            tok_start.get_or_insert(i);
            continue;
        }
        if let Some(s) = tok_start.take() {
            let tok = &text[s..i];
            match tok.as_bytes()[0] {
                b'x' | b'w' if gpr_operand(tok) == Some(from) => {
                    out.push(tok.as_bytes()[0] as char);
                    out.push_str(&to.to_string());
                }
                _ => out.push_str(tok),
            }
        }
        if i < text.len() {
            out.push(c);
        }
    }
    out
}

fn coalesce_arg_copies(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    for (start, end) in function_ranges(lines, n) {
        // Copies between a temporary and an argument register, by pair.
        let mut pairs: Vec<((u8, u8), usize)> = Vec::new();
        for kind in &kinds[start..end] {
            let LineKind::Move { dst, src, is_32bit: false } = *kind else { continue };
            let pair = match (dst, src) {
                (9..=15, 0..=7) => (dst, src),
                (0..=7, 9..=15) => (src, dst),
                _ => continue,
            };
            match pairs.iter_mut().find(|p| p.0 == pair) {
                Some(p) => p.1 += 1,
                None => pairs.push((pair, 1)),
            }
        }
        if pairs.is_empty() {
            continue;
        }
        let Some((live, _)) = function_liveness(lines, kinds, start, end) else { continue };
        let mut labels: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
        for k in start..end {
            if kinds[k] == LineKind::Label {
                if let Some(name) = label_name(&lines[k]) {
                    labels.insert(name, k);
                }
            }
        }
        let label_index = |name: &str| labels.get(name).copied();
        let mut defs: Vec<RegSet> = Vec::with_capacity(end - start);
        let mut uses: Vec<RegSet> = Vec::with_capacity(end - start);
        let mut opaque: Vec<bool> = Vec::with_capacity(end - start);
        for k in start..end {
            let info = line_info(&lines[k], kinds[k], &label_index);
            let call = kinds[k] == LineKind::Call;
            // A Mach-O TLV access (`ldr x16, [x0]; blr x16`) calls a thunk that
            // changes only x0, x16 and x17, and the code generator keeps values
            // in other temporaries across it: as a call changing x0-x18, a value
            // of x10 read after it looked written by it, and `mov x1, x10`
            // before a later call was renamed away.
            let tlv = call && lines[k].trim_fast() == "blr x16" && k > start && lines[k - 1].trim_fast() == "ldr x16, [x0]";
            defs.push(if tlv {
                info.defs | TLV_CALL_CLOBBERS
            } else if call {
                info.defs | CALLER_SAVED
            } else {
                info.defs
            });
            uses.push(info.uses);
            opaque.push(info.uses == ALL_REGS && info.defs == ALL_REGS);
        }
        // Each line's successors, None for a jump whose targets are unknown.
        let mut succs: Vec<Option<Vec<usize>>> = Vec::with_capacity(end - start);
        for k in start..end {
            let i = k - start;
            let next = if k + 1 < end { vec![i + 1] } else { Vec::new() };
            if let Some(targets) = jump_table_targets(lines, kinds, k, end, &label_index) {
                succs.push(Some(targets.iter().map(|t| t - start).collect()));
                continue;
            }
            succs.push(match line_info(&lines[k], kinds[k], &label_index).flow {
                Flow::Next => Some(next),
                Flow::Exit => Some(Vec::new()),
                Flow::Jump { target: Some(t), falls_through } => {
                    Some(if falls_through { vec![t - start, i + 1] } else { vec![t - start] })
                }
                // A branch to a symbol outside the function leaves it.
                Flow::Jump { target: None, falls_through } if matches!(split_insn(&lines[k]), Some(("b", _))) => {
                    Some(if falls_through { next } else { Vec::new() })
                }
                Flow::Jump { .. } => None,
            });
        }
        // A jump whose targets are unknown (a computed goto's `br`) reaches
        // labels that then miss it as a predecessor, and a web walked back
        // from one would take it for entered by fallthrough only.
        if succs.iter().any(|s| s.is_none()) {
            continue;
        }
        let mut preds: Vec<Vec<usize>> = vec![Vec::new(); end - start];
        for (i, s) in succs.iter().enumerate() {
            for &j in s.iter().flatten() {
                preds[j].push(i);
            }
        }
        let mut regs = LineRegs { live, defs, uses, opaque, start };
        drop(labels);
        // The copies, those of the most frequent pairs first.
        pairs.sort_by_key(|p| (std::cmp::Reverse(p.1), (p.0).1));
        let mut copies: Vec<(usize, u8, u8)> = Vec::new();
        for &((t, a), _) in &pairs {
            for (i, kind) in kinds[start..end].iter().enumerate() {
                if let LineKind::Move { dst, src, is_32bit: false } = *kind {
                    if (dst, src) == (t, a) || (dst, src) == (a, t) {
                        copies.push((start + i, t, a));
                    }
                }
            }
        }
        let mut seen = WalkMarks { mark: vec![0; end - start], gen: 0 };
        for (k0, t, a) in copies {
            // Still the copy (an earlier web may have renamed it).
            let LineKind::Move { dst, src, is_32bit: false } = kinds[k0] else { continue };
            if (dst, src) != (t, a) && (dst, src) != (a, t) {
                continue;
            }
            let Some(web) = value_web(&regs, &succs, &preds, &mut seen, k0 - start, t, dst == t) else { continue };
            // A short piece of A's value in the way moves to a free temporary.
            // They are undone when T and A still conflict.
            let mut undo: Vec<(usize, String, LineKind)> = Vec::new();
            let mut saved: Option<(Vec<RegSet>, Vec<RegSet>, Vec<RegSet>)> = None;
            let mut splits = 0;
            let clear = loop {
                match regs.conflict(lines, kinds, &web, t, a) {
                    Conflict::None => break true,
                    Conflict::Fixed => break false,
                    Conflict::At(c) => {
                        if splits == MAX_SPLITS {
                            break false;
                        }
                        saved.get_or_insert_with(|| (regs.live.clone(), regs.defs.clone(), regs.uses.clone()));
                        if !regs.split_piece(lines, kinds, end, c, a, &mut undo) {
                            break false;
                        }
                        splits += 1;
                    }
                }
            };
            if !clear {
                for (k, line, kind) in undo.into_iter().rev() {
                    lines[k] = line;
                    kinds[k] = kind;
                }
                if let Some((live, defs, uses)) = saved {
                    (regs.live, regs.defs, regs.uses) = (live, defs, uses);
                }
                continue;
            }
            let (bt, ba) = (1 << t, 1 << a);
            let swap = |set: &mut RegSet| *set = (*set & !bt) | ba;
            for &i in &web.lines {
                let k = start + i;
                if web.defs[i] || web.uses[i] {
                    lines[k] = rename_gpr(&lines[k], t, a);
                    kinds[k] = classify_line(&lines[k]);
                }
                if web.live[i] {
                    swap(&mut regs.live[i]);
                }
                if web.defs[i] {
                    swap(&mut regs.defs[i]);
                }
                if web.uses[i] {
                    swap(&mut regs.uses[i]);
                }
            }
            changed = true;
        }
    }
    changed
}

/// One value of a register: the lines (index `k - start`) that write it,
/// read it, and after which it is live, and all of those in order.
struct Web {
    defs: Vec<bool>,
    uses: Vec<bool>,
    live: Vec<bool>,
    lines: Vec<usize>,
}

/// Visit marks for the walks of value_web, one generation per walk.
struct WalkMarks {
    mark: Vec<u32>,
    gen: u32,
}

impl WalkMarks {
    fn next(&mut self) {
        self.gen += 1;
    }
    /// Whether `i` is new to this walk (marking it).
    fn visit(&mut self, i: usize) -> bool {
        let new = self.mark[i] != self.gen;
        self.mark[i] = self.gen;
        new
    }
}

/// The value of T that line `i0` writes (`def`) or reads, as a web: the
/// writes reaching each read, the reads each write reaches, until closed.
/// A line reading and writing T joins both. None when the value is live
/// into the function or reaches a jump whose targets are unknown.
#[allow(clippy::too_many_arguments)]
fn value_web(regs: &LineRegs, succs: &[Option<Vec<usize>>], preds: &[Vec<usize>], seen: &mut WalkMarks,
             i0: usize, t: u8, def: bool) -> Option<Web> {
    let len = regs.live.len();
    let bt: RegSet = 1 << t;
    let mut web = Web { defs: vec![false; len], uses: vec![false; len], live: vec![false; len], lines: Vec::new() };
    let (mut use_work, mut def_work) = (Vec::new(), Vec::new());
    if def {
        web.defs[i0] = true;
        def_work.push(i0);
    } else {
        web.uses[i0] = true;
        use_work.push(i0);
    }
    while !use_work.is_empty() || !def_work.is_empty() {
        if let Some(u) = use_work.pop() {
            // Back from the read to each write reaching it.
            // No predecessor: the function's start (live in), or code
            // reached only in ways the model does not see.
            if preds[u].is_empty() {
                return None;
            }
            seen.next();
            let mut stack = preds[u].clone();
            while let Some(p) = stack.pop() {
                if !seen.visit(p) {
                    continue;
                }
                if regs.defs[p] & bt != 0 {
                    if !web.defs[p] {
                        web.defs[p] = true;
                        def_work.push(p);
                    }
                    if regs.uses[p] & bt != 0 && !web.uses[p] {
                        web.uses[p] = true;
                        use_work.push(p);
                    }
                    continue;
                }
                if preds[p].is_empty() {
                    return None;
                }
                stack.extend_from_slice(&preds[p]);
            }
            continue;
        }
        let Some(d) = def_work.pop() else { break };
        // On from the write to every read it reaches.
        if regs.live[d] & bt == 0 {
            continue;
        }
        web.live[d] = true;
        seen.next();
        let mut stack = succs[d].clone()?;
        while let Some(s) = stack.pop() {
            if !seen.visit(s) {
                continue;
            }
            if regs.uses[s] & bt != 0 && !web.uses[s] {
                web.uses[s] = true;
                use_work.push(s);
            }
            if regs.defs[s] & bt != 0 {
                if regs.uses[s] & bt != 0 && !web.defs[s] {
                    web.defs[s] = true;
                    def_work.push(s);
                }
                continue;
            }
            if regs.live[s] & bt == 0 {
                continue;
            }
            web.live[s] = true;
            stack.extend_from_slice(succs[s].as_ref()?);
        }
    }
    web.lines = (0..len).filter(|&i| web.defs[i] || web.uses[i] || web.live[i]).collect();
    Some(web)
}

/// Most pieces of an argument register's values moved aside for one temporary.
const MAX_SPLITS: usize = 128;

/// Per-line registers of one function (index `k - start`): live after, written,
/// read, and whether liveness understands the line at all.
struct LineRegs {
    live: Vec<RegSet>,
    defs: Vec<RegSet>,
    uses: Vec<RegSet>,
    opaque: Vec<bool>,
    start: usize,
}

enum Conflict {
    None,
    /// One A's value can be moved out of the way of, at this line.
    At(usize),
    /// One that cannot.
    Fixed,
}

impl LineRegs {
    fn rename(&mut self, range: std::ops::Range<usize>, from: u8, to: u8) {
        let (bf, bt) = (1 << from, 1 << to);
        for k in range {
            let i = k - self.start;
            for set in [&mut self.live[i], &mut self.defs[i], &mut self.uses[i]] {
                if *set & bf != 0 {
                    *set = (*set & !bf) | bt;
                }
            }
        }
    }

    /// The first line where T's value `web` and A cannot share a register.
    /// (Only the web's lines: elsewhere the value is not there.)
    fn conflict(&self, lines: &[String], kinds: &[LineKind], web: &Web, t: u8, a: u8) -> Conflict {
        let ba: RegSet = 1 << a;
        for &i in &web.lines {
            let k = self.start + i;
            let copy = matches!(kinds[k], LineKind::Move { dst, src, is_32bit: false }
                if (dst, src) == (t, a) || (dst, src) == (a, t));
            if kinds[k] == LineKind::Call {
                // It changes both: they conflict only if both are read after it.
                if web.live[i] && self.live[i] & ba != 0 {
                    return Conflict::Fixed;
                }
            } else if !copy && ((web.defs[i] && self.live[i] & ba != 0) || (self.defs[i] & ba != 0 && web.live[i])) {
                return Conflict::At(k);
            }
            if kinds[k] == LineKind::Nop {
                continue;
            }
            let names_t = web.defs[i] || web.uses[i];
            if self.opaque[i] && (names_t || web.live[i] || mentions_reg(&lines[k], a)) {
                return Conflict::Fixed;
            }
            let both = names_t && mentions_reg(&lines[k], a);
            let (mnemonic, ops) = split_insn(&lines[k]).unwrap_or(("", ""));
            if both && !copy && (matches!(mnemonic, "ldp" | "ldpsw" | "stp" | "ldnp" | "stnp")
                || ops.contains("]!") || ops.contains("],") || mnemonic.contains("xr") || mnemonic.contains("xp")) {
                return Conflict::Fixed;
            }
        }
        Conflict::None
    }

    /// Moves the value of A that line `c` writes or lies within to a free
    /// temporary x9-x15, when it lives in straight-line code (no labels,
    /// branches, calls or returns, written once, by a line that does not
    /// read A): `adrp x0, sym; add x0, x0, :lo12:sym; ldrb w14, [x0, x12]`,
    /// the code generator's scratch use of x0 while a parameter waits in a
    /// temporary for x0 to be free.
    fn split_piece(&mut self, lines: &mut [String], kinds: &mut [LineKind], end: usize, c: usize, a: u8,
                   undo: &mut Vec<(usize, String, LineKind)>) -> bool {
        let ba: RegSet = 1 << a;
        let s = self.start;
        let straight = |k: usize| !self.opaque[k - s] && !matches!(kinds[k], LineKind::Label | LineKind::Branch
            | LineKind::CondBranch | LineKind::CmpBranch | LineKind::Ret | LineKind::Call);
        // The line that writes the value: `c`, or the last before it.
        let mut d = c;
        while self.defs[d - s] & ba == 0 {
            if d == s || !straight(d) {
                return false;
            }
            d -= 1;
        }
        if !straight(d) || self.uses[d - s] & ba != 0 {
            return false;
        }
        // The last line that reads it.
        let mut u = d;
        while self.live[u - s] & ba != 0 {
            u += 1;
            if u == end || !straight(u) {
                return false;
            }
        }
        let Some(r) = (9..=15u8).find(|&r| (d..=u).all(|k| self.live[k - s] & (1 << r) == 0 && !mentions_reg(&lines[k], r))) else {
            return false;
        };
        for k in d..=u {
            // (Not a deleted line: classifying it again would bring it back.)
            if kinds[k] != LineKind::Nop && mentions_reg(&lines[k], a) {
                undo.push((k, lines[k].clone(), kinds[k]));
                lines[k] = rename_gpr(&lines[k], a, r);
                kinds[k] = classify_line(&lines[k]);
            }
        }
        self.rename(d..u + 1, a, r);
        true
    }
}

fn is_function_start(line: &str) -> bool {
    let t = line.trim_fast();
    t.starts_with(".type ") && t.ends_with("%function")
}

fn eliminate_dead_writes_global(lines: &[String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    for (start, end) in function_ranges(lines, n) {
        changed |= dead_writes_in_function(lines, kinds, start, end);
    }
    changed
}

/// GPRs live after each line of the function `start..end`, and each line's
/// deletable destination. None for functions the model does not cover
/// (setjmp-like calls).
/// The target lines of `br xN` at line `k` when the jump table it indexes
/// follows it (as the switch lowering emits it): an alignment directive, the
/// table's label, then one `.word|.long target - table` per entry, every
/// target a label of this function. A copy of the dispatch (Phase 5) finds
/// its table from the `adr` into the `br`'s register a few lines before:
/// `adr x17, Ljt_12; ldr w16, [x17, x10, lsl #2]; add x17, x17, w16, sxtw`.
fn jump_table_targets(lines: &[String], kinds: &[LineKind], k: usize, end: usize,
                      label_index: &dyn Fn(&str) -> Option<usize>) -> Option<Vec<usize>> {
    let Some(("br", reg)) = split_insn(&lines[k]) else { return None };
    let mut j = k + 1;
    while j < end && (kinds[j] == LineKind::Nop || lines[j].trim_start().starts_with(".p2align")) {
        j += 1;
    }
    if j < end && kinds[j] == LineKind::Label {
        if let Some(targets) = table_entries(lines, j, end, label_index) {
            return Some(targets);
        }
    }
    // The three lines before, exactly.
    let mut prev = Vec::new();
    let mut i = k;
    while i > 0 && prev.len() < 3 {
        i -= 1;
        if kinds[i] != LineKind::Nop {
            prev.push(lines[i].trim_fast());
        }
    }
    let r = reg.trim_fast();
    let [add, ldr, adr] = prev[..] else { return None };
    let (Some(("add", add_ops)), Some(("ldr", ldr_ops)), Some(("adr", adr_ops))) = (split_insn(add), split_insn(ldr), split_insn(adr)) else { return None };
    let (idx, table) = first_and_rest(adr_ops);
    let (off, mem) = first_and_rest(ldr_ops);
    if idx != r || add_ops != format!("{}, {}, {}, sxtw", r, r, off) || !mem.trim_fast().starts_with(&format!("[{}, ", r)) {
        return None;
    }
    let t = label_index(table.trim_fast())?;
    if t >= end || kinds[t] != LineKind::Label {
        return None;
    }
    table_entries(lines, t, end, label_index)
}

/// The target lines of the jump table whose label is line `j`.
fn table_entries(lines: &[String], j: usize, end: usize, label_index: &dyn Fn(&str) -> Option<usize>) -> Option<Vec<usize>> {
    let table = label_name(&lines[j])?;
    let mut targets = Vec::new();
    for line in &lines[j + 1..end] {
        let entry = line.trim_fast();
        let Some(expr) = entry.strip_prefix(".word ").or_else(|| entry.strip_prefix(".long ")) else { break };
        let (target, base) = expr.split_once(" - ")?;
        if base.trim_fast() != table {
            return None;
        }
        targets.push(label_index(target.trim_fast())?);
    }
    (!targets.is_empty()).then_some(targets)
}

/// The facts function_liveness reads from a line other than a branch (whose
/// target is a line index): line_info, and x_form_reads for upper halves.
struct LineFacts {
    text: String,
    kind: LineKind,
    info: LineInfo,
    x_reads: Option<RegSet>,
}

thread_local! {
    /// LineFacts of the lines this peephole run has seen, by line index;
    /// an entry whose text or kind no longer matches its line is recomputed.
    /// Passes compute liveness about a hundred times over the whole assembly
    /// and the lines barely change between them; parsing every line each
    /// time took 7 of the 14 seconds the peephole spent on SQLite.
    static LINE_FACTS: std::cell::RefCell<Vec<Option<LineFacts>>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The LineInfo of line `k`, with only the registers it reads in x form as
/// its uses when `upper` (see function_liveness_with).
fn line_facts(facts: &mut Vec<Option<LineFacts>>, k: usize, line: &str, kind: LineKind, upper: bool,
              label_index: &dyn Fn(&str) -> Option<usize>) -> LineInfo {
    let narrow = |mut info: LineInfo, x: Option<RegSet>| {
        if let (true, Some(x)) = (upper, x) {
            info.uses &= x;
        }
        info
    };
    if matches!(kind, LineKind::Branch | LineKind::CondBranch | LineKind::CmpBranch) {
        let info = line_info(line, kind, label_index);
        return if upper { narrow(info, x_form_reads(line, kind)) } else { info };
    }
    if facts.len() <= k {
        facts.resize_with(k + 1, || None);
    }
    match &facts[k] {
        Some(f) if f.kind == kind && f.text == line => narrow(f.info, f.x_reads),
        _ => {
            let (info, x_reads) = (line_info(line, kind, label_index), x_form_reads(line, kind));
            facts[k] = Some(LineFacts { text: line.to_string(), kind, info, x_reads });
            narrow(info, x_reads)
        }
    }
}

/// A line's facts and the registers it reads whole (x form), all its uses
/// when unknown: line_facts without and with `upper`, in one lookup.
fn line_facts_and_x_reads(facts: &mut Vec<Option<LineFacts>>, k: usize, line: &str, kind: LineKind,
                          label_index: &dyn Fn(&str) -> Option<usize>) -> (LineInfo, RegSet) {
    let info = line_facts(facts, k, line, kind, false, label_index);
    let x_reads = match facts.get(k) {
        Some(Some(f)) if f.kind == kind && f.text == line => f.x_reads,
        _ => x_form_reads(line, kind),
    };
    (info, x_reads.map_or(info.uses, |x| info.uses & x))
}

fn function_liveness(lines: &[String], kinds: &[LineKind], start: usize, end: usize) -> Option<(Vec<RegSet>, Vec<Option<u8>>)> {
    function_liveness_with(lines, kinds, start, end, false)
}

/// function_liveness, or with `upper` the liveness of the registers' upper
/// 32 bits: ordinary instructions then use only the registers they read in
/// x form (a w read, or a register shift amount, sees only the low half);
/// calls, returns and unknown lines still read theirs whole.
fn function_liveness_with(lines: &[String], kinds: &[LineKind], start: usize, end: usize, upper: bool)
                          -> Option<(Vec<RegSet>, Vec<Option<u8>>)> {
    let body = start..end;
    if body.clone().any(|k| {
        kinds[k] == LineKind::Call
            && ["setjmp", "vfork", "getcontext", "savectx"].iter().any(|s| lines[k].contains(s))
    }) {
        return None;
    }
    // Label name -> line index (local to this function).
    let mut labels: crate::common::fx_hash::FxHashMap<&str, usize> = crate::common::fx_hash::FxHashMap::default();
    for k in body.clone() {
        if kinds[k] == LineKind::Label {
            if let Some(name) = label_name(&lines[k]) {
                labels.insert(name, k);
            }
        }
    }
    let label_index = |name: &str| labels.get(name).copied();
    let ret_mask: RegSet = if body.clone().any(|k| lines[k] == RET_NONE_MARKER) {
        !0b11
    } else if body.clone().any(|k| lines[k] == RET_X0_MARKER || lines[k] == RET_W0_MARKER) {
        !0b10
    } else {
        !0
    };

    let infos: Vec<LineInfo> = LINE_FACTS.with(|facts| {
        let mut facts = facts.borrow_mut();
        body.clone().map(|k| line_facts(&mut facts, k, &lines[k], kinds[k], upper, &label_index)).collect()
    });
    let mut infos = infos;
    for info in infos.iter_mut().filter(|i| matches!(i.flow, Flow::Exit)) {
        info.uses &= ret_mask;
    }
    // A 32-bit result's upper half is the caller's to ignore.
    if upper && body.clone().any(|k| lines[k] == RET_W0_MARKER) {
        for (info, k) in infos.iter_mut().zip(body.clone()) {
            if kinds[k] == LineKind::Ret {
                info.uses &= !1;
            }
        }
    }
    // A call reads only the argument registers its marker names, and an
    // indirect call its target (which may be one of x0-x7 too).
    for k in body.clone() {
        if kinds[k] == LineKind::Call {
            if let Some(m) = call_uses(lines, kinds, k, start) {
                let target = match split_insn(&lines[k]) {
                    Some(("blr", ops)) => regs_in(ops),
                    _ => 0,
                };
                let info = &mut infos[k - start];
                info.uses = (info.uses & !ARG_REGS) | (m & ARG_REGS) | target;
            }
        }
    }
    // A jump-table dispatch reads only its register and goes to the table's labels.
    let mut tables: std::collections::HashMap<usize, Vec<usize>> = std::collections::HashMap::new();
    for k in body.clone().filter(|&k| lines[k].trim_start().starts_with("br")) {
        if let Some(targets) = jump_table_targets(lines, kinds, k, end, &label_index) {
            infos[k - start].uses = regs_in(split_insn(&lines[k]).map_or("", |(_, o)| o));
            tables.insert(k - start, targets);
        }
    }
    let len = infos.len();
    let succ_live = |live_in: &[RegSet], idx: usize| -> RegSet {
        let next = if idx + 1 < len { live_in[idx + 1] } else { ALL_REGS };
        if let Some(targets) = tables.get(&idx) {
            return targets.iter().fold(0, |m, &t| m | live_in[t - start]);
        }
        match infos[idx].flow {
            Flow::Next => next,
            Flow::Exit => 0,
            Flow::Jump { target, falls_through } => {
                let t = target.map_or(ALL_REGS, |t| live_in[t - start]);
                if falls_through { t | next } else { t }
            }
        }
    };
    // For upper halves, `mov xD, xS` reads S's upper half only where D's is
    // live afterwards: a copy passes the upper half on rather than using it.
    let copies: Vec<Option<(u8, u8)>> = body.clone().map(|k| match kinds[k] {
        LineKind::Move { dst, src, is_32bit: false } if upper && dst != src && dst <= 28 && src <= 28 => Some((dst, src)),
        _ => None,
    }).collect();
    let mut live_in: Vec<RegSet> = vec![0; len];
    let mut iterate = true;
    while iterate {
        iterate = false;
        for idx in (0..len).rev() {
            let out = succ_live(&live_in, idx);
            let new_in = match copies[idx] {
                Some((d, s)) => (out & !(1 << d)) | if out & (1 << d) != 0 { 1 << s } else { 0 },
                None => (out & !infos[idx].defs) | infos[idx].uses,
            };
            if new_in != live_in[idx] {
                live_in[idx] = new_in;
                iterate = true;
            }
        }
    }
    let live_out = (0..len).map(|idx| succ_live(&live_in, idx)).collect();
    Some((live_out, infos.iter().map(|i| i.deletable_dest).collect()))
}

/// The registers an ordinary instruction reads in x form (all 64 bits), or
/// None for lines that keep their full uses (calls, branches other than
/// cbz/cbnz, returns, and anything classify_access does not understand).
fn x_form_reads(line: &str, kind: LineKind) -> Option<RegSet> {
    let (mnemonic, ops) = split_insn(line)?;
    let reads = match kind {
        LineKind::CmpBranch if matches!(mnemonic, "cbz" | "cbnz") => first_and_rest(ops).0.to_string(),
        LineKind::Nop | LineKind::Label => return Some(0),
        LineKind::Call | LineKind::Ret | LineKind::Branch | LineKind::CondBranch | LineKind::CmpBranch => return None,
        _ => match classify_access(line, kind) {
            Access::Transparent => return Some(0),
            Access::Barrier => return None,
            Access::ReadOnly => ops.to_string(),
            // Pair loads and stores, and writeback forms: their register
            // lists are reads (stores) or writes (loads) of whole registers.
            Access::Write { .. } if ops.contains('[') && matches!(mnemonic, "ldp" | "ldpsw") => {
                ops[ops.find('[')?..].to_string()
            }
            Access::Write { .. } => first_and_rest(ops).1.to_string(),
        },
    };
    // A register shift amount uses only its low 6 bits.
    let reads = match (mnemonic, reads.rsplit_once(',')) {
        ("lsl" | "lsr" | "asr" | "ror", Some((value, amount))) if gpr_operand(amount.trim_fast()).is_some() =>
            value.to_string(),
        _ => reads,
    };
    Some(reads.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|tok| tok.starts_with('x'))
        .filter_map(gpr_operand)
        .fold(0, |m, r| m | (1 << r)))
}

/// `sxtw xA, wA` (or `mov wA, wA`) whose upper half nothing reads before A
/// is written again, on any path: the low half is all that is used. Into
/// another register, `sxtw xD, wS` is then the whole-register copy
/// `mov xD, xS`, which copy coalescing can remove.
fn eliminate_dead_upper_extends(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    for (start, end) in function_ranges(lines, n) {
        let Some((upper_live, _)) = function_liveness_with(lines, kinds, start, end, true) else { continue };
        for k in start..end {
            let (a, b) = match kinds[k] {
                LineKind::Sxtw { dst, src } => (dst, src),
                LineKind::Move { dst, src, is_32bit: true } if dst == src => (dst, src),
                _ => continue,
            };
            if a > 28 || b > 28 || upper_live[k - start] & (1 << a) != 0 {
                continue;
            }
            if a == b {
                kinds[k] = LineKind::Nop;
            } else {
                lines[k] = format!("    mov {}, {}", xreg_name(a), xreg_name(b));
                kinds[k] = classify_line(&lines[k]);
            }
            changed = true;
        }
    }
    changed
}

/// Reads of a whole register that holds a sign-extended 32-bit value on every
/// path (`sxtw xA, wA`, `ldrsw xA`, ... reach it, and nothing else does), and
/// that an `sxtw` of A reaches, read the low half with the extension instead:
///   ldr|str R, [xD, xA, lsl #s]   -> [xD, wA, sxtw #s]
///   add|sub xC, xD, xA            -> add|sub xC, xD, wA, sxtw
///   cmp|cmn xB, xA                -> cmp|cmn xB, wA, sxtw
///   madd xC, xA, xM, xN           -> smaddl xC, wA, wM, xN (M sign-extended too)
///   cbz|cbnz xA, and xC, xA, #k, asr|lsl xC, xA, #k (as fold_sxtw_into_users)
/// The same values, so eliminate_dead_upper_extends can then drop the sxtw
/// when nothing reads A's upper half any more. fold_sxtw_into_users does this
/// in straight-line code; a loop counter (`add w0, w0, #1; sxtw x0, w0`)
/// indexing an array (`str x12, [x23, x0, lsl #3]`, balance_nonroot) is
/// read across the back edge.
fn read_low_halves_of_sign_extended(lines: &mut [String], kinds: &mut [LineKind], n: usize) -> bool {
    let mut changed = false;
    for (start, end) in function_ranges(lines, n) {
        changed |= read_low_halves_in_function(lines, kinds, start, end);
    }
    changed
}

fn read_low_halves_in_function(lines: &mut [String], kinds: &mut [LineKind], start: usize, end: usize) -> bool {
    // Only registers an sxtw writes can lose one.
    let targets: RegSet = (start..end).fold(0, |m, k| match kinds[k] {
        LineKind::Sxtw { dst, .. } if dst <= 28 => m | (1 << dst),
        _ => m,
    });
    if targets == 0 {
        return false;
    }
    let mut labels: crate::common::fx_hash::FxHashMap<&str, usize> = crate::common::fx_hash::FxHashMap::default();
    for k in start..end {
        if kinds[k] == LineKind::Label {
            if let Some(name) = label_name(&lines[k]) {
                labels.insert(name, k);
            }
        }
    }
    let label_index = |name: &str| labels.get(name).copied();
    let len = end - start;
    // Per line: its facts (flow and registers written), and the registers
    // it reads whole (x form).
    let (infos, x_reads): (Vec<LineInfo>, Vec<RegSet>) = LINE_FACTS.with(|facts| {
        let mut facts = facts.borrow_mut();
        (start..end).map(|k| line_facts_and_x_reads(&mut facts, k, &lines[k], kinds[k], &label_index)).unzip()
    });
    // The registers whose extension is tracked: the targets, what is read
    // with them (the other factor of a multiply), and what they are made from.
    let tracked = (0..len).fold(targets, |m, i| {
        if (x_reads[i] | infos[i].defs) & targets != 0 { m | x_reads[i] } else { m }
    });
    // Predecessors: the line before, when it falls through (`falls[i]`),
    // and the jumps to a line (`jumps_to`). A jump whose targets are not
    // all known leaves the analysis.
    let mut falls = vec![false; len];
    let mut jumps_to: crate::common::fx_hash::FxHashMap<usize, Vec<usize>> = crate::common::fx_hash::FxHashMap::default();
    for (i, info) in infos.iter().enumerate() {
        let k = start + i;
        if kinds[k] == LineKind::Branch && lines[k].trim_start().starts_with("br") {
            match jump_table_targets(lines, kinds, k, end, &label_index) {
                Some(targets) => targets.iter().for_each(|t| jumps_to.entry(t - start).or_default().push(i)),
                None => return false,
            }
            continue;
        }
        match info.flow {
            Flow::Next => if i + 1 < len { falls[i + 1] = true },
            Flow::Exit => {}
            Flow::Jump { target, falls_through } => {
                match target {
                    Some(t) => jumps_to.entry(t - start).or_default().push(i),
                    // A tail call or a jump out of the function.
                    None if kinds[k] == LineKind::Branch => {}
                    None => return false,
                }
                if falls_through && i + 1 < len {
                    falls[i + 1] = true;
                }
            }
        }
    }
    // Per line: the registers it writes, and the one it leaves sign-extended
    // when the registers in the mask are sign-extended before it (only
    // registers in `tracked`), and whether it is an sxtw.
    struct Effect { defs: RegSet, sext: Option<(u8, RegSet)>, sxtw: bool }
    let effects: Vec<Effect> = (start..end).zip(&infos).map(|(k, info)| {
        let defs = if kinds[k] == LineKind::Call { (1 << 19) - 1 } else { info.defs };
        if defs & tracked == 0 || defs.count_ones() != 1 || kinds[k] == LineKind::Call {
            return Effect { defs, sext: None, sxtw: false };
        }
        let sext = split_insn(&lines[k]).and_then(|(m, ops)| {
            let (dest, srcs) = first_and_rest(ops);
            let d = gpr_operand(dest).filter(|d| defs == 1 << d)?;
            if writes_sign_extended(m, dest, srcs, &[false; 29]) {
                Some((d, 0))
            } else {
                // Sign-extended given its x sources' (a select, a copy, a shift).
                writes_sign_extended(m, dest, srcs, &[true; 29]).then(|| (d, x_form_reads(&lines[k], kinds[k]).unwrap_or(ALL_REGS)))
            }
        });
        Effect { defs, sext, sxtw: matches!(kinds[k], LineKind::Sxtw { .. }) }
    }).collect();
    // After each line: (sign-extended registers, registers an sxtw of
    // theirs reaches). The first is a must, the second a may analysis.
    let transfer = |i: usize, (sext, reach): (RegSet, RegSet)| -> (RegSet, RegSet) {
        let e = &effects[i];
        let (mut new_sext, mut new_reach) = (sext & !e.defs, reach & !e.defs);
        if let Some((d, need)) = e.sext {
            if sext & need == need {
                new_sext |= 1 << d;
            }
            if e.sxtw {
                new_reach |= 1 << d;
            }
        }
        (new_sext, new_reach)
    };
    let input = |out: &[(RegSet, RegSet)], i: usize| -> (RegSet, RegSet) {
        let jumps = jumps_to.get(&i).map_or(&[][..], |v| &v[..]);
        if i == 0 || (!falls[i] && jumps.is_empty()) {
            return (0, 0);
        }
        let from_prev = if falls[i] { out[i - 1] } else { (ALL_REGS, 0) };
        jumps.iter().fold(from_prev, |(s, r), &p| (s & out[p].0, r | out[p].1))
    };
    let mut out: Vec<(RegSet, RegSet)> = vec![(ALL_REGS, 0); len];
    let mut changed = true;
    while changed {
        changed = false;
        for i in 0..len {
            let new = transfer(i, input(&out, i));
            if new != out[i] {
                out[i] = new;
                changed = true;
            }
        }
    }
    let mut rewrote = false;
    for (i, &reads) in x_reads.iter().enumerate() {
        let k = start + i;
        if reads & targets == 0 || kinds[k] == LineKind::Nop {
            continue;
        }
        let (sext, reach) = input(&out, i);
        for a in (0..29u8).filter(|&a| reads & targets & sext & reach & (1 << a) != 0) {
            if let Some(new) = read_low_half(&lines[k], kinds[k], a, sext) {
                kinds[k] = classify_line(&new);
                lines[k] = new;
                rewrote = true;
            }
        }
    }
    rewrote
}

/// `line` reading the sign-extended register A's low half instead of xA
/// (see read_low_halves_of_sign_extended; `sext` the registers that are
/// sign-extended before it), or None.
fn read_low_half(line: &str, kind: LineKind, a: u8, sext: RegSet) -> Option<String> {
    let (mnemonic, ops) = split_insn(line)?;
    let p: Vec<&str> = ops.split(',').map(str::trim).collect();
    let new = match mnemonic {
        "cmp" | "cmn" => {
            (p.len() == 2 && p[1] == xreg_name(a) && p[0].starts_with('x') && gpr_operand(p[0]) != Some(a))
                .then(|| format!("    {} {}, {}, sxtw", mnemonic, p[0], wreg_name(a)))?
        }
        // Both factors sign-extended: a widening multiply of the low halves.
        "madd" | "msub" if p.len() == 4 => {
            let other = if p[1] == xreg_name(a) { p[2] } else if p[2] == xreg_name(a) { p[1] } else { return None };
            let o = gpr_operand(other).filter(|&o| other.starts_with('x') && o != a && sext & (1 << o) != 0)?;
            if !p[0].starts_with('x') || p[3] == xreg_name(a) || p[3] == xreg_name(o) {
                return None;
            }
            let fused = if mnemonic == "madd" { "smaddl" } else { "smsubl" };
            format!("    {} {}, {}, {}, {}", fused, p[0], wreg_name(a), wreg_name(o), p[3])
        }
        _ => {
            let first_is_dest = matches!(classify_access(line, kind), Access::Write { .. }) && !mnemonic.starts_with("str");
            rewrite_sxtw_use(mnemonic, ops, first_is_dest, a, a, &|_| None)?
        }
    };
    let new_kind = classify_line(&new);
    x_form_reads(&new, new_kind).is_some_and(|r| r & (1 << a) == 0).then_some(new)
}

/// Function boundaries: (start, end) line ranges of each function body.
fn function_ranges(lines: &[String], n: usize) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    let mut i = 0;
    while i < n {
        if !is_function_start(&lines[i]) {
            i += 1;
            continue;
        }
        let start = i + 1;
        let mut end = start;
        while end < n && !lines[end].trim_fast().starts_with(".size ") && !is_function_start(&lines[end]) {
            end += 1;
        }
        ranges.push((start, end));
        i = end;
    }
    ranges
}

/// GPRs live after every line (all registers outside analyzed functions).
fn live_out_all(lines: &[String], kinds: &[LineKind], n: usize) -> Vec<RegSet> {
    let mut live = vec![ALL_REGS; n];
    for (start, end) in function_ranges(lines, n) {
        if let Some((out, _)) = function_liveness(lines, kinds, start, end) {
            live[start..end].copy_from_slice(&out);
        }
    }
    live
}

fn dead_writes_in_function(lines: &[String], kinds: &mut [LineKind], start: usize, end: usize) -> bool {
    let mut changed = false;
    loop {
        let Some((live_out, deletable)) = function_liveness(lines, kinds, start, end) else { return changed };
        let mut removed = false;
        for idx in 0..live_out.len() {
            if let Some(d) = deletable[idx] {
                if live_out[idx] & (1 << d) == 0 {
                    kinds[start + idx] = LineKind::Nop;
                    removed = true;
                }
            }
        }
        if !removed {
            return changed;
        }
        changed = true;
    }
}

// Shared peephole string utilities -- see backend/peephole_common.rs
use crate::backend::peephole_common::{replace_source_reg_in_instruction, replace_whole_word};

// ── Global dead store elimination ────────────────────────────────────────────
//
// Scans the entire function to find stack slot offsets that are never loaded.
// Stores to such slots are dead and can be eliminated.
// This runs after global store forwarding, which may have converted many loads
// to register moves, leaving the original stores dead.

fn global_dead_store_elimination(lines: &[String], kinds: &mut [LineKind], n: usize) -> bool {
    // Safety check: if any instruction takes the address of sp (e.g., `add xN, sp, #off`),
    // stack slots could be accessed through pointers, so we must not eliminate any stores.
    // This is conservative but sound — it prevents miscompilation when arrays or structs
    // are allocated on the stack and passed by pointer to callees.
    for i in 0..n {
        if kinds[i] == LineKind::Nop {
            continue;
        }
        let trimmed = lines[i].trim_fast();
        // Check for address-of-sp patterns:
        // - `add xN, sp, #offset` (common for array/struct address)
        // - `mov xN, sp` (copying stack pointer)
        // - `sub xN, sp, #N` (stack address computation)
        if (trimmed.starts_with("add ") || trimmed.starts_with("sub ")) && trimmed.contains(", sp,") {
            return false;
        }
        if trimmed.starts_with("mov ") && trimmed.contains(", sp") {
            // Check it's actually "mov xN, sp" not "mov sp, xN"
            if let Some(rest) = trimmed.strip_prefix("mov ") {
                if let Some((_, src)) = rest.split_once(", ") {
                    if src.trim_fast() == "sp" {
                        return false;
                    }
                }
            }
        }
    }

    // Phase 1: Collect all (offset, size) byte ranges that are loaded from.
    // We must use byte-range overlap (not exact offset match) because a wide
    // store (e.g. `str x` at offset 16, 8 bytes) can be partially read by a
    // narrower load at a different offset (e.g. `ldr w` at offset 20, 4 bytes).
    let mut loaded_ranges: Vec<(i32, i32)> = Vec::new(); // (offset, size)
    for i in 0..n {
        match kinds[i] {
            LineKind::LoadSp { offset, is_word, .. } => {
                let size = if is_word { 4 } else { 8 };
                loaded_ranges.push((offset, size));
            }
            LineKind::LoadswSp { offset, .. } => {
                loaded_ranges.push((offset, 4));
            }
            _ => {
                // Check for loads in Other instructions (e.g., ldp, ldrb, ldrh, etc.)
                let trimmed = lines[i].trim_fast();
                let load_size = if trimmed.starts_with("ldp ") {
                    Some(16) // ldp loads two 8-byte registers
                } else if trimmed.starts_with("ldr x") || trimmed.starts_with("ldur x") {
                    Some(8)
                } else if trimmed.starts_with("ldr w") || trimmed.starts_with("ldur w") ||
                          trimmed.starts_with("ldrsw ") {
                    Some(4)
                } else if trimmed.starts_with("ldrh ") || trimmed.starts_with("ldrsh ") {
                    Some(2)
                } else if trimmed.starts_with("ldrb ") || trimmed.starts_with("ldrsb ") {
                    Some(1)
                } else if trimmed.starts_with("ldr ") || trimmed.starts_with("ldur ") {
                    Some(8) // default to 8 for unqualified ldr
                } else {
                    None
                };
                if let Some(sz) = load_size {
                    if trimmed.contains("[sp") {
                        if let Some(off) = extract_sp_offset(trimmed) {
                            loaded_ranges.push((off, sz));
                        }
                    }
                }
            }
        }
    }

    // Phase 2: Remove stores whose byte range does not overlap any load range
    let mut changed = false;
    for i in 0..n {
        if let LineKind::StoreSp { offset, is_word, .. } = kinds[i] {
            let store_size = if is_word { 4 } else { 8 };
            let overlaps_any_load = loaded_ranges.iter().any(|&(load_off, load_sz)| {
                // Two ranges [a, a+as) and [b, b+bs) overlap iff a < b+bs && b < a+as
                offset < load_off + load_sz && load_off < offset + store_size
            });
            if !overlaps_any_load {
                kinds[i] = LineKind::Nop;
                changed = true;
            }
        }
    }
    changed
}

/// Extract the numeric offset from an instruction containing `[sp, #N]` or `[sp]`.
fn extract_sp_offset(line: &str) -> Option<i32> {
    if let Some(start) = line.find("[sp") {
        let rest = &line[start..];
        if rest.starts_with("[sp]") {
            return Some(0);
        }
        if rest.starts_with("[sp, #") {
            let num_start = start + 6; // skip "[sp, #"
            let after = &line[num_start..];
            if let Some(end) = after.find(']') {
                return after[..end].parse::<i32>().ok();
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_store() {
        assert!(matches!(
            classify_line("    str x0, [sp, #16]"),
            LineKind::StoreSp { reg: 0, offset: 16, is_word: false }
        ));
        assert!(matches!(
            classify_line("    str w1, [sp, #24]"),
            LineKind::StoreSp { reg: 1, offset: 24, is_word: true }
        ));
    }

    #[test]
    fn test_classify_load() {
        assert!(matches!(
            classify_line("    ldr x0, [sp, #16]"),
            LineKind::LoadSp { reg: 0, offset: 16, is_word: false }
        ));
    }

    #[test]
    fn test_classify_loadsw() {
        assert!(matches!(
            classify_line("    ldrsw x0, [sp, #24]"),
            LineKind::LoadswSp { reg: 0, offset: 24 }
        ));
    }

    #[test]
    fn test_classify_move() {
        assert!(matches!(
            classify_line("    mov x14, x0"),
            LineKind::Move { dst: 14, src: 0, is_32bit: false }
        ));
    }

    #[test]
    fn test_classify_move_imm() {
        assert!(matches!(
            classify_line("    mov x0, #0"),
            LineKind::MoveImm { dst: 0 }
        ));
        assert!(matches!(
            classify_line("    mov x0, #-1"),
            LineKind::MoveImm { dst: 0 }
        ));
    }

    #[test]
    fn test_classify_branch() {
        assert_eq!(classify_line("    b .LBB1"), LineKind::Branch);
    }

    #[test]
    fn test_classify_cond_branch() {
        assert_eq!(classify_line("    b.ge .Lskip_0"), LineKind::CondBranch);
        assert_eq!(classify_line("    b.eq .LBB3"), LineKind::CondBranch);
    }

    #[test]
    fn test_classify_label() {
        assert_eq!(classify_line(".LBB1:"), LineKind::Label);
        assert_eq!(classify_line("sum_array:"), LineKind::Label);
    }

    #[test]
    fn test_classify_ret() {
        assert_eq!(classify_line("    ret"), LineKind::Ret);
    }

    #[test]
    fn test_classify_sxtw() {
        assert!(matches!(
            classify_line("    sxtw x0, w0"),
            LineKind::Sxtw { dst: 0, src: 0 }
        ));
    }

    #[test]
    fn test_adjacent_store_load_same_reg() {
        // A later reload into another register, after x0 changes, keeps the
        // store live (with nothing reading the slot, the store goes too).
        let input = "    str x0, [sp, #16]\n    ldr x0, [sp, #16]\n    add x0, x0, #1\n    ldr x2, [sp, #16]\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("str x0, [sp, #16]"));
        assert!(!result.contains("ldr x0, [sp, #16]"));
    }

    #[test]
    fn test_adjacent_store_load_diff_reg() {
        let input = "    str x0, [sp, #16]\n    ldr x1, [sp, #16]\n    ret\n";
        let result = peephole_optimize(input.to_string());
        // The load is replaced with mov, and then DSE removes the now-dead store
        // (no remaining loads from offset 16), leaving just the mov and ret.
        assert!(!result.contains("ldr x1, [sp, #16]"));
        assert!(result.contains("mov x1, x0"));
    }

    #[test]
    fn test_redundant_branch() {
        let input = "    cbz x0, .LBB1\n    b .LBB1\n.LBB1:\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(!result.contains("b .LBB1"));
        assert!(result.contains(".LBB1:"));
    }

    #[test]
    fn test_repeated_sxtw_becomes_copy() {
        let input = "    sxtw x10, w1\n    sxtw x11, w10\n    sxtw x10, w10\n    str x11, [x9]\n    str x10, [x8]\n";
        let result = peephole_optimize(input.to_string());
        assert!(!result.contains("sxtw x11, w10"), "{}", result);
        assert!(!result.contains("sxtw x10, w10"), "{}", result);
        assert!(result.contains("sxtw x10, w1"), "{}", result);
    }

    #[test]
    fn test_sxtw_kept_after_32bit_arithmetic_and_labels() {
        let input = "    cbz x0, .LBB1\n    sxtw x10, w1\n    add w10, w10, w2\n    sxtw x10, w10\n    sxtw x12, w1\n.LBB1:\n    sxtw x13, w12\n    str x10, [x9]\n    str x13, [x9]\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("sxtw x10, w10"), "32-bit add can overflow: {}", result);
        assert!(result.contains("sxtw x13, w12"), "state resets at labels: {}", result);
    }

    #[test]
    fn test_sxtw_of_clz_and_csel_removed() {
        let input = "    clz x0, x1\n    sxtw x0, w0\n    mov x1, #8\n    mov x2, #-8\n    csel x3, x1, x2, ne\n    sxtw x3, w3\n    str x0, [x9]\n    str x3, [x9]\n";
        let result = peephole_optimize(input.to_string());
        assert!(!result.contains("sxtw"), "{}", result);
    }

    #[test]
    fn test_bitwise_op_widened_instead_of_sxtw() {
        let input = "    sxtw x10, w1\n    sxtw x11, w2\n    orr w12, w10, w11\n    sxtw x12, w12\n    str x12, [x9]\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("orr x12, x10, x11"), "{}", result);
        assert!(!result.contains("sxtw x12"), "{}", result);
    }

    #[test]
    fn test_bitwise_op_not_widened_when_source_stays_live() {
        // x12 is read after the sxtw, and must keep its zero-extended upper half.
        let input = "    sxtw x10, w1\n    sxtw x11, w2\n    orr w12, w10, w11\n    sxtw x13, w12\n    str x12, [x9]\n    str x13, [x9]\n";
        let result = peephole_optimize(input.to_string());
        assert!(!result.contains("orr x12"), "{}", result);
        assert!(result.contains("sxtw x13, w12"), "{}", result);
    }

    #[test]
    fn test_adjacent_loads_paired() {
        let input = "    ldr x3, [x0, #192]\n    ldr x4, [x0, #200]\n    add x0, x3, x4\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("ldp x3, x4, [x0, #192]"), "{}", result);
        // Not when the first load replaces the base, nor across widths.
        let input = "    ldr x0, [x0]\n    ldr x4, [x0, #8]\n    add x0, x0, x4\n    ret\n";
        assert!(!peephole_optimize(input.to_string()).contains("ldp"));
        let input = "    ldr w3, [x0, #4]\n    ldr x4, [x0, #8]\n    add x0, x3, x4\n    ret\n";
        assert!(!peephole_optimize(input.to_string()).contains("ldp"));
        // Past an unrelated line; not past a store, nor one reading the
        // second load's register.
        let body = |mid: &str| format!("    ldr x3, [x0, #16]\n{}    ldr x4, [x0, #24]\n    add x0, x3, x4\n    add x0, x0, x5\n    ret\n", mid);
        let result = peephole_optimize(body("    eor x5, x5, x3\n"));
        assert!(result.contains("ldp x3, x4, [x0, #16]"), "{}", result);
        assert!(!peephole_optimize(body("    str x5, [x1]\n")).contains("ldp"));
        assert!(!peephole_optimize(body("    eor x5, x5, x4\n")).contains("ldp"));
        // The higher word first, past a halfword load (sqlite3BtreeIndexMoveto).
        let input = "    ldr x1, [x20, #104]\n    ldrh w12, [x20, #26]\n    ldr x0, [x20, #96]\n    add x0, x0, x1\n    add x0, x0, x12\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("ldp x0, x1, [x20, #96]"), "{}", result);
        // From the stack into temporaries; not into callee-saved registers.
        let input = "    ldr x3, [sp, #48]\n    ldr x4, [sp, #56]\n    add x0, x3, x4\n    ret\n";
        assert!(peephole_optimize(input.to_string()).contains("ldp x3, x4, [sp, #48]"));
        let input = "    ldr x20, [sp, #48]\n    ldr x21, [sp, #56]\n    add x0, x20, x21\n    ret\n";
        assert!(!peephole_optimize(input.to_string()).contains("ldp"));
    }

    #[test]
    fn test_compare_and_subtract_fused_when_dead_at_target() {
        let body = |target_reads: &str| format!(
            ".type f, %function\nf:\n    cmp w3, #5\n    b.lo LBB1\n    sub w3, w3, #5\n    mov w0, w3\n    ret\nLBB1:\n    mov w0, {}\n    ret\n", target_reads);
        let result = peephole_optimize(body("#0"));
        assert!(result.contains("subs w3, w3, #5"), "{}", result);
        assert!(!result.contains("cmp w3"), "{}", result);
        // The branch target reads w3: the original value must reach it (the
        // difference may still go to a register dead there).
        let result = peephole_optimize(body("w3"));
        assert!(!result.contains("subs w3"), "{}", result);
    }

    #[test]
    fn test_two_selects_on_one_condition_both_fused() {
        let input = "    mov x10, x0\n    str x1, [sp, #0]\n    ldrsb x11, [x10]\n    cmp w11, #108\n    cset x0, eq\n    mov x11, x0\n    sub x12, x10, #1\n    cmp x11, #0\n    csel x12, x12, x10, ne\n    mov x0, #7\n    mov x2, #7\n    mov x0, #1\n    mov x1, #1\n    cmp x11, #0\n    csel x11, x2, x1, ne\n    sub x12, x12, x10\n    mov x0, #100\n    mul x12, x12, x0\n    add x12, x12, x11\n    mov x0, x12\n    ret\n";
        let result = peephole_optimize(input.to_string());
        // The first select is fused while the second still reads x11; once the
        // copy into x11 goes the second is fused too, and the first keeps eq.
        assert!(result.contains("csel x12, x12, x0, eq"), "{}", result);
        assert!(result.contains("csel x11, x2, x1, eq"), "{}", result);
        assert!(!result.contains("cmp x"), "{}", result);
    }

    #[test]
    fn test_cset_condition_reused_by_csel() {
        let input = "    cmp w1, #2\n    cset x10, le\n    mov x2, #8\n    cmp x10, #0\n    csel x0, x2, x3, ne\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("csel x0, x2, x3, le"), "{}", result);
        assert!(!result.contains("cmp x10, #0"), "{}", result);
        // eq on the boolean is the inverted condition.
        let input = "    cmp w1, #2\n    cset x10, le\n    cmp x10, #0\n    csel x0, x2, x3, eq\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("csel x0, x2, x3, gt"), "{}", result);
    }

    #[test]
    fn test_cset_condition_not_reused_across_flag_writes() {
        // Another compare between the cset and the select: the first
        // compare moves past it, to the select.
        let input = "    cmp w1, #2\n    cset x10, le\n    cmp w1, #7\n    cset x11, eq\n    cmp x10, #0\n    csel x0, x2, x11, ne\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("cmp w1, #7\n    cset x11, eq\n    cmp w1, #2") && result.contains("csel x0, x2, x11, le"), "{}", result);
        // Not when that compare's code writes the first compare's register.
        let input = "    cmp w1, #2\n    cset x10, le\n    cmp w2, #7\n    cset x1, eq\n    cmp x10, #0\n    csel x0, x2, x1, ne\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("cmp x10, #0"), "{}", result);
        // A later reader of the flags from `cmp x10, #0`.
        let input = "    cmp w1, #2\n    cset x10, le\n    cmp x10, #0\n    csel x0, x2, x3, ne\n    b.ne .LBB1\n    ret\n.LBB1:\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("cmp x10, #0"), "{}", result);
    }

    #[test]
    fn test_leaf_frame_omitted() {
        let frame = ".type f, %function\nf:\n.cfi_startproc\n    stp x29, x30, [sp, #-16]!\n    .cfi_def_cfa_offset 16\n    .cfi_offset x29, -16\n    .cfi_offset x30, -8\n    mov x29, sp\n    .cfi_def_cfa_register x29\n";
        let tail = "    ldp x29, x30, [sp], #16\n    ret\n.cfi_endproc\n.size f, .-f\n";
        let leaf = format!("{}    add x0, x0, x1\n{}", frame, tail);
        let result = peephole_optimize(leaf);
        assert!(!result.contains("x29") && !result.contains("cfa"), "{}", result);
        assert!(result.contains("add x0, x0, x1") && result.contains("ret"), "{}", result);
        // Calls and stack accesses keep the frame (a call returning straight
        // into the epilogue becomes a tail call; see convert_tail_calls).
        for body in ["    bl g\n    add x0, x0, #1\n", "    str x0, [sp, #8]\n", "    mov x0, x30\n"] {
            let result = peephole_optimize(format!("{}{}{}", frame, body, tail));
            assert!(result.contains("stp x29, x30") && result.contains("ldp x29, x30"), "{}", result);
        }
        // A larger frame whose slots nothing uses goes too; mismatched sizes stay.
        let big = frame.replace("#-16]!", "#-128]!").replace("offset 16", "offset 128")
            .replace("x29, -16", "x29, -128").replace("x30, -8", "x30, -120");
        let result = peephole_optimize(format!("{}    add x0, x0, x1\n{}", big, tail.replace("#16", "#128")));
        assert!(!result.contains("x29") && !result.contains("cfa"), "{}", result);
        let result = peephole_optimize(format!("{}    add x0, x0, x1\n{}", big, tail));
        assert!(result.contains("stp x29, x30"), "{}", result);
    }

    /// A leaf function around the given lines.
    fn frame(body: &str) -> String {
        format!(".globl f\n.type f, %function\nf:\n.cfi_startproc\n{body}    ret\n.cfi_endproc\n.size f, .-f\n")
    }

    #[test]
    fn test_scaled_index_folds_once() {
        // The doubled index folds into the load; the store after it has its
        // own index, which must not pick up the deleted add.
        let asm = frame("    add x11, x0, x0\n    ldrh w21, [x13, x11]\n    add x12, x12, x9\n    strh w21, [x12]\n");
        let result = peephole_optimize(asm);
        assert!(result.contains("ldrh w21, [x13, x0, lsl #1]"), "{}", result);
        assert!(!result.contains("[x12, x0, lsl #1]") && !result.contains("add x11"), "{}", result);
        // In place, and not when the size does not match the shift.
        let result = peephole_optimize(frame("    add x10, x10, x10\n    ldrh w1, [x2, x10]\n    mov x0, x1\n"));
        assert!(result.contains("ldrh w1, [x2, x10, lsl #1]") && !result.contains("add x10"), "{}", result);
        let result = peephole_optimize(frame("    add x10, x3, x3\n    ldr w1, [x2, x10]\n    mov x0, x1\n"));
        assert!(result.contains("add x10, x3, x3"), "{}", result);
    }

    #[test]
    fn test_constant_built_once() {
        let asm = frame("    movz x0, #985\n    movk x0, #1, lsl #16\n    mul w10, w10, w0\n    movz x0, #985\n    movk x0, #1, lsl #16\n    add w10, w10, w0\n    mov x0, x10\n");
        let result = peephole_optimize(asm);
        assert_eq!(result.matches("movz x0, #985").count(), 1, "{}", result);
        assert!(result.contains("madd") && result.contains("w0, w0"), "{}", result);
        // Not when the register changed in between.
        let asm = frame("    movz x0, #985\n    movk x0, #1, lsl #16\n    add x0, x0, x1\n    str x0, [x3]\n    movz x0, #985\n    movk x0, #1, lsl #16\n    add x0, x0, x2\n");
        assert_eq!(peephole_optimize(asm).matches("movz x0, #985").count(), 2);
    }

    #[test]
    fn test_zero_into_select_and_extensions_dropped() {
        let asm = frame("    cmp w13, w10\n    sub w13, w13, w10\n    mov w13, w13\n    mov x9, #0\n    csel x5, x13, x9, hs\n    and x5, x5, #0xffff\n    strh w5, [x11]\n");
        let result = peephole_optimize(asm);
        assert!(result.contains("csel x5, x13, xzr, hs"), "{}", result);
        assert!(!result.contains("mov w13, w13") && !result.contains("#0xffff") && !result.contains("mov x9"), "{}", result);
        // A zero extension of a value not just written in 32 bits stays.
        let result = peephole_optimize(frame("    add x13, x13, x10\n    mov w13, w13\n    mov x0, x13\n"));
        assert!(result.contains("mov w") || result.contains("uxtw"), "{}", result);
    }

    #[test]
    fn test_leaf_frame_record_dropped() {
        let frame = ".type f, %function\nf:\n.cfi_startproc\n    stp x29, x30, [sp, #-48]!\n    .cfi_def_cfa_offset 48\n    .cfi_offset x29, -48\n    .cfi_offset x30, -40\n    mov x29, sp\n    .cfi_def_cfa_register x29\n";
        let body = "    add x1, sp, #32\n    ldr x20, [x1]\n    add x0, x20, x21\n";
        let tail = "    ldp x29, x30, [sp], #48\n    ret\n.cfi_endproc\n.size f, .-f\n";
        // Saves right above the record: the first save takes the sp update.
        let saves = "    stp x20, x21, [sp, #16]\n";
        let restores = "    ldp x20, x21, [sp, #16]\n";
        let result = peephole_optimize(format!("{frame}{saves}{body}{restores}{tail}"));
        assert!(!result.contains("x29") && !result.contains("x30"), "{}", result);
        assert!(result.contains("stp x20, x21, [sp, #-32]!") && result.contains("ldp x20, x21, [sp], #32"), "{}", result);
        assert!(result.contains("add x1, sp, #16") && result.contains(".cfi_def_cfa_offset 32"), "{}", result);
        // No save there: the record's stp and ldp become sp updates.
        let result = peephole_optimize(format!("{frame}{body}{tail}"));
        assert!(result.contains("sub sp, sp, #32") && result.contains("add sp, sp, #32"), "{}", result);
        assert!(!result.contains("x29"), "{}", result);
        // A call, or a read of the record, keeps it.
        for extra in ["    bl g\n", "    ldr x0, [sp, #8]\n", "    mov x0, x29\n"] {
            let result = peephole_optimize(format!("{frame}{saves}{body}{extra}{restores}{tail}"));
            assert!(result.contains("stp x29, x30") && result.contains("ldp x29, x30"), "{}", result);
        }
    }

    /// `ldr x20, [sp], #256` does not assemble: past 255 a lone save stays a
    /// store, with the record's stp and ldp as sp updates. A pair reaches further.
    #[test]
    fn test_leaf_frame_record_post_index_range() {
        let f = |size: usize, save: &str, restore: &str| {
            peephole_optimize(format!(
                ".type f, %function\nf:\n.cfi_startproc\n    stp x29, x30, [sp, #-{size}]!\n    .cfi_def_cfa_offset {size}\n    .cfi_offset x29, -{size}\n    .cfi_offset x30, -{}\n    mov x29, sp\n    .cfi_def_cfa_register x29\n{save}    add x1, sp, #32\n    ldr x20, [x1]\n    add x0, x20, x21\n{restore}    ldp x29, x30, [sp], #{size}\n    ret\n.cfi_endproc\n.size f, .-f\n",
                size - 8))
        };
        let lone = ("    str x20, [sp, #16]\n", "    ldr x20, [sp, #16]\n");
        let result = f(272, lone.0, lone.1);
        assert!(!result.contains("[sp], #256") && !result.contains("x29"), "{}", result);
        assert!(result.contains("sub sp, sp, #256") && result.contains("add sp, sp, #256"), "{}", result);
        assert!(result.contains("str x20, [sp]") || result.contains("str x20, [sp, #0]"), "{}", result);
        let result = f(256, lone.0, lone.1);
        assert!(result.contains("ldr x20, [sp], #240"), "{}", result);
        let result = f(272, "    stp x20, x21, [sp, #16]\n", "    ldp x20, x21, [sp, #16]\n");
        assert!(result.contains("ldp x20, x21, [sp], #256"), "{}", result);
    }

    #[test]
    fn test_w_copy_feeds_32bit_store() {
        // Only the low half is stored: store w13 directly.
        let input = ".type f, %function\nf:\n    sxtw x0, w13\n    mov w0, w0\n    str w0, [x14]\n    ret\n.size f, .-f\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("str w13, [x14]"), "{}", result);
        // x0 itself stays live for the return value, so only the sxtw goes.
        assert!(!result.contains("sxtw x0"), "{}", result);
    }

    #[test]
    fn test_w_copy_stops_at_64bit_read() {
        let input = ".type f, %function\nf:\n    sxtw x0, w13\n    str x0, [x14]\n    str w0, [x15]\n    ret\n.size f, .-f\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("sxtw x0, w13") && result.contains("str x0, [x14]"), "{}", result);
    }

    #[test]
    fn test_shift_folded_into_operand() {
        let input = ".type f, %function\nf:\n    lsl w11, w0, #6\n    orr w13, w12, w11\n    str w13, [x14]\n    ret\n.size f, .-f\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("orr w13, w12, w0, lsl #6"), "{}", result);
        assert!(!result.contains("lsl w11"), "{}", result);
        // Not when the shifted value is used again, or for sub with the shift first.
        let input = ".type f, %function\nf:\n    lsl x11, x0, #3\n    add x13, x12, x11\n    str x13, [x14]\n    str x11, [x15]\n    ret\n.size f, .-f\n";
        assert!(peephole_optimize(input.to_string()).contains("lsl x11, x0, #3"));
        let input = ".type f, %function\nf:\n    lsl x11, x0, #3\n    sub x13, x11, x12\n    str x13, [x14]\n    ret\n.size f, .-f\n";
        assert!(peephole_optimize(input.to_string()).contains("lsl x11, x0, #3"));
    }

    #[test]
    fn test_constant_rebuilt_after_unknown_write() {
        // `adc` is not in the line model: x1 may have changed, so the second
        // `mov x1, #0` stays (pr85095's high word read as 0).
        let input = ".type f, %function\nf:\n    mov x1, #0\n    str x1, [sp, #8]\n    adc x1, x3, x5\n    str x1, [sp, #40]\n    mov x1, #0\n    str x1, [sp, #64]\n    ldr x3, [sp, #40]\n    eor x0, x3, x1\n    ret\n.size f, .-f\n";
        let result = peephole_optimize(input.to_string());
        assert_eq!(result.matches("mov x1, #0").count(), 2, "{}", result);
        assert!(result.contains("ldr x3, [sp, #40]") || result.contains("mov x3, x"), "{}", result);
        assert!(!result.contains("eor x0, x1, x1"), "{}", result);
    }

    #[test]
    fn test_held_slot_reload_forwarded() {
        let body = |mid: &str| format!(
            ".type f, %function\nf:\n    ldr x0, [sp, #40]\n    str w0, [sp, #48]\n{}    ldr x0, [sp, #40]\n    ldr x2, [sp, #40]\n    add x0, x0, x2\n    ldr w1, [sp, #48]\n    add x0, x0, x1\n    ret\n.size f, .-f\n", mid);
        let result = peephole_optimize(body(""));
        assert_eq!(result.matches("ldr x0, [sp, #40]").count(), 1, "{}", result);
        assert!(!result.contains("ldr x2, [sp, #40]") && !result.contains("ldr w1, [sp, #48]"), "{}", result);
        // A store through a pointer may write the slot; a call clobbers the
        // register; so does a write of it.
        for mid in ["    str x5, [x1]\n", "    bl g\n", "    ldr x0, [x6]\n"] {
            let result = peephole_optimize(body(mid));
            assert_eq!(result.matches("ldr x0, [sp, #40]").count(), 2, "{}: {}", mid, result);
        }
    }

    #[test]
    fn test_store_over_is_only_looked_for_nearby() {
        // Later passes drop the store anyway, so this runs the pass alone.
        // Each line after the first store counts against the limit.
        let first_store_goes = |between: usize| {
            let mut lines = vec!["    str x1, [sp, #16]".to_string()];
            lines.extend(std::iter::repeat_n("    add x2, x2, #1".to_string(), between));
            lines.push("    str x3, [sp, #16]".to_string());
            let mut kinds: Vec<LineKind> = lines.iter().map(|l| classify_line(l)).collect();
            let n = lines.len();
            eliminate_adjacent_store_load(&mut lines, &mut kinds, n);
            kinds[0] == LineKind::Nop
        };
        assert!(first_store_goes(MAX_STORE_OVER_SCAN - 1));
        assert!(!first_store_goes(MAX_STORE_OVER_SCAN));
    }

    #[test]
    fn test_store_over_kept_when_a_load_may_read_the_slot() {
        // The slot's address went to a call that kept it in x11's source:
        // the load through x11 between the stores reads the first one.
        let input = ".type f, %function\nf:\n    stp x29, x30, [sp, #-32]!\n    mov x29, sp\n    add x0, sp, #16\n    bl g\n    ldr x11, [x19]\n    ldr w0, [sp, #16]\n    add w1, w0, #1\n    str w1, [sp, #16]\n    ldr w2, [x11]\n    add w3, w0, #2\n    str w3, [sp, #16]\n    add w0, w2, w3\n    ldp x29, x30, [sp], #32\n    ret\n.size f, .-f\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("str w1, [sp, #16]"), "{}", result);
        // A store through a pointer between them reads nothing: still dropped.
        let input = input.replace("ldr w2, [x11]", "str w0, [x11]").replace("add w0, w2, w3", "add w0, w0, w3");
        let result = peephole_optimize(input);
        assert!(!result.contains("str w1, [sp, #16]"), "{}", result);
    }

    #[test]
    fn test_held_slot_store_back_dropped() {
        // A phi's copies through temporaries, sources and destinations
        // sharing slots (sqlite3VdbeExec's dispatch latch).
        let body = |mid: &str| format!(
            ".type f, %function\nf:\n.LBB1:\n    ldr x11, [sp, #1384]\n    ldr x0, [sp, #1376]\n    add x26, x26, #24\n{}    str x0, [sp, #1376]\n    str x11, [sp, #1384]\n    add x23, x23, #1\n    ldrb w10, [x26]\n    cbnz w10, .LBB1\n    ret\n.size f, .-f\n", mid);
        let result = peephole_optimize(body(""));
        assert!(!result.contains("str x0, [sp, #1376]") && !result.contains("str x11, [sp, #1384]"), "{}", result);
        // Not after a store through a pointer (it may write the slot), nor
        // after the register is written.
        for mid in ["    str x5, [x1]\n", "    add x0, x0, #1\n"] {
            let result = peephole_optimize(body(mid));
            assert!(result.contains("str x0, [sp, #1376]"), "{}: {}", mid, result);
        }
    }

    #[test]
    fn test_doubling_folded_into_operand() {
        // A halfword table entry read and written through base + 2h.
        let body = |after: &str| format!(
            ".type f, %function\nf:\n    add x10, x10, x10\n    add x14, x14, x10\n    ldrh w11, [x14]\n    strh w12, [x14]\n{}    mov x0, x11\n    ret\n.size f, .-f\n", after);
        let result = peephole_optimize(body(""));
        assert!(result.contains("add x14, x14, x10, lsl #1"), "{}", result);
        assert!(!result.contains("add x10, x10, x10"), "{}", result);
        // The doubled value is read again.
        let result = peephole_optimize(body("    str x10, [x15]\n"));
        assert!(result.contains("add x10, x10, x10"), "{}", result);
    }

    #[test]
    fn test_index_folded_into_load_and_store() {
        let input = ".type f, %function\nf:\n    add x15, x4, x3, lsl #3\n    ldr x10, [x15]\n    add x9, x4, x3, lsl #2\n    str w10, [x9]\n    add x9, x4, x3\n    ldrb w11, [x9]\n    mov x0, x11\n    ret\n.size f, .-f\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("ldr x10, [x4, x3, lsl #3]"), "{}", result);
        assert!(result.contains("str w10, [x4, x3, lsl #2]"), "{}", result);
        assert!(result.contains("ldrb w0, [x4, x3]") || result.contains("ldrb w11, [x4, x3]"), "{}", result);
        assert!(!result.contains("add x"), "{}", result);
    }

    #[test]
    fn test_index_not_folded_with_wrong_scale_or_live_address() {
        // lsl #3 does not match a 4-byte access.
        let input = ".type f, %function\nf:\n    add x15, x4, x3, lsl #3\n    ldr w10, [x15]\n    mov x0, x10\n    ret\n.size f, .-f\n";
        assert!(peephole_optimize(input.to_string()).contains("add x15, x4, x3, lsl #3"));
        // The address is used again afterwards.
        let input = ".type f, %function\nf:\n    add x15, x4, x3\n    ldr x10, [x15]\n    str x10, [x15, #8]\n    ret\n.size f, .-f\n";
        assert!(peephole_optimize(input.to_string()).contains("add x15, x4, x3"));
    }

    #[test]
    fn test_index_folded_across_neon_ops() {
        // NEON arithmetic reads no GPR, so x11 is dead after the load.
        let input = ".type f, %function\nf:\n    add x11, x4, x3\n    ldr d0, [x11]\n    ushr v28.8b, v0.8b, #1\n    add x11, x5, x3\n    ldr d1, [x11]\n    add v28.8b, v28.8b, v1.8b\n    str d28, [x6]\n    ret\n.size f, .-f\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("ldr d0, [x4, x3]") && result.contains("ldr d1, [x5, x3]"), "{}", result);
        assert!(!result.contains("add x11"), "{}", result);
    }

    #[test]
    fn test_sign_extension_with_dead_upper_half_removed() {
        // Only w reads (a compare, a store, a shift amount) on every path.
        let f = |tail: &str| format!(".type f, %function\nf:\n    add w12, w7, w12\n    sxtw x12, w12\n    cmp w12, #5\n    b.ne .LBB1\n    str w12, [x0]\n.LBB1:\n{tail}    ret\n.size f, .-f\n");
        let result = peephole_optimize(f("    lsl x3, x4, x12\n    str x3, [x0]\n"));
        assert!(!result.contains("sxtw"), "{}", result);
        // An x read on one path keeps it: the value itself.
        assert!(peephole_optimize(f("    str x12, [x0]\n")).contains("sxtw x12, w12"));
        // Not an index, which reads the low half extended instead
        // (read_low_halves_of_sign_extended).
        let result = peephole_optimize(f("    ldr x1, [x2, x12, lsl #3]\n    str x1, [x0]\n"));
        assert!(result.contains("[x2, w12, sxtw #3]") && !result.contains("sxtw x12"), "{}", result);
        // As does a call argument.
        let input = ".type f, %function\nf:\n    add w1, w7, w1\n    sxtw x1, w1\n    bl g\n    ret\n.size f, .-f\n";
        assert!(peephole_optimize(input.to_string()).contains("sxtw x1, w1"));
    }

    /// A loop counter re-extended on every iteration and read as an index
    /// across the back edge: the index reads its low half, and the sxtw goes.
    /// Not when a path brings a value that is not sign-extended.
    #[test]
    fn test_loop_index_reads_low_half() {
        let f = |init: &str| format!(".type f, %function\nf:\n    {init}\n.LBB1:\n    str x12, [x23, x0, lsl #3]\n    add w0, w0, #1\n    sxtw x0, w0\n    cmp x20, x11\n    b.lo .LBB1\n    str w0, [x2]\n    mov x0, #0\n    ret\n.size f, .-f\n");
        let result = peephole_optimize(f("ldrsw x0, [x1]"));
        assert!(result.contains("str x12, [x23, w0, sxtw #3]") && !result.contains("sxtw x0"), "{}", result);
        let result = peephole_optimize(f("ldr x0, [x1]"));
        assert!(result.contains("[x23, x0, lsl #3]") && result.contains("sxtw x0, w0"), "{}", result);
        // A compare and a multiply-add of two such values.
        let g = ".type g, %function\ng:\n    ldrsw x9, [x1]\n    ldrsw x0, [x2]\n.LBB1:\n    cmp x20, x0\n    madd x3, x0, x9, x3\n    add w0, w0, #1\n    sxtw x0, w0\n    b.lo .LBB1\n    str x3, [x2]\n    mov x0, #0\n    ret\n.size g, .-g\n";
        let result = peephole_optimize(g.to_string());
        assert!(result.contains("cmp x20, w0, sxtw") && result.contains("smaddl x3, w0, w9, x3") && !result.contains("sxtw x0"), "{}", result);
    }

    /// `cset` then code that leaves the flags alone, then `cbnz|cbz` of the
    /// cset's register: a conditional branch on the flags.
    #[test]
    fn test_cset_tested_by_branch_becomes_conditional_branch() {
        let f = |mid: &str, br: &str| format!(".type f, %function\nf:\n    cmp x0, x9\n    cset x6, lo\n{mid}    {br} w6, .LBB2\n    mov x0, #1\n    ret\n.LBB2:\n    mov x0, #2\n    ret\n.size f, .-f\n");
        let mid = "    ldr x9, [x1, #8]\n    add x5, x9, #4\n    str x5, [x2]\n";
        let result = peephole_optimize(f(mid, "cbnz"));
        assert!(result.contains("b.lo .LBB2") && !result.contains("cset") && !result.contains("cbnz"), "{}", result);
        let result = peephole_optimize(f(mid, "cbz"));
        assert!(result.contains("b.hs .LBB2") && !result.contains("cset"), "{}", result);
        // Not across a flag write, nor a write of the register.
        for mid in ["    cmn x5, #1\n    csinc x7, x3, x4, eq\n    str x7, [x2]\n", "    ldr x6, [x1]\n"] {
            let result = peephole_optimize(f(mid, "cbnz"));
            assert!(!result.contains("b.lo"), "{mid}{}", result);
        }
    }

    /// lz_compress's hash and match loop: a little-endian byte pair is one
    /// halfword load, a 64-bit multiply truncated to 32 bits is a 32-bit
    /// multiply, an unsigned bound of 2^16 - 1 is a shift and cbnz, and a
    /// compare of a just-zeroed counter is a cbz of the bound.
    #[test]
    fn test_lz_loop_folds() {
        let body = "    ldrb w13, [x11]\n    ldrb w14, [x11, #1]\n    orr x13, x13, x14, lsl #8\n    mul x13, x13, x2\n    mov w13, w13\n    lsr x13, x13, #18\n    str x13, [x3]\n    sub x6, x20, x12\n    mov x9, #65535\n    cmp x6, x9\n    b.hi .LBB2\n    mov x10, #0\n    cmp x10, x5\n    b.hs .LBB2\n    str x10, [x4]\n    mov x0, #1\n    ret\n.LBB2:\n    mov x0, #2\n    ret\n";
        let result = peephole_optimize(format!(".type f, %function\nf:\n{body}.size f, .-f\n"));
        assert!(result.contains("ldrh w14, [x11]") && !result.contains("ldrb") && !result.contains("rev16"), "{}", result);
        assert!(result.contains("mul w13, w14, w2"), "{}", result);
        assert!(!result.contains("mov w13, w13"), "{}", result);
        assert!(result.contains("lsr x9, x6, #16") && result.contains("cbnz x9, .LBB2") && !result.contains("#65535"), "{}", result);
        assert!(result.contains("cbz x5, .LBB2") && !result.contains("cmp x10"), "{}", result);
    }

    #[test]
    fn test_and_compare_zero_becomes_tst() {
        let body = |br: &str, after: &str| format!(".type f, %function\nf:\n    and x11, x11, x12\n    cmp x11, #0\n    {br} .LBB2\n    ldr x11, [x0]\n{after}    ret\n.LBB2:\n    mov x0, #1\n    ret\n.size f, .-f\n");
        let result = peephole_optimize(body("b.ne", ""));
        assert!(result.contains("tst x11, x12") && !result.contains("cmp x11"), "{}", result);
        // Not for a carry test, nor when the flags are read again.
        assert!(peephole_optimize(body("b.hs", "")).contains("cmp x11, #0"));
        assert!(peephole_optimize(body("b.ne", "    cset x0, hi\n")).contains("cmp x11, #0"));
    }

    #[test]
    fn test_mask_folds_into_register_compare() {
        let f = |cmp: &str, cc: &str| ret_x0(&format!("    add x10, x12, #1\n    strh w10, [x20, #86]\n    and x10, x10, #0xffff\n    ldrh w13, [x11, #24]\n    {cmp}\n    b.{cc} .LBB1\n    mov x0, #1\n    ret\n.LBB1:\n    mov x0, #2\n"));
        // The mask second: extended in place.
        let result = peephole_optimize(f("cmp w13, w10", "hi"));
        assert!(result.contains("cmp w13, w10, uxth") && result.contains("b.hi .LBB1") && !result.contains("and x10"), "{}", result);
        // The mask first: operands swapped, the condition mirrored.
        let result = peephole_optimize(f("cmp w10, w13", "lt"));
        assert!(result.contains("cmp w13, w10, uxth") && result.contains("b.gt .LBB1"), "{}", result);
        // Not when the masked value is read again.
        let body = "    and x10, x10, #0xffff\n    cmp w13, w10\n    b.hi .LBB1\n    mov x0, x10\n    ret\n.LBB1:\n    mov x0, #2\n";
        assert!(peephole_optimize(ret_x0(body)).contains("and x10, x10, #0xffff"));
    }

    #[test]
    fn test_overflow_test_is_the_flag() {
        let run = |body: &str| peephole_optimize(ret_x0(&format!("{body}    str x13, [x20, #16]\n    mov x0, #0\n    ret\n.LBB9:\n    mov x0, #1\n")));
        let add = "    add x13, x12, x11\n    eor x12, x13, x12\n    eor x11, x13, x11\n    and x12, x12, x11\n    asr x12, x12, #63\n    tbnz w12, #0, .LBB9\n";
        let result = run(add);
        assert!(result.contains("adds x13, x12, x11") && result.contains("b.vs .LBB9") && !result.contains("eor") && !result.contains("asr"), "{}", result);
        let sub = "    sub x13, x12, x11\n    eor x11, x12, x11\n    eor x10, x13, x12\n    and x11, x11, x10\n    asr x11, x11, #63\n    tbz w11, #0, .LBB9\n";
        let result = run(sub);
        assert!(result.contains("subs x13, x12, x11") && result.contains("b.vc .LBB9") && !result.contains("eor"), "{}", result);
        // 32-bit.
        let result = run("    add w13, w12, w11\n    eor w12, w13, w12\n    eor w11, w13, w11\n    and w12, w12, w11\n    asr w12, w12, #31\n    tbnz w12, #0, .LBB9\n");
        assert!(result.contains("adds w13, w12, w11") && result.contains("b.vs"), "{}", result);
        // The sign bit extracted, then branched on or kept as the value.
        let result = run("    add x13, x12, x11\n    eor x12, x13, x12\n    eor x11, x13, x11\n    and x12, x12, x11\n    ubfx x12, x12, #63, #1\n    cbz w12, .LBB9\n");
        assert!(result.contains("adds x13, x12, x11") && result.contains("b.vc .LBB9") && !result.contains("ubfx"), "{}", result);
        let result = run("    add x13, x12, x11\n    eor x12, x13, x12\n    eor x11, x13, x11\n    and x12, x12, x11\n    ubfx x14, x12, #63, #1\n    str x14, [x20]\n");
        assert!(result.contains("adds x13, x12, x11") && result.contains("cset w14, vs") && !result.contains("eor"), "{}", result);
        // Not a subtract's add-shaped test, nor when the second eor reads the
        // first's result, nor with an intermediate still read.
        let keep = [
            "    sub x13, x12, x11\n    eor x12, x13, x12\n    eor x11, x13, x11\n    and x12, x12, x11\n    asr x12, x12, #63\n    tbnz w12, #0, .LBB9\n",
            "    add x13, x12, x11\n    eor x11, x13, x11\n    eor x10, x13, x11\n    and x12, x11, x10\n    asr x12, x12, #63\n    tbnz w12, #0, .LBB9\n",
            "    add x13, x12, x11\n    eor x12, x13, x12\n    eor x11, x13, x11\n    and x12, x12, x11\n    asr x12, x12, #63\n    tbnz w12, #0, .LBB9\n    str x11, [x20]\n",
        ];
        for body in keep {
            assert!(!run(body).contains("b.v"), "{}", run(body));
        }
    }

    #[test]
    fn test_halving_rounds_with_the_sign_bit() {
        let result = peephole_optimize(ret_x0("    asr x12, x0, #63\n    add x0, x0, x12, lsr #63\n    asr x0, x0, #1\n"));
        assert!(result.contains("add x0, x0, x0, lsr #63") && !result.contains("#63\n    add"), "{}", result);
        let result = peephole_optimize(ret_x0("    asr w12, w0, #31\n    add w0, w0, w12, lsr #31\n    asr w0, w0, #1\n"));
        assert!(result.contains("add w0, w0, w0, lsr #31"), "{}", result);
        // Not when the sign mask is read again.
        let result = peephole_optimize(ret_x0("    asr x12, x0, #63\n    add x0, x0, x12, lsr #63\n    str x12, [x1]\n"));
        assert!(result.contains("asr x12, x0, #63"), "{}", result);
        // An arithmetic shift then a low mask is a field extract.
        let result = peephole_optimize(ret_x0("    asr x13, x13, #4\n    and x0, x13, #0xff\n"));
        assert!(result.contains("ubfx w0, w13, #4, #8"), "{}", result);
    }

    #[test]
    fn test_bit_test_set_is_an_extract() {
        let run = |body: &str| peephole_optimize(ret_x0(&format!("{body}    str x0, [x9]\n    str x26, [x9, #8]\n")));
        let result = run("    tst w26, #4\n    cset x0, ne\n");
        assert!(result.contains("ubfx w0, w26, #2, #1") && !result.contains("cset"), "{}", result);
        // Bit 0, then masked to a byte it already fits: one and, written
        // straight to the mask's register.
        let result = run("    tst w26, #1\n    cset x0, ne\n    and x26, x0, #0xff\n    mov x0, #3\n");
        assert!(result.contains("and w26, w26, #1") && !result.contains("0xff") && !result.contains("cset"), "{}", result);
        // Not for eq, nor when the flags are read again.
        assert!(run("    tst w26, #4\n    cset x0, eq\n").contains("cset x0, eq"));
        assert!(run("    tst w26, #4\n    cset x0, ne\n    csel x1, x2, x3, ne\n    str x1, [x9, #16]\n").contains("cset x0, ne"));
    }

    #[test]
    fn test_mask_of_narrow_value_goes() {
        let run = |body: &str| peephole_optimize(ret_x0(&format!("{body}    str x10, [x9]\n    str x11, [x9, #8]\n")));
        let result = run("    ldrb w10, [x1]\n    and x10, x10, #15\n    and x10, x10, #0xff\n");
        assert!(result.contains("and x10, x10, #15") && !result.contains("0xff"), "{}", result);
        let result = run("    ldrh w11, [x1]\n    uxth w10, w11\n");
        assert!(!result.contains("uxth"), "{}", result);
        // Bits the mask clears are kept: and #0x1ff then #0xff, a 32-bit
        // load under a halfword mask.
        assert!(run("    ldrh w10, [x1]\n    and x10, x10, #0x1ff\n    and x10, x10, #0xff\n").contains("#0xff"));
        assert!(run("    ldr w10, [x1]\n    and x10, x10, #0xffff\n").contains("#0xffff"));
        // Not past a label.
        assert!(run("    cbz x2, .LBB3\n    ldrb w10, [x1]\n.LBB3:\n    and x10, x10, #0xff\n").contains("#0xff"));
    }

    #[test]
    fn test_neighbouring_stores_pair() {
        let run = |body: &str| peephole_optimize(ret_x0(&format!("{body}    bl g\n    ldr x0, [sp, #48]\n    ldr x1, [sp, #56]\n    ldr x2, [x9]\n")));
        // To the stack, in either order, with an unrelated line between.
        let result = run("    str x3, [sp, #56]\n    add x4, x4, #1\n    str x5, [sp, #48]\n");
        assert!(result.contains("stp x5, x3, [sp, #48]") && !result.contains("str x3"), "{}", result);
        // Through a register, 32-bit, the zero register included.
        let result = run("    str wzr, [x9, #8]\n    str w6, [x9, #12]\n");
        assert!(result.contains("stp wzr, w6, [x9, #8]"), "{}", result);
        // Not past a load or a write of the first register, nor a callee-saved
        // register, nor an offset stp cannot encode.
        let keep = [
            "    str x3, [sp, #48]\n    ldr x7, [x8]\n    str x5, [sp, #56]\n",
            "    str x3, [sp, #48]\n    add x3, x3, #1\n    str x5, [sp, #56]\n",
            "    str x19, [sp, #48]\n    str x5, [sp, #56]\n",
            "    str x3, [x9, #600]\n    str x5, [x9, #608]\n",
        ];
        for body in keep {
            assert!(!run(body).contains("stp x3") && !run(body).contains("stp x19"), "{}", run(body));
        }
    }

    #[test]
    fn test_big_endian_byte_pair_is_one_halfword_load() {
        let run = |body: &str| peephole_optimize(ret_x0(body));
        let result = run("    ldrb w11, [x10, #2]\n    ldrb w20, [x10, #3]\n    orr x20, x20, x11, lsl #8\n    str x20, [x1]\n");
        assert!(result.contains("ldrh w20, [x10, #2]") && result.contains("rev16 w20, w20") && !result.contains("ldrb"), "{}", result);
        // An odd offset (assembled as the unscaled ldurh).
        let result = run("    ldrb w11, [x10, #5]\n    ldrb w20, [x10, #6]\n    orr x20, x20, x11, lsl #8\n    str x20, [x1]\n");
        assert!(result.contains("ldrh w20, [x10, #5]"), "{}", result);
        // A signed high byte: sign-extended halfword.
        let result = run("    ldrb w12, [x1]\n    sxtb x12, w12\n    ldrb w13, [x1, #1]\n    orr x12, x13, x12, lsl #8\n    str x12, [x11]\n");
        assert!(result.contains("ldrh w13, [x1]") && result.contains("rev16 w13, w13") && result.contains("sxth x12, w13"), "{}", result);
        // Loaded signed (OP_Column's 2-byte integer read through a signed
        // char), either load first.
        let result = run("    ldrsb x11, [x27]\n    ldrb w12, [x27, #1]\n    orr x11, x12, x11, lsl #8\n    str x11, [x10]\n");
        assert!(result.contains("ldrh w12, [x27]") && result.contains("rev16 w12, w12") && result.contains("sxth x11, w12") && !result.contains("ldrsb"), "{}", result);
        let result = run("    ldrb w12, [x27, #1]\n    ldrsb x11, [x27]\n    orr x11, x12, x11, lsl #8\n    str x11, [x10]\n");
        assert!(result.contains("ldrh w12, [x27]") && result.contains("sxth x11, w12"), "{}", result);
        // A signed low byte is not a halfword's.
        let body = "    ldrb w11, [x27]\n    ldrsb x12, [x27, #1]\n    orr x11, x12, x11, lsl #8\n    str x11, [x10]\n";
        assert!(run(body).contains("ldrsb x12"), "{}", run(body));
        // Not across a store, nor when a byte is read again.
        let keep = [
            "    ldrb w11, [x10, #2]\n    str x3, [x4]\n    ldrb w20, [x10, #3]\n    orr x20, x20, x11, lsl #8\n    str x20, [x1]\n",
            "    ldrb w11, [x10, #2]\n    ldrb w20, [x10, #3]\n    orr x21, x20, x11, lsl #8\n    str x21, [x1]\n    str x11, [x2]\n",
        ];
        for body in keep {
            assert!(run(body).contains("ldrb w11"), "{}", run(body));
        }
    }

    #[test]
    fn test_byte_range_check_needs_no_mask() {
        let f = |k: &str, m: &str, cc: &str| ret_x0(&format!("    ldrb w11, [x1]\n    sub x13, x11, #{k}\n    and x13, x13, #0xff\n    cmp w13, #{m}\n    b.{cc} .LBB1\n    mov x0, #1\n    ret\n.LBB1:\n    mov x0, #2\n"));
        let result = peephole_optimize(f("1", "127", "lt"));
        assert!(!result.contains("and x13") && result.contains("cmp x13, #127") && result.contains("b.lo .LBB1"), "{}", result);
        assert!(peephole_optimize(f("1", "127", "ge")).contains("b.hs .LBB1"));
        // Not when k + m reaches 256 (a negative difference would mask to
        // at most m), nor for a value not known to be a byte.
        assert!(peephole_optimize(f("200", "100", "lt")).contains("and x13, x13, #0xff"));
        let body = "    ldrh w11, [x1]\n    sub x13, x11, #1\n    and x13, x13, #0xff\n    cmp w13, #127\n    b.lt .LBB1\n    mov x0, #1\n    ret\n.LBB1:\n    mov x0, #2\n";
        assert!(peephole_optimize(ret_x0(body)).contains("and x13, x13, #0xff"));
    }

    #[test]
    fn test_neg_selected_against_its_source_is_cneg() {
        let f = |sel: &str| ret_x0(&format!("    neg x0, x12\n    cmp x10, #0\n    {sel}\n    mov x0, x12\n"));
        let result = peephole_optimize(f("csel x12, x0, x12, ne"));
        assert!(result.contains("cneg") && result.contains(", x12, ne") && !result.contains("    neg "), "{}", result);
        let result = peephole_optimize(f("csel x12, x12, x0, ne"));
        assert!(result.contains("cneg") && result.contains(", x12, eq"), "{}", result);
        // Not when the negation is read again, or B changes in between.
        let body = "    neg x9, x12\n    cmp x10, #0\n    csel x13, x9, x12, ne\n    str x9, [x1]\n    mov x0, x13\n";
        assert!(peephole_optimize(ret_x0(body)).contains("neg x9, x12"));
        let body = "    neg x9, x12\n    add x12, x12, #1\n    cmp x10, #0\n    csel x13, x9, x12, ne\n    mov x0, x13\n";
        assert!(peephole_optimize(ret_x0(body)).contains("neg x9, x12"));
    }

    #[test]
    fn test_mask_test_moves_to_compare_past_own_flags() {
        // Lines between that set and read flags of their own: the test goes
        // where the compare was, the mask's register unchanged until there.
        let body = "    and x13, x13, #128\n    tst x14, #128\n    mov x9, #1\n    csinv x14, x9, xzr, eq\n    cmp w13, #0\n    csel x12, x14, x12, ne\n    mov x0, x12\n";
        let result = peephole_optimize(ret_x0(body));
        assert!(result.contains("tst w13, #128") && !result.contains("and x13") && !result.contains("cmp"), "{}", result);
        assert!(result.find("csinv").unwrap() < result.find("tst w13").unwrap(), "{}", result);
        // Not when those lines write the mask's source.
        let body = "    and x9, x13, #128\n    tst x14, #128\n    csinv x13, x14, xzr, eq\n    cmp w9, #0\n    csel x12, x13, x12, ne\n    mov x0, x12\n";
        assert!(peephole_optimize(ret_x0(body)).contains("cmp w9, #0"));
    }

    #[test]
    fn test_and_compare_zero_feeding_selects_becomes_tst() {
        // A 32-bit compare of a 64-bit mask, with a constant built in between,
        // read by selects up to a jump.
        let body = |cmp: &str, cc: &str| format!(".type f, %function\nf:\n    and x14, x14, #128\n    mov x9, #3\n    {cmp}\n    csel x0, x9, x1, {cc}\n    b .LBB2\n.LBB2:\n    ret\n.size f, .-f\n");
        let result = peephole_optimize(body("cmp w14, #0", "ne"));
        assert!(result.contains("tst w14, #128") && !result.contains("cmp"), "{}", result);
        assert!(peephole_optimize(body("cmp x14, #0", "lt")).contains("tst x14, #128"));
        // Not for a select on the carry, nor a mask beyond the low half.
        assert!(peephole_optimize(body("cmp x14, #0", "hi")).contains("cmp x14, #0"));
        let wide = body("cmp w14, #0", "ne").replace("#128", "#0xff00000000");
        assert!(peephole_optimize(wide).contains("cmp w14, #0"));
        // A 64-bit compare of a 32-bit mask: Z only (its N is clear).
        let narrow = |cc: &str| body("cmp x14, #0", cc).replace("and x14, x14", "and w14, w14");
        assert!(peephole_optimize(narrow("eq")).contains("tst w14, #128"));
        assert!(peephole_optimize(narrow("lt")).contains("cmp x14, #0"));
        // Past a register test whose target leaves the flags unread.
        let past = |tail: &str| format!(".type f, %function\nf:\n    and x14, x14, #128\n    cmp x14, #0\n    cbz x3, .LBB2\n    csel x0, x0, x1, ne\n    ret\n.LBB2:\n{tail}    ret\n.size f, .-f\n");
        assert!(peephole_optimize(past("    mov x0, #3\n")).contains("tst x14, #128"));
        assert!(peephole_optimize(past("    cset x0, hs\n")).contains("cmp x14, #0"));
    }

    #[test]
    fn test_same_stack_store_twice_stored_once() {
        let body = "    str x2, [sp, #96]\n    str x2, [sp, #96]\n    bl g\n    ldr x0, [sp, #96]\n";
        let result = peephole_optimize(ret_x0(body));
        assert_eq!(result.matches("str x2, [sp, #96]").count(), 1, "{}", result);
        // Interleaved with another slot's pair, as a prologue leaves them.
        let body = "    str x2, [sp, #96]\n    str x3, [sp, #104]\n    str x2, [sp, #96]\n    str x3, [sp, #104]\n    bl g\n    ldr x0, [sp, #96]\n    ldr x1, [sp, #104]\n";
        let result = peephole_optimize(ret_x0(body));
        // (The two left then pair.)
        assert!(result.matches("stp x2, x3, [sp, #96]").count() == 1 && !result.contains("str x"), "{}", result);
        // A narrower store over part of the slot, or a read between, keeps it.
        let body = "    str x2, [sp, #96]\n    str w2, [sp, #96]\n    bl g\n    ldr x0, [sp, #96]\n";
        let result = peephole_optimize(ret_x0(body));
        assert!(result.contains("str x2, [sp, #96]") && result.contains("str w2, [sp, #96]"), "{}", result);
        let body = "    str x2, [sp, #96]\n    ldr x4, [sp, #96]\n    str x3, [sp, #96]\n    str x4, [x5]\n    bl g\n    ldr x0, [sp, #96]\n";
        let result = peephole_optimize(ret_x0(body));
        assert!(result.contains("str x2, [x5]") || result.contains("str x2, [sp, #96]"), "{}", result);
    }

    #[test]
    fn test_compare_sinks_past_other_select_to_its_reader() {
        let f = |between: &str| ret_x0(&format!("    cmp w13, w14\n    cset x14, gt\n{between}    cmp x14, #0\n    csel x14, x15, x13, ne\n    str x14, [x1]\n    str x15, [x2]\n"));
        let result = peephole_optimize(f("    cmp w11, #0\n    csel x15, x12, x11, lt\n"));
        assert!(!result.contains("cset") && result.contains("csel x14, x15, x13, gt"), "{}", result);
        assert!(result.find("csel x15").unwrap() < result.find("cmp w13, w14").unwrap(), "{}", result);
        // Not past code writing the compare's registers, or reading its flags.
        assert!(peephole_optimize(f("    cmp w11, #0\n    csel x13, x12, x11, lt\n")).contains("cset x14, gt"));
        assert!(peephole_optimize(f("    csel x15, xzr, x11, lt\n    cmp w11, #0\n")).contains("cset x14, gt"));
    }

    #[test]
    fn test_sign_test_branches_on_the_sign_bit() {
        let f = |cmp: &str, br: &str, fall: &str, at: &str| ret_x0(&format!("    {cmp}\n    {br}\n{fall}    mov x0, #2\n    ret\n.LBB1:\n{at}    mov x0, #3\n"));
        let result = peephole_optimize(f("cmp w3, #0", "b.lt .LBB1", "", ""));
        assert!(result.contains("tbnz w3, #31, .LBB1") && !result.contains("cmp"), "{}", result);
        let result = peephole_optimize(f("cmp x3, #0", "b.ge .LBB1", "", "    cmp x4, #5\n    cset x0, eq\n"));
        assert!(result.contains("tbz x3, #63, .LBB1") && !result.contains("cmp x3"), "{}", result);
        // Not when either path reads the flags, nor for other conditions.
        assert!(peephole_optimize(f("cmp w3, #0", "b.lt .LBB1", "", "    cset x5, eq\n    str x5, [x1]\n")).contains("cmp w3, #0"));
        assert!(peephole_optimize(f("cmp w3, #0", "b.lt .LBB1", "    csel x5, x1, x2, eq\n    str x5, [x1]\n", "")).contains("cmp w3, #0"));
        assert!(peephole_optimize(f("cmp w3, #0", "b.le .LBB1", "", "")).contains("cmp w3, #0"));
        assert!(peephole_optimize(f("cmp w3, #1", "b.lt .LBB1", "", "")).contains("cmp w3, #1"));
    }

    #[test]
    fn test_clamp_at_zero_is_a_bit_clear_by_the_sign() {
        let f = |cmp: &str, csel: &str, after: &str| ret_x0(&format!("    {cmp}\n    {csel}\n{after}    str x15, [x1]\n"));
        let result = peephole_optimize(f("cmp w12, #0", "csel x15, xzr, x12, lt", ""));
        assert!(result.contains("bic w15, w12, w12, asr #31") && !result.contains("cmp"), "{}", result);
        let result = peephole_optimize(f("cmp x12, #0", "csel x15, xzr, x12, lt", ""));
        assert!(result.contains("bic x15, x12, x12, asr #63"), "{}", result);
        let result = peephole_optimize(f("cmp x12, #0", "csel x15, x12, xzr, lt", ""));
        assert!(result.contains("and x15, x12, x12, asr #63"), "{}", result);
        // Not a 32-bit min (its negative result sign-extended by the csel),
        // other conditions or operands, or flags read later.
        assert!(peephole_optimize(f("cmp w12, #0", "csel x15, x12, xzr, lt", "")).contains("csel"));
        assert!(peephole_optimize(f("cmp w12, #0", "csel x15, xzr, x12, le", "")).contains("csel"));
        assert!(peephole_optimize(f("cmp w12, #0", "csel x15, xzr, x13, lt", "")).contains("csel"));
        assert!(peephole_optimize(f("cmp w12, #0", "csel x15, xzr, x12, lt", "    cset x16, eq\n    str x16, [x2]\n")).contains("csel"));
    }

    #[test]
    fn test_scaled_index_folded_into_its_uses() {
        let f = |body: &str| ret_x0(&format!("    lsl x10, x13, #2\n{body}    add x0, x14, x15\n"));
        let result = peephole_optimize(f("    ldr w14, [x28, x10]\n    add x15, x15, x10\n"));
        assert!(result.contains("ldr w14, [x28, x13, lsl #2]") && result.contains("add x15, x15, x13, lsl #2") && !result.contains("lsl x10"), "{}", result);
        // A load into the index itself ends it.
        let result = peephole_optimize(f("    ldrsw x10, [x28, x10]\n    add x15, x10, #1\n    ldr w14, [x2]\n"));
        assert!(result.contains("ldrsw x10, [x28, x13, lsl #2]") && !result.contains("lsl x10"), "{}", result);
        // Not for an access of another size, past a write to the source,
        // with another use of the index, or with the index stored.
        assert!(peephole_optimize(f("    ldr x14, [x28, x10]\n    mov x15, #0\n")).contains("lsl x10"));
        assert!(peephole_optimize(f("    ldr w14, [x28, x10]\n    mov x13, #1\n    add x15, x13, x10\n")).contains("lsl x10"));
        assert!(peephole_optimize(f("    ldr w14, [x28, x10]\n    sub x15, x2, x10\n")).contains("lsl x10"));
        assert!(peephole_optimize(f("    str x10, [x28, x10]\n    mov x15, #0\n    mov x14, #0\n")).contains("lsl x10"));
    }

    #[test]
    fn test_minimum_compared_for_equality_is_an_overflow_test() {
        let f = |mov: &str, cmp: &str, br: &str, at: &str| ret_x0(&format!("    {mov}\n    {cmp}\n    {br}\n    neg x12, x12\n    mov x0, x12\n    ret\n.LBB1:\n{at}    mov x0, #3\n"));
        let result = peephole_optimize(f("movz x9, #32768, lsl #16", "cmp w12, w9", "b.eq .LBB1", ""));
        assert!(result.contains("cmp w12, #1") && result.contains("b.vs .LBB1") && !result.contains("movz"), "{}", result);
        let result = peephole_optimize(f("movz x9, #32768, lsl #48", "cmp x12, x9", "b.ne .LBB1", ""));
        assert!(result.contains("cmp x12, #1") && result.contains("b.vc .LBB1"), "{}", result);
        // Not when the widths disagree, the target reads the flags, the
        // constant is read again, or the condition is not equality.
        assert!(peephole_optimize(f("movz x9, #32768, lsl #16", "cmp x12, x9", "b.eq .LBB1", "")).contains("cmp x12, x9"));
        assert!(peephole_optimize(f("movz x9, #32768, lsl #16", "cmp w12, w9", "b.eq .LBB1", "    cset x5, lt\n    str x5, [x1]\n")).contains("cmp w12, w9"));
        assert!(peephole_optimize(f("movz x9, #32768, lsl #16", "cmp w12, w9", "b.eq .LBB1", "    str x9, [x1]\n")).contains("cmp w12, w9"));
        assert!(peephole_optimize(f("movz x9, #32768, lsl #16", "cmp w12, w9", "b.lt .LBB1", "")).contains("cmp w12, w9"));
    }

    #[test]
    fn test_byte_compared_with_its_top_bit_branches_on_it() {
        let f = |def: &str, cmp: &str, br: &str| ret_x0(&format!("    {def}\n    add x5, x1, #1\n    {cmp}\n    {br}\n    mov x0, #2\n    ret\n.LBB1:\n    mov x0, #3\n"));
        let result = peephole_optimize(f("ldrb w3, [x1]", "cmp w3, #128", "b.lo .LBB1"));
        assert!(result.contains("tbz w3, #7, .LBB1") && !result.contains("cmp"), "{}", result);
        let result = peephole_optimize(f("ldrh w3, [x1, #2]", "cmp w3, #32768", "b.ge .LBB1"));
        assert!(result.contains("tbnz w3, #15, .LBB1"), "{}", result);
        // (A masked byte: here the mask and the compare become one tst.)
        let result = peephole_optimize(f("and x3, x4, #0xff", "cmp w3, #128", "b.hs .LBB1"));
        assert!(!result.contains("cmp"), "{}", result);
        // Not for a word, a signed byte, a halfword against #128, nor a
        // compare that is not of the top bit.
        assert!(peephole_optimize(f("ldr w3, [x1]", "cmp w3, #128", "b.lo .LBB1")).contains("cmp w3, #128"));
        assert!(peephole_optimize(f("ldrsb w3, [x1]", "cmp w3, #128", "b.lt .LBB1")).contains("cmp w3, #128"));
        assert!(peephole_optimize(f("ldrh w3, [x1]", "cmp w3, #128", "b.lo .LBB1")).contains("cmp w3, #128"));
        assert!(peephole_optimize(f("ldrb w3, [x1]", "cmp w3, #128", "b.hi .LBB1")).contains("cmp w3, #128"));
        // Nor past a label, where other paths may bring any value.
        let joined = ret_x0("    ldrb w3, [x1]\n.LBB2:\n    cmp w3, #128\n    b.lo .LBB1\n    add w3, w3, #1\n    b .LBB2\n.LBB1:\n    mov x0, #3\n");
        assert!(peephole_optimize(joined).contains("cmp w3, #128"));
    }

    #[test]
    fn test_single_bit_test_branches_on_the_bit() {
        // `gap` stores between the branch and its target.
        let f = |and: &str, br: &str, gap: usize| ret_x0(&format!("    {and}\n    {br}\n{}    mov x0, #2\n.LBB1:\n", "    str x3, [x2], #8\n".repeat(gap)));
        let result = peephole_optimize(f("and x9, x0, #4", "cbz x9, .LBB1", 0));
        assert!(result.contains("tbz w0, #2, .LBB1") && !result.contains("and x9"), "{}", result);
        let result = peephole_optimize(f("and x9, x0, #0x10000000000", "cbnz x9, .LBB1", 0));
        assert!(result.contains("tbnz x0, #40, .LBB1"), "{}", result);
        // Not when the mask stays live, a 32-bit test reads an upper bit, or
        // the target may be beyond +/-32KB.
        assert!(peephole_optimize(f("and x0, x1, #4", "cbz x0, .LBB1", 0)).contains("and x0, x1, #4"));
        assert!(peephole_optimize(f("and x9, x0, #0x10000000000", "cbz w9, .LBB1", 0)).contains("cbz w9"));
        let far = peephole_optimize(f("and x9, x0, #4", "cbz x9, .LBB1", 8000));
        assert!(far.contains("cbz w9") && !far.contains("tbz"));
        assert!(peephole_optimize(f("and x9, x0, #4", "cbz x9, .LBB1", 7900)).contains("tbz w0, #2"));
    }

    #[test]
    fn test_two_bit_test_branches_on_each_bit() {
        let f = |mov: &str, and: &str, br: &str, gap: usize| ret_x0(&format!("    {mov}\n    {and}\n    {br}\n{}    mov x0, #2\n.LBB1:\n", "    str x3, [x2], #8\n".repeat(gap)));
        let result = peephole_optimize(f("mov x9, #36864", "and x10, x0, x9", "cbz w10, .LBB1", 0));
        assert!(result.contains("    tbnz w0, #12, .Lbit_0\n    tbz w0, #15, .LBB1\n.Lbit_0:\n"), "{}", result);
        assert!(!result.contains("and x10") && !result.contains("#36864"), "{}", result);
        let result = peephole_optimize(f("mov x9, #36", "and x9, x9, x0", "cbnz x9, .LBB1", 0));
        assert!(result.contains("    tbnz w0, #2, .LBB1\n    tbnz w0, #5, .LBB1\n") && !result.contains("Lbit"), "{}", result);
        // Each gets a label of its own.
        let two = "    mov x9, #36\n    and x10, x0, x9\n    cbz x10, .LBB1\n    mov x9, #36\n    and x10, x1, x9\n    cbz x10, .LBB1\n    mov x0, #2\n.LBB1:\n";
        let result = peephole_optimize(ret_x0(two));
        assert!(result.contains(".Lbit_0:") && result.contains(".Lbit_1:"), "{}", result);
        // Not with the masked value or the mask read later, three bits, a
        // bit of the upper half, a test of another register, or a target
        // that may be beyond +/-32KB.
        let kept = |r: &str| r.contains("and x10") && !r.contains("tbz");
        let r = peephole_optimize(ret_x0("    mov x9, #36864\n    and x10, x0, x9\n    cbz x10, .LBB1\n    mov x0, #2\n.LBB1:\n    str x10, [x2]\n"));
        assert!(kept(&r), "{}", r);
        let r = peephole_optimize(ret_x0("    mov x9, #36864\n    and x10, x0, x9\n    cbz x10, .LBB1\n    mov x0, #2\n.LBB1:\n    str x9, [x2]\n"));
        assert!(kept(&r), "{}", r);
        assert!(kept(&peephole_optimize(f("mov x9, #37", "and x10, x0, x9", "cbz x10, .LBB1", 0))));
        assert!(kept(&peephole_optimize(f("mov x9, #0x100000004", "and x10, x0, x9", "cbz x10, .LBB1", 0))));
        assert!(peephole_optimize(f("mov x9, #36864", "and x10, x0, x9", "cbz x11, .LBB1", 0)).contains("cbz x11"));
        assert!(kept(&peephole_optimize(f("mov x9, #36864", "and x10, x0, x9", "cbz x10, .LBB1", 8000))));
        assert!(kept(&peephole_optimize(f("mov x9, #36864", "and x10, x0, x9", "cbnz x10, .LBB1", 8000))));
    }

    #[test]
    fn test_got_load_reads_only_its_base() {
        // Liveness across the load: x10 is written again after it, so the
        // first write is dead, and the mask test on x10 may fold.
        let body = |got: &str, tail: &str| ret_x0(&format!("    mov x10, #5\n    adrp x7, :got:g\n    {got}\n    mov x10, #6\n    str x10, [x1]\n    str x7, [x2]\n{tail}"));
        let result = peephole_optimize(body("ldr x7, [x7, :got_lo12:g]", ""));
        assert!(!result.contains("mov x10, #5") && result.contains("mov x10, #6"), "{}", result);
        // A symbol named like a register is not read.
        let result = peephole_optimize(body("ldr x7, [x7, :got_lo12:x10]", ""));
        assert!(!result.contains("mov x10, #5"), "{}", result);
        // The base is read.
        let result = peephole_optimize(ret_x0("    mov x9, #7\n    ldr x4, [x9, :got_lo12:g]\n    mov x9, #8\n    str x9, [x1]\n    str x4, [x2]\n"));
        assert!(result.contains("mov x9, #7"), "{}", result);
        // The destination is written: an earlier value of it is dead.
        let result = peephole_optimize(ret_x0("    mov x4, #7\n    adrp x5, :got:g\n    ldr x4, [x5, :got_lo12:g]\n    str x4, [x2]\n"));
        assert!(!result.contains("mov x4, #7"), "{}", result);
    }

    #[test]
    fn test_copied_dispatch_finds_its_table() {
        // The first `br` (a copy of the dispatch) has no table after it; its
        // targets come from the adr, so x9 is dead on that path too.
        let dispatch = "    adr x17, .Ljt\n    ldr w16, [x17, x1, lsl #2]\n    add x17, x17, w16, sxtw\n    br x17\n";
        let input = format!(".globl f\n.type f, %function\nf:\n{RET_X0_MARKER}\n    and x9, x0, #4\n    cbz x9, .L3\n{dispatch}.L3:\n    mov x1, #0\n{dispatch}    .p2align 2\n.Ljt:\n    .word .La - .Ljt\n    .word .Lb - .Ljt\n.La:\n    mov x0, #1\n    ret\n.Lb:\n    ret\n.size f, .-f\n");
        let result = peephole_optimize(input);
        assert!(result.contains("tbz w0, #2, .L3"), "{}", result);
    }

    #[test]
    fn test_load_copied_to_w_register_loads_it() {
        let run = |body: &str| peephole_optimize(ret_x0(body));
        // Sign extension undone by the zero extension: a 32-bit load.
        let result = run("    ldrsw x11, [x2, #8]\n    mov w11, w11\n    str x11, [x3]\n");
        assert!(result.contains("ldr w11, [x2, #8]") && !result.contains("mov w11"), "{}", result);
        // A spilled int reloaded through x0, read again as w0, reloaded once more.
        let result = run("    ldr x0, [sp, #2728]\n    mov w14, w0\n    ldr x0, [sp, #2728]\n    add w15, w0, #1\n    str x14, [x3]\n    str x15, [x3, #8]\n    mov x0, #0\n");
        assert!(result.contains("ldr w14, [sp, #2728]") && result.contains("add w15, w14, #1"), "{}", result);
        assert!(!result.contains("ldr x0, [sp, #2728]"), "{}", result);
        // Read last by its own update (`i + 1` into the same register): the
        // update reads wB and still writes A.
        let result = run("    ldr x0, [sp, #2728]\n    mov w14, w0\n    add w0, w0, #1\n    str x14, [x3]\n    str x0, [x3, #8]\n    mov x0, #0\n");
        assert!(result.contains("ldr w14, [sp, #2728]") && result.contains("add w0, w14, #1"), "{}", result);
        // A dead at once, with a branch next (OP_Column's `p2`, the walk
        // for later reads ending at the branch); not when the target reads it.
        let jump = |read: &str| peephole_optimize(ret_x0(&format!("    ldrsw x10, [x26, #8]\n    mov w11, w10\n    b .LBB1\n    mov x4, #1\n.LBB1:\n    {read}\n    str x11, [x3]\n    str x10, [x3, #8]\n")));
        let result = jump("ldr w10, [x27, #24]");
        assert!(result.contains("ldr w11, [x26, #8]") && !result.contains("mov w11"), "{}", result);
        assert!(jump("add x10, x10, #1").contains("mov w11, w10"));
        // Not when that update reads A whole.
        let result = run("    ldr x0, [sp, #2728]\n    mov w14, w0\n    add x0, x0, #1\n    str x14, [x3]\n    str x0, [x3, #8]\n    mov x0, #0\n");
        assert!(result.contains("mov w14, w0"), "{}", result);
        // Not when A is read whole later, nor for offsets or index scales a
        // 32-bit load cannot encode.
        let keep = [
            "    ldr x0, [x2, #16]\n    mov w14, w0\n    str x0, [x3]\n    str x14, [x3, #8]\n",
            "    ldr x9, [x2, #20000]\n    mov w14, w9\n    str x14, [x3]\n",
            "    ldr x9, [x2, x4, lsl #3]\n    mov w14, w9\n    str x14, [x3]\n",
        ];
        for body in keep {
            assert!(run(body).contains("mov w14"), "{}", run(body));
        }
        // A reload through the register the copy wrote reads elsewhere.
        let result = run("    ldr x0, [x14]\n    mov w14, w0\n    ldr x0, [x14]\n    add w15, w0, #1\n    str x14, [x3]\n    str x15, [x3, #8]\n    mov x0, #0\n");
        assert!(result.contains("ldr x0, [x14]"), "{}", result);
    }

    #[test]
    fn test_shift_of_sign_extension_is_signed_field() {
        let run = |op: &str| peephole_optimize(ret_x0(&format!("    add w10, w1, w2\n    sxtw x10, w10\n    {op}\n    str x3, [x4]\n")));
        let result = run("asr x3, x10, #1");
        assert!(result.contains("sbfx x3, x10, #1, #31") && !result.contains("sxtw"), "{}", result);
        let result = run("lsl x3, x10, #3");
        assert!(result.contains("sbfiz x3, x10, #3, #32") && !result.contains("sxtw"), "{}", result);
        // Not a shift past the 32-bit value.
        assert!(run("asr x3, x10, #40").contains("sxtw x10, w10"));
    }

    #[test]
    fn test_sign_extension_of_nonnegative_goes() {
        let run = |def: &str| peephole_optimize(ret_x0(&format!("    {def}\n    sxtw x12, w12\n    str x12, [x4]\n")));
        for def in ["ldrh w12, [x0, #24]", "ldrb w12, [x0]", "and w12, w1, #0x7fffffff", "lsr w12, w1, #1"] {
            assert!(!run(def).contains("sxtw"), "{def}");
        }
        for def in ["ldrsh w12, [x0, #24]", "ldr w12, [x0]", "and w12, w1, #0x80000000", "lsr w12, w1, #0"] {
            assert!(run(def).contains("sxtw x12, w12"), "{def}");
        }
    }

    #[test]
    fn test_one_and_minus_one_select_from_zero_register() {
        let body = |a: &str, b: &str| format!(".type f, %function\nf:\n    mov x2, #-1\n    mov x9, #1\n    cmp x0, x1\n    csel x0, {a}, {b}, ne\n    ret\n.size f, .-f\n");
        let result = peephole_optimize(body("x3", "x9"));
        assert!(result.contains("csinc x0, x3, xzr, ne") && !result.contains("#1"), "{}", result);
        let result = peephole_optimize(body("x2", "x3"));
        assert!(result.contains("csinv x0, x3, xzr, eq") && !result.contains("#-1"), "{}", result);
    }

    #[test]
    fn test_mul_add_becomes_madd() {
        let input = ".type f, %function\nf:\n    mov x0, #48\n    mul x12, x12, x0\n    add x14, x15, x12\n    str x14, [x1]\n    ret\n.size f, .-f\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("madd x14, x12, x0, x15") && !result.contains("mul x12"), "{}", result);
        let input = ".type f, %function\nf:\n    mul w3, w1, w2\n    sub w0, w4, w3\n    ret\n.size f, .-f\n";
        assert!(peephole_optimize(input.to_string()).contains("msub w0, w1, w2, w4"));
        // Not when the product is used again.
        let input = ".type f, %function\nf:\n    mul x3, x1, x2\n    add x0, x4, x3\n    add x0, x0, x3\n    ret\n.size f, .-f\n";
        assert!(peephole_optimize(input.to_string()).contains("mul x3, x1, x2"));
    }

    #[test]
    fn test_mul_add_fuses_around_a_load() {
        let body = |load: &str| format!(".type f, %function\nf:\n    mul x0, x1, x9\n    {}\n    add x20, x2, x0\n    mov x0, #0\n    str x20, [x3]\n    ret\n.size f, .-f\n", load);
        // The addend reloaded between them.
        let result = peephole_optimize(body("ldr x2, [sp, #16]"));
        assert!(result.contains("madd x20, x1, x9, x2") && !result.contains("mul x0"), "{}", result);
        // Not when the load replaces a factor, reads the product, or
        // replaces it, or writes back to a factor.
        for load in ["ldr x1, [sp, #16]", "ldr x9, [sp, #16]", "ldr x4, [x0]", "ldr x0, [sp, #16]", "ldr x4, [x1], #8", "ldr x4, [x9, #8]!"] {
            let result = peephole_optimize(body(load));
            assert!(!result.contains("madd"), "{}: {}", load, result);
        }
    }

    #[test]
    fn test_sxtw_into_madd_past_a_load() {
        let body = |mid: &str| format!(".type f, %function\nf:\n    sub w0, w0, #1\n    sxtw x0, w0\n    mov x9, #24\n    {}\n    madd x20, x0, x9, x1\n    mov x0, #0\n    str x20, [x3]\n    ret\n.size f, .-f\n", mid);
        let result = peephole_optimize(body("ldr x1, [sp, #16]"));
        assert!(result.contains("smaddl x20, w0, w9, x1") && !result.contains("sxtw"), "{}", result);
        // The factor is no longer the constant at the madd.
        let result = peephole_optimize(body("ldr x9, [sp, #16]"));
        assert!(result.contains("sxtw x0, w0") && !result.contains("smaddl"), "{}", result);
    }

    #[test]
    fn test_w_result_retargeted_into_w_move() {
        // A w write then a w move of it (dead afterwards): compute in place.
        let input = ".type f, %function\nf:\n    and w10, w10, #7\n    mov w0, w10\n    bl g\n    ret\n.size f, .-f\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("and w0, w10, #7") && !result.contains("mov w0"), "{}", result);
        // An x write then a w move truncates: kept.
        let input = ".type f, %function\nf:\n    add x10, x11, x12\n    mov w0, w10\n    bl g\n    ret\n.size f, .-f\n";
        assert!(peephole_optimize(input.to_string()).contains("mov w0, w10"));
    }

    #[test]
    fn test_result_retargeted_past_unrelated_lines() {
        let input = ".type f, %function\nf:\n    rbit x0, x10\n    clz x0, x0\n    mov x2, x27\n    mov x1, x0\n    add x0, sp, #16\n    bl g\n    ret\n.size f, .-f\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("clz x1, x0") && !result.contains("mov x1"), "{}", result);
        // Not when a line in between reads the target.
        for between in ["    mov x2, x1\n", "    str x1, [x9]\n"] {
            let input = format!(".type f, %function\nf:\n    rbit x0, x10\n    clz x0, x0\n{between}    mov x1, x0\n    add x0, sp, #16\n    bl g\n    ret\n.size f, .-f\n");
            let result = peephole_optimize(input);
            assert!(result.contains("clz x0, x0"), "{between}{result}");
        }
    }

    #[test]
    fn test_vec_arg_built_in_place() {
        let f = |body: &str| peephole_optimize(format!(".type f, %function\nf:\n{body}    ret\n.size f, .-f\n"));
        let built = "    dup v22.4s, w10\n    neg w0, w10\n    ins v22.s[1], w0\n";
        let result = f(&format!("{built}    ldr d0, [x23]\n    orr v1.16b, v22.16b, v22.16b\n    and w0, w10, #7\n    bl g\n"));
        assert!(result.contains("dup v1.4s, w10") && result.contains("ins v1.s[1], w0")
            && !result.contains("orr") && !result.contains("v22"), "{result}");
        // Not when the range uses the argument register, the copy is not
        // followed by a call, the source is read before the call, the first
        // write reads the source or is a lane, or a symbol is in the range.
        for body in [
            format!("{built}    fmov s1, w3\n    orr v1.16b, v22.16b, v22.16b\n    bl g\n"),
            format!("{built}    orr v1.16b, v22.16b, v22.16b\n    cbz x3, .L1\n    bl g\n.L1:\n"),
            format!("{built}    orr v1.16b, v22.16b, v22.16b\n    str q22, [x5]\n    bl g\n"),
            "    add v22.4s, v22.4s, v23.4s\n    orr v1.16b, v22.16b, v22.16b\n    bl g\n".to_string(),
            "    fmov v22.d[1], x0\n    orr v1.16b, v22.16b, v22.16b\n    bl g\n".to_string(),
            format!("{built}    adrp x1, d22\n    orr v1.16b, v22.16b, v22.16b\n    bl g\n"),
        ] {
            assert!(f(&body).contains("orr v1.16b, v22.16b, v22.16b"), "{body}");
        }
    }

    #[test]
    fn test_sxtw_folded_into_cbnz() {
        let input = ".type f, %function\nf:\n    bl g\n    sxtw x0, w0\n    cbnz x0, .LBB1\n    mov x0, #1\n.LBB1:\n    mov x0, #2\n    ret\n.size f, .-f\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("cbnz w0, .LBB1") && !result.contains("sxtw"), "{}", result);
        // Not when the extended value is read after the branch.
        let input = ".type f, %function\nf:\n    bl g\n    sxtw x0, w0\n    cbnz x0, .LBB1\n    mov x0, #1\n.LBB1:\n    ret\n.size f, .-f\n";
        assert!(peephole_optimize(input.to_string()).contains("sxtw x0, w0"));
    }

    /// An unrolled saturating-subtract loop: a `dup` per vector, each
    /// addressed by a `sub` from one pointer.
    const UNROLLED: &str = "    cmp w13, #32\n    b.lo .L9\n.L1:\n\
        \x20   sub x14, x11, #16\n    ldr q0, [x14]\n    dup v1.8h, w10\n    uqsub v0.8h, v0.8h, v1.8h\n    str q0, [x14]\n\
        \x20   sub x14, x11, #32\n    ldr q0, [x14]\n    dup v1.8h, w10\n    uqsub v0.8h, v0.8h, v1.8h\n    str q0, [x14]\n\
        \x20   sub x11, x11, #32\n    sub w13, w13, #16\n    cmp w13, #16\n    b.hs .L1\n.L9:\n";

    #[test]
    fn test_shift_pairs_become_rotates() {
        let run = |body: &str| peephole_optimize(ret_x0(body));
        // 64-bit, either order.
        assert!(run("    lsr x12, x0, #51\n    orr x0, x12, x0, lsl #13\n").contains("ror x0, x0, #51"));
        assert!(run("    lsl x12, x0, #13\n    orr x0, x12, x0, lsr #51\n").contains("ror x0, x0, #51"));
        // 32-bit in an x orr, of a value known to be 32 bits.
        assert!(run("    eor w1, w1, w2\n    lsl w12, w1, #25\n    orr x0, x12, x1, lsr #7\n").contains("ror w0, w1, #7"));
        // Through a copy, with the shift overwriting its source.
        assert!(run("    eor w0, w0, w2\n    mov w11, w0\n    lsl w0, w0, #25\n    orr x0, x0, x11, lsr #7\n").contains("ror w0, w11, #7"));
        // A 64-bit source: (uint32_t)x << 25 | x >> 7 is no rotate.
        let kept = run("    add x1, x1, x2\n    lsl w12, w1, #25\n    orr x0, x12, x1, lsr #7\n");
        assert!(!kept.contains("ror"), "{kept}");
        // Nothing known about the source.
        let kept = run("    lsl w12, w1, #25\n    orr x0, x12, x1, lsr #7\n");
        assert!(!kept.contains("ror"), "{kept}");
        // Shifts that do not add up, and two different values.
        assert!(!run("    lsr x12, x0, #50\n    orr x0, x12, x0, lsl #13\n").contains("ror"));
        assert!(!run("    lsr x12, x1, #51\n    orr x0, x12, x0, lsl #13\n").contains("ror"));
    }

    #[test]
    fn test_unrolled_vector_loop_broadcast_once_and_offsets_folded() {
        let f = |body: &str| peephole_optimize(format!(".type f, %function\nf:\n{body}    ret\n.size f, .-f\n"));
        let result = f(UNROLLED);
        // One dup, before the loop's label.
        assert_eq!(result.matches("dup v1.8h, w10").count(), 1, "{result}");
        assert!(result.find("dup v1.8h").unwrap() < result.find(".L1:").unwrap(), "{result}");
        assert!(result.contains("ldur q0, [x11, #-16]") && result.contains("stur q0, [x11, #-32]") && !result.contains("x14"), "{result}");
        // Not when the loop writes the scalar it broadcasts.
        let result = f(&UNROLLED.replace("    sub w13, w13, #16\n", "    sub w13, w13, #16\n    add w10, w10, #1\n"));
        assert!(result.find("dup v1.8h").unwrap() > result.find(".L1:").unwrap(), "{result}");
        // Nor when another branch jumps into the loop.
        let result = f(&format!("    cbz x2, .L1\n{UNROLLED}"));
        assert!(result.find("dup v1.8h").unwrap() > result.find(".L1:").unwrap(), "{result}");
    }

    #[test]
    fn test_compare_repeated_after_a_branch_dropped() {
        let f = |body: &str| peephole_optimize(format!(".type f, %function\nf:\n{body}    ret\n.size f, .-f\n"));
        let result = f("    cmp w3, w4\n    b.lt .L1\n    cmp w3, w4\n    b.ne .L2\n    mov x0, #1\n.L1:\n.L2:\n");
        assert_eq!(result.matches("cmp w3, w4").count(), 1, "{result}");
        // Not past a label (another path may reach it with other flags), nor
        // when the operands differ.
        for body in ["    cmp w3, w4\n    b.lt .L1\n.L3:\n    cmp w3, w4\n    b.ne .L2\n    mov x0, #1\n    b .L3\n.L1:\n.L2:\n",
                     "    cmp w3, w4\n    b.lt .L1\n    cmp w3, w5\n    b.ne .L2\n    mov x0, #1\n.L1:\n.L2:\n"] {
            // (A jump to the loop's test becomes a third copy of it.)
            let result = f(body);
            assert!(result.contains("b.lt .L1\n.L3:\n    cmp w3, w4\n") || result.contains("cmp w3, w5"), "{result}");
        }
    }

    #[test]
    fn test_zero_extension_folded_into_add_and_lsr() {
        let f = |body: &str| peephole_optimize(format!(".type f, %function\nf:\n{body}    ret\n.size f, .-f\n"));
        let result = f("    mov w11, w7\n    add x13, x24, x11\n    mov w9, w8\n    lsr x10, x9, #2\n    str x13, [x5]\n    str x10, [x6]\n");
        assert!(result.contains("add x13, x24, w7, uxtw") && result.contains("lsr w10, w8, #2") && !result.contains("mov w"), "{result}");
        // Not when the extended value is read again (x0 is, by the return).
        for body in ["    mov w11, w7\n    add x13, x24, x11\n    str x13, [x5]\n    str x11, [x6]\n",
                     "    mov w0, w7\n    add x13, x24, x0\n    str x13, [x5]\n"] {
            assert!(f(body).contains(", w7\n"), "{body}");
        }
        // A 64-bit right shift by 32..63 of a zero-extended 32-bit value is 0,
        // never an out-of-range 32-bit `lsr w, w, #32`.
        let result = f("    mov w9, w8\n    lsr x0, x9, #32\n");
        assert!(result.contains("mov x0, #0") && !result.contains("lsr w0"), "{result}");
        // Do not emit unpredictable writeback `str x0, [x0], #8` or `strb w0, [x0], #1`.
        let wb = f("    str x0, [x0]\n    add x0, x0, #8\n");
        assert!(!wb.contains("[x0], #8"), "{wb}");
        let wb_ext = f("    and x9, x0, #0xff\n    strb w9, [x0]\n    add x0, x0, #1\n");
        assert!(!wb_ext.contains("strb w0, [x0], #1"), "{wb_ext}");
        // Non-adjacent post-index and pre-index step folding.
        let post = f("    ldrb w13, [x10]\n    strb w13, [x15]\n    sub w11, w11, #1\n    add x10, x10, #1\n    add x15, x15, #1\n    str x10, [x5]\n    str x15, [x6]\n    str w11, [x7]\n");
        assert!(post.contains("ldrb w13, [x10], #1") && post.contains("strb w13, [x15], #1"), "{post}");
        let pre = f("    add x15, x15, #8\n    ldrb w5, [x15]\n    str x15, [x6]\n    str w5, [x7]\n");
        assert!(pre.contains("ldrb w5, [x15, #8]!") && !pre.contains("add x15"), "{pre}");
        // Pre-index must not break adjacent load pairing (`ldp`).
        let paired = f("    add x15, x15, #16\n    ldr x1, [x15]\n    ldr x2, [x15, #8]\n    str x1, [x5]\n    str x2, [x6]\n    str x15, [x7]\n");
        assert!(paired.contains("ldp x1, x2, [x15, #0]"), "{paired}");
        // Post-index `ld2` only for the exact transfer size (32 for .4s), never other steps.
        let ld2_ok = f("    ld2 {v28.4s, v29.4s}, [x24]\n    add x24, x24, #32\n    str x24, [x5]\n    str q28, [x6]\n    str q29, [x7]\n");
        assert!(ld2_ok.contains("ld2 {v28.4s, v29.4s}, [x24], #32") && !ld2_ok.contains("add x24"), "{ld2_ok}");
        let ld2_bad = f("    ld2 {v28.4s, v29.4s}, [x24]\n    add x24, x24, #16\n    str x24, [x5]\n    str q28, [x6]\n    str q29, [x7]\n");
        assert!(!ld2_bad.contains("], #16"), "{ld2_bad}");
    }

    #[test]
    fn test_sxtw_folded_into_low_mask() {
        let f = |mask: &str| {
            let input = format!(".type f, %function\nf:\n    orr w3, w3, w4\n    sxtw x3, w3\n    and x0, x3, #{mask}\n    strh w0, [x5]\n    strb w0, [x6]\n    ret\n.size f, .-f\n");
            peephole_optimize(input)
        };
        let result = f("0xffff");
        assert!(result.contains("and w0, w3, #0xffff") && !result.contains("sxtw"), "{result}");
        // A mask reaching the high half keeps the extension.
        let result = f("0xffff00000000");
        assert!(result.contains("sxtw x3, w3"), "{result}");
    }

    #[test]
    fn test_index_folded_into_later_access() {
        // Other loads and NEON ops may come between the add and its access.
        let input = ".type f, %function\nf:\n    add x11, x4, x3\n    ldr q0, [x5, x3]\n    fmul v28.4s, v0.4s, v26.4s\n    ldr q1, [x11]\n    fmla v28.4s, v27.4s, v1.4s\n    str q28, [x5, x3]\n    ret\n.size f, .-f\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("ldr q1, [x4, x3]") && !result.contains("add x11"), "{}", result);
        // Not past a write of the index, or a read of the address register.
        for between in ["    add x3, x3, #16\n", "    str x11, [x6]\n"] {
            let input = format!(".type f, %function\nf:\n    add x11, x4, x3\n{between}    ldr q1, [x11]\n    str q1, [x6]\n    str x3, [x7]\n    ret\n.size f, .-f\n");
            let result = peephole_optimize(input);
            assert!(result.contains("add x11, x4, x3"), "{between}{result}");
        }
    }

    #[test]
    fn test_classify_lane_instructions() {
        let access = |line: &str| classify_access(line, classify_line(line));
        for line in ["    fmla v28.4s, v0.4s, v2.s[0]", "    fmls v28.4s, v0.4s, v17.s[0]", "    fmul v3.4s, v0.4s, v2.s[0]",
                     "    fmla v1.2d, v2.2d, v3.d[1]", "    fmla s0, s1, v2.s[3]",
                     "    ld1 {v0.s}[1], [x3]", "    ld1 {v31.d}[1], [x28]", "    ld1 { v4.b }[15], [x0]"] {
            assert!(access(line) == Access::ReadOnly, "{line}");
        }
        // Writeback, several registers, whole registers and other bases
        // stay unknown.
        for line in ["    ld1 {v0.s}[1], [x3], #4", "    ld1 {v0.s}[1], [x3], x4", "    ld1 {v0.s, v1.s}[1], [x3]",
                     "    ld1 {v0.4s}, [x3]", "    ld1 {v0.16b}, [x3], #16", "    ld1 {v0.s}[1], [sp]",
                     "    ld1r {v0.4s}, [x3]", "    st1 {v0.s}[1], [x3]"] {
            assert!(access(line) == Access::Barrier, "{line}");
        }
        // Spaced or not, the register list names the SIMD register written.
        for line in ["    ld1 {v4.b}[15], [x0]", "    ld1 { v4.b }[15], [x0]"] {
            assert!(writes_vreg(line, 4) && !writes_vreg(line, 0), "{line}");
        }
        // The lane load reads its base, and only that.
        let line = "    ld1 {v0.s}[1], [x3]";
        let info = line_info(line, classify_line(line), &|_| None);
        assert_eq!((info.uses, info.defs), (1 << 3, 0));
        let line = "    fmla v28.4s, v0.4s, v2.s[0]";
        let info = line_info(line, classify_line(line), &|_| None);
        assert_eq!((info.uses, info.defs), (0, 0));
    }

    #[test]
    fn test_step_folded_past_lane_instructions() {
        // A pointer's step goes into its load past other lanes' loads and
        // multiplies by element, but not past a lane load through it.
        let f = |between: &str| peephole_optimize(format!(".type f, %function\nf:\n.LBB1:\n    ldr s0, [x1]\n{between}    add x1, x1, #4\n    subs x5, x5, #1\n    b.ne .LBB1\n    ret\n.size f, .-f\n"));
        let result = f("    ld1 {v0.s}[1], [x2]\n    fmla v28.4s, v0.4s, v2.s[0]\n");
        assert!(result.contains("ldr s0, [x1], #4") && !result.contains("add x1"), "{result}");
        let result = f("    ld1 {v0.s}[1], [x1]\n");
        assert!(result.contains("add x1, x1, #4") && result.contains("ld1 {v0.s}[1], [x1]"), "{result}");
    }

    #[test]
    fn test_small_loops_aligned() {
        let body = |n: usize| "    add x1, x1, x2\n".repeat(n);
        // 5 instructions: 32-byte alignment; 13: 64; 21, or a call or a
        // return: none.
        for (n, extra, align) in [(3, "", Some("5")), (11, "", Some("6")), (19, "", None), (3, "    bl g\n", None),
                                 (3, "    cbz x2, .LBB2\n    ret\n.LBB2:\n", None)] {
            let input = format!(".type f, %function\nf:\n    mov x1, #0\n.LBB1:\n{}{extra}    subs x2, x2, #1\n    b.ne .LBB1\n    mov x0, x1\n    ret\n.size f, .-f\n", body(n));
            let result = peephole_optimize(input);
            match align {
                Some(p) => assert!(result.contains(&format!(".p2align {p}\n.LBB1:")), "{n}: {result}"),
                None => assert!(!result.contains(".p2align"), "{n}: {result}"),
            }
        }
    }

    #[test]
    fn test_offset_folded_into_global_addr() {
        let input = ".type f, %function
f:
    adrp x0, rays
    add x0, x0, :lo12:rays
    add x14, x0, #512
    ldr x12, [x14, x10]
    mov x0, x12
    ret
.size f, .-f
";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("adrp x14, rays+512
    add x14, x14, :lo12:rays+512"), "{}", result);
        assert!(!result.contains("add x14, x0"), "{}", result);
        // Not when the base address is used again, through a GOT entry, or
        // for a symbol named like a register.
        let input = ".type f, %function
f:
    adrp x0, rays
    add x0, x0, :lo12:rays
    add x14, x0, #512
    ldr x12, [x14, x10]
    ldr x13, [x0]
    add x0, x12, x13
    ret
.size f, .-f
";
        assert!(peephole_optimize(input.to_string()).contains("add x14, x0, #512"));
        let input = ".type f, %function
f:
    adrp x0, :got:rays
    ldr x0, [x0, :got_lo12:rays]
    add x14, x0, #512
    ldr x0, [x14]
    ret
.size f, .-f
";
        assert!(peephole_optimize(input.to_string()).contains("add x14, x0, #512"));
        let input = ".type f, %function
f:
    adrp x0, x1
    add x0, x0, :lo12:x1
    add x14, x0, #512
    ldr x0, [x14]
    ret
.size f, .-f
";
        assert!(peephole_optimize(input.to_string()).contains("add x14, x0, #512"));
    }

    #[test]
    fn test_return_register_markers() {
        // x1 is dead at ret when only x0 is returned; nothing is returned in GPRs for void.
        let body = "    mov x1, x5\n    mov x0, x6\n    ret\n.size f, .-f\n";
        let result = peephole_optimize(format!(".type f, %function\nf:\n{}\n{}", RET_X0_MARKER, body));
        assert!(!result.contains("mov x1, x5") && result.contains("mov x0, x6"), "{}", result);
        assert!(!result.contains("ccc_ret_regs"), "{}", result);
        let result = peephole_optimize(format!(".type f, %function\nf:\n{}\n{}", RET_NONE_MARKER, body));
        assert!(!result.contains("mov x1, x5") && !result.contains("mov x0, x6"), "{}", result);
        // Without a marker both stay live.
        let result = peephole_optimize(format!(".type f, %function\nf:\n{}", body));
        assert!(result.contains("mov x1, x5") && result.contains("mov x0, x6"), "{}", result);
    }

    #[test]
    fn test_unreferenced_label_removed() {
        let input = "    b .LBB1\n.LBB1:\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(!result.contains(".LBB1"));
    }

    #[test]
    fn test_cbz_over_branch_fusion() {
        // cbz to a skip label over `b`: invert, and fall through to the true block.
        let input = "    cbz x0, .Lskip_0\n    b .LBB2\n.Lskip_0:\n    b .LBB4\n.LBB2:\n    ret\n.LBB4:\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("cbz x0, .LBB4"), "{}", result);
        assert!(!result.contains("b .LBB2"), "{}", result);
    }

    #[test]
    fn test_copy_propagates_into_cbz() {
        let input = ".type f, %function\nf:\n    mov x0, x12\n    cbz x0, .LBB1\n    mov x0, #1\n    ret\n.LBB1:\n    mov x0, #2\n    ret\n.size f, .-f\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("cbz x12, .LBB1"), "{}", result);
        assert!(!result.contains("mov x0, x12"), "{}", result);
    }

    #[test]
    fn test_one_value_of_a_temporary_takes_the_argument_register() {
        // x11 first holds an address across a branch while x0 is still the
        // parameter, then the count passed in x0: only the count moves.
        let body = "    add x11, x0, #144\n    ldrb w9, [x0, #8]\n    cbz w9, .LBB1\n    ldr x9, [x0, #16]\n    str x9, [x11]\n.LBB1:\n    ldr x2, [x0, #24]\n    ldr x9, [x11, #8]\n    str x9, [x2]\n    ldrb w11, [x2, #4]\n    add x1, x2, #8\n    mov x0, x11\n    bl g\n    mov x0, #0\n";
        let result = peephole_optimize(ret_x0(body));
        assert!(result.contains("add x11, x0, #144") && result.contains("ldrb w0, [x2, #4]"), "{}", result);
        assert!(!result.contains("mov x0, x11"), "{}", result);
        // A value live into the function stays (the incoming x10 is read).
        let body = "    add w10, w10, w1\n    mov x0, x10\n";
        let result = peephole_optimize(ret_x0(body));
        assert!(result.contains("w10, w1"), "{}", result);
    }

    #[test]
    fn test_int_result_extension_before_ret_goes() {
        // getAndInitPage: an int callee's result tested and returned. The
        // test reads w0, and an int return leaves x0's upper half unread.
        let body = "    bl g\n    sxtw x0, w0\n    cbz x0, .LBB1\n    str xzr, [x19]\n    ret\n.LBB1:\n    mov x0, #7\n";
        let input = format!(".globl f\n.type f, %function\nf:\n{RET_W0_MARKER}\n{body}    ret\n.size f, .-f\n");
        let result = peephole_optimize(input);
        assert!(!result.contains("sxtw") && result.contains("cbz w0"), "{}", result);
        // Returning 64 bits, the extension stays.
        let result = peephole_optimize(ret_x0(body));
        assert!(result.contains("sxtw x0, w0"), "{}", result);
    }

    #[test]
    fn test_extension_with_unread_upper_half_is_a_copy() {
        // x10's upper half is never read: the sxtw is a copy, and the
        // copy coalesces (vdbeRecordCompareString's memcmp result).
        let body = "    bl g\n    sxtw x10, w0\n    cmp w0, #0\n    b.le .LBB1\n    ldrsb x0, [x19, #33]\n    ret\n.LBB1:\n    cmp w10, #0\n    cset x0, ge\n";
        let result = peephole_optimize(ret_x0(body));
        assert!(!result.contains("sxtw") && !result.contains("x10"), "{}", result);
    }

    #[test]
    fn test_writeback_base_keeps_its_own_value() {
        // The loop's post-index stores advance x4; the copy after it needs
        // the pointer x15 still holds, so x15 cannot become x4.
        let body = "    ldr x15, [x1]\n    mov x4, x15\n.LBB1:\n    str x2, [x4], #8\n    subs x3, x3, #1\n    b.ne .LBB1\n    mov x4, x15\n    bl g\n    mov x0, #0\n";
        let result = peephole_optimize(ret_x0(body));
        assert!(!result.contains("ldr x4, [x1]"), "{}", result);
    }

    #[test]
    fn test_moved_piece_leaves_deleted_lines_deleted() {
        // The sxtw becomes `mov x10, x0` after the multiply fused into madd;
        // coalescing it moves x0's 24 to a temporary, and the deleted mul
        // that named x0 stays deleted.
        let body = "    sxtw x10, w0\n    ldrsw x11, [x1]\n    mov x0, #24\n    mul x11, x11, x0\n    add x11, x11, x2\n    str x11, [x1]\n    str w10, [x1, #8]\n    mov x0, #0\n";
        let result = peephole_optimize(ret_x0(body));
        assert!(!result.contains("mul"), "{}", result);
    }

    #[test]
    fn test_global_dead_write_across_blocks() {
        // x11 is written before a branch and overwritten on both paths.
        let input = ".type f, %function\nf:\n    mov x11, x1\n    cbz x0, .LBB1\n    mov x11, #1\n    b .LBB2\n.LBB1:\n    mov x11, #2\n.LBB2:\n    mov x0, x11\n    ret\n.size f, .-f\n";
        let result = peephole_optimize(input.to_string());
        // (x11 then takes x0, whose value it returns.)
        assert!(!result.contains(", x1\n"), "{}", result);
        assert!(result.contains("mov x0, #1") && result.contains("mov x0, #2"), "{}", result);
    }

    #[test]
    fn test_global_dead_write_kept_when_live_on_one_path() {
        let input = ".type f, %function\nf:\n    mov x11, x1\n    cbz x0, .LBB1\n    mov x11, #1\n.LBB1:\n    mov x0, x11\n    ret\n.size f, .-f\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("mov x11, x1"), "{}", result);
    }

    #[test]
    fn test_global_dead_write_kept_for_return_and_callee_saved() {
        // x1 (second return register) and x20 (callee-saved) are live at ret.
        let input = ".type f, %function\nf:\n    mov x1, x2\n    mov x20, x3\n    mov x9, x4\n    ret\n.size f, .-f\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("mov x1, x2") && result.contains("mov x20, x3"), "{}", result);
        assert!(!result.contains("mov x9, x4"), "{}", result);
    }

    #[test]
    fn test_global_dead_write_kept_before_indirect_branch_and_calls() {
        let input = ".type f, %function\nf:\n    mov x3, x9\n    bl g\n    mov x11, x9\n    br x10\n.size f, .-f\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("mov x3, x9"), "call argument: {}", result);
        assert!(result.contains("mov x11, x9"), "indirect branch: {}", result);
    }

    #[test]
    fn test_global_dead_write_through_jump_table() {
        // The dispatch reads x14 and goes to the table's labels only: x0 and
        // x11 are dead there, x12 is read by a target.
        let input = ".type f, %function\nf:\n    mov x0, x14\n    mov x11, x9\n    mov x12, x9\n    adr x17, .Ljt_1\n    ldr w16, [x17, x14, lsl #2]\n    add x17, x17, w16, sxtw\n    br x17\n.p2align 2\n.Ljt_1:\n    .word .LBB1 - .Ljt_1\n    .word .LBB2 - .Ljt_1\n.LBB1:\n    mov x0, #1\n    ret\n.LBB2:\n    mov x0, x12\n    ret\n.size f, .-f\n";
        let result = peephole_optimize(input.to_string());
        assert!(!result.contains("mov x0, x14"), "{}", result);
        assert!(!result.contains("mov x11, x9"), "{}", result);
        assert!(result.contains("mov x12, x9") || result.contains("mov x0, x9"), "{}", result);
        assert!(result.contains(".word .LBB1 - .Ljt_1"), "{}", result);
    }

    #[test]
    fn test_zero_extend_of_narrow_load_removed() {
        let input = "    ldrb w14, [x10, #1]\n    and x0, x14, #0xff\n    str x0, [x9]\n    ldrh w15, [x10]\n    and x15, x15, #0xffff\n    str x15, [x9]\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(!result.contains("#0xff"), "{}", result);
        // A full-width load leaves the mask needed.
        let input = "    ldr x14, [x10]\n    and x0, x14, #0xff\n    str x0, [x9]\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("and x0, x14, #0xff"), "{}", result);
    }

    #[test]
    fn test_w_self_move_after_w_write_removed() {
        // A w write (here an inline asm's crc32cx, from arm_acle.h) already
        // zero-extends: a CRC loop's `mov w22, w22` was on its critical path.
        let input = "    crc32cx w22, w22, x23\n    mov w22, w22\n    str x22, [x9]\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(!result.contains("mov w22, w22"), "{}", result);
        // After a 64-bit write it zero-extends, and stays.
        let input = "    lsr x22, x10, #3\n    mov w22, w22\n    str x22, [x9]\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("mov w22, w22"), "{}", result);
    }

    #[test]
    fn test_repeated_frame_address_removed() {
        let input = "    add x1, sp, #32\n    ldr x2, [x1, x3, lsl #3]\n    add x1, sp, #32\n    str x2, [x1, x4, lsl #3]\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert_eq!(result.matches("add x1, sp, #32").count(), 1, "{}", result);
        // Kept after x1 is overwritten.
        let input = "    add x1, sp, #32\n    ldr x2, [x1, x3, lsl #3]\n    ldr x1, [x2]\n    add x1, sp, #32\n    str x2, [x1, x4, lsl #3]\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert_eq!(result.matches("add x1, sp, #32").count(), 2, "{}", result);
    }

    #[test]
    fn test_shift_folded_past_unrelated_line() {
        let input = ".type f, %function\nf:\n    lsl x14, x0, #3\n    add x1, sp, #32\n    add x14, x1, x14\n    ldr x2, [x14]\n    str x2, [x9]\n    ret\n.size f, .-f\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("ldr x2, [x1, x0, lsl #3]"), "{}", result);
        assert!(!result.contains("lsl x14"), "{}", result);
    }

    #[test]
    fn test_sign_extend_dead_through_copy() {
        // Only the low half of x10 is read after the copy.
        let input = ".type f, %function\nf:\n    add w11, w10, #1\n    sxtw x11, w11\n    mov x10, x11\n    add x0, x13, w10, sxtw #3\n    ret\n.size f, .-f\n";
        let result = peephole_optimize(input.to_string());
        assert!(!result.contains("sxtw x11"), "{}", result);
        // A full-width read of the copy keeps it.
        let input = ".type f, %function\nf:\n    add w11, w10, #1\n    sxtw x11, w11\n    mov x10, x11\n    str x10, [x9]\n    ret\n.size f, .-f\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("sxtw x11"), "{}", result);
    }

    #[test]
    fn test_switch_dispatch_copied_into_cases() {
        let dispatch = ".LBB1:\n    ldrb w14, [x10], #1\n    cmp x14, #2\n    b.hs .LBB9\n    adr x17, .Ljt_1\n    ldr w16, [x17, x14, lsl #2]\n    add x17, x17, w16, sxtw\n    br x17\n.p2align 2\n.Ljt_1:\n    .word .LBB2 - .Ljt_1\n    .word .LBB3 - .Ljt_1\n";
        let cases = ".LBB2:\n    add x0, x0, #1\n    b .LBB1\n.LBB3:\n    sub x0, x0, #1\n    b .LBB1\n.LBB9:\n    ret\n";
        let input = format!(".type f, %function\nf:\n    b .LBB1\n{}{}.size f, .-f\n", dispatch, cases);
        let result = peephole_optimize(input);
        assert_eq!(result.matches("br x17").count(), 3, "{}", result);
        assert_eq!(result.matches(".LBB1:").count(), 1, "{}", result);
        // Not with a call in the dispatch.
        let input = format!(".type f, %function\nf:\n    b .LBB1\n{}{}.size f, .-f\n",
                            dispatch.replace("    cmp x14, #2\n", "    bl g\n    cmp x14, #2\n"), cases);
        let result = peephole_optimize(input);
        assert_eq!(result.matches("br x17").count(), 1, "{}", result);
    }

    #[test]
    fn test_jump_to_test_block_becomes_its_copy() {
        // A rotated loop's latch: the copy branches back to the body and
        // falls through to the exit's label.
        let input = ".type f, %function\nf:\n    cmp x1, #0\n    b.gt .LBB1\n    b .LBB9\n.LBB2:\n    sub x1, x1, #1\n    cmp x1, #0\n    b.le .LBB9\n.LBB1:\n    ldrb w12, [x0]\n    cbz w12, .LBB9\n    add x0, x0, #1\n    b .LBB2\n.LBB9:\n    mov x0, x1\n    ret\n.size f, .-f\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("    add x0, x0, #1\n    sub x1, x1, #1\n    cmp x1, #0\n    b.gt .LBB1\n.LBB9:"), "{}", result);
        // A branch back is kept, then a jump to the fall-through.
        let input = ".type f, %function\nf:\n.LBB1:\n    add x2, x2, #1\n    ldrb w12, [x0, x2]\n    cbz w12, .LBB3\n    add x4, x4, x12\n    b .LBB5\n.LBB3:\n    add x0, x0, #1\n.LBB5:\n    cmp x2, x3\n    b.lo .LBB1\n.LBB6:\n    add x0, x2, x4\n    ret\n.size f, .-f\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("    add x4, x4, x12\n    cmp x2, x3\n    b.lo .LBB1\n    b .Lfall_0\n"), "{}", result);
        // A tbz in a small function, its fall-through given a label.
        let input = input.replace("cmp x2, x3\n    b.lo .LBB1", "tbz x2, #3, .LBB1");
        let result = peephole_optimize(input);
        assert!(result.contains("    add x4, x4, x12\n    tbz x2, #3, .LBB1\n    b .Lfall_0\n"), "{}", result);
    }

    #[test]
    fn test_global_dead_write_skips_setjmp_functions() {
        let input = ".type f, %function\nf:\n    bl setjmp\n    mov x11, x1\n    cbz x0, .LBB1\n    mov x11, #1\n.LBB1:\n    mov x11, #2\n    mov x0, x11\n    ret\n.size f, .-f\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("mov x11, x1"), "{}", result);
    }

    #[test]
    fn test_self_move() {
        let input = "    mov x0, x0\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(!result.contains("mov x0, x0"));
    }

    #[test]
    fn test_branch_over_branch_fusion() {
        let input = "    b.ge .Lskip_0\n    b .LBB2\n.Lskip_0:\n    b .LBB4\n";
        let result = peephole_optimize(input.to_string());
        // Should become: b.lt .LBB2 (inverted ge → lt)
        assert!(result.contains("b.lt .LBB2"));
        // The unconditional branch to LBB2 should be eliminated
        assert!(!result.contains("    b .LBB2\n"));
    }

    /// Fused only when the label is within b.cond's range, before or after.
    #[test]
    fn test_branch_over_branch_kept_for_far_target() {
        let fuse = |gap: usize, label_first: bool| {
            let filler = vec!["    add x1, x1, #1".to_string(); gap];
            let target = vec![".LBB2:".to_string(), "    ret".to_string()];
            let branch = ["    b.ge .Lskip_0", "    b .LBB2", ".Lskip_0:", "    ret"].map(String::from).to_vec();
            let mut lines = if label_first { [target, filler, branch].concat() } else { [branch, filler, target].concat() };
            let mut kinds: Vec<LineKind> = lines.iter().map(|l| classify_line(l)).collect();
            let n = lines.len();
            fuse_branch_over_branch(&mut lines, &mut kinds, n)
        };
        assert!(fuse(1000, false));
        assert!(fuse(1000, true));
        assert!(!fuse(COND_BRANCH_SAFE_DISTANCE, false));
        assert!(!fuse(COND_BRANCH_SAFE_DISTANCE, true));
    }

    /// Liveness reparses a line whose text changed since it was last seen.
    #[test]
    fn test_liveness_follows_changed_lines() {
        let mut lines = ["    add x9, x9, #1", "    mov x1, x2", "    mov x0, x1", "    ret"].map(String::from).to_vec();
        let kinds: Vec<LineKind> = lines.iter().map(|l| classify_line(l)).collect();
        let (live, _) = function_liveness(&lines, &kinds, 0, 4).unwrap();
        assert!(live[0] & (1 << 2) != 0 && live[0] & (1 << 3) == 0);
        lines[1] = "    mov x1, x3".to_string();
        let kinds: Vec<LineKind> = lines.iter().map(|l| classify_line(l)).collect();
        let (live, _) = function_liveness(&lines, &kinds, 0, 4).unwrap();
        assert!(live[0] & (1 << 3) != 0 && live[0] & (1 << 2) == 0);
    }

    /// A function returning early without touching the frame builds it only
    /// on the path that calls, after the early return.
    fn wrap_input(fast: &str) -> String {
        format!(".type f, %function\nf:\n.cfi_startproc\n    stp x29, x30, [sp, #-32]!\n    .cfi_def_cfa_offset 32\n    \
                 .cfi_offset x29, -32\n    .cfi_offset x30, -24\n    mov x29, sp\n    .cfi_def_cfa_register x29\n    \
                 str x20, [sp, #16]\n{fast}    cbnz w0, .L1\n    mov x0, #7\n    ldr x20, [sp, #16]\n    \
                 ldp x29, x30, [sp], #32\n    ret\n.L1:\n    mov x20, x1\n    bl g\n    add x0, x0, x20\n    \
                 ldr x20, [sp, #16]\n    ldp x29, x30, [sp], #32\n    ret\n.cfi_endproc\n.size f, .-f\n")
    }

    #[test]
    fn test_shrink_wrap_moves_prologue_past_early_return() {
        let result = peephole_optimize(wrap_input(""));
        let fast = result.find("mov x0, #7\n    ret").expect("fast return without epilogue");
        let prologue = result.find("stp x29, x30, [sp, #-32]!").unwrap();
        assert!(fast < prologue && result.find(".cfi_def_cfa_offset 32").unwrap() > prologue, "{result}");
        assert!(result.contains("cbnz w0, .Lsw_0\n"), "{result}");
        assert!(result.find(".Lsw_0:").unwrap() < prologue && prologue < result.find(".L1:").unwrap(), "{result}");
        // A fast path reading a callee-saved register keeps the frame first.
        let kept = peephole_optimize(wrap_input("    mov x0, x21\n"));
        assert!(kept.find("stp x29, x30").unwrap() < kept.find("cbnz").unwrap(), "{kept}");
        assert!(!kept.contains(".Lsw_"), "{kept}");
    }

    #[test]
    fn test_shrink_wrap_copies_prologue_to_each_slow_entry() {
        let head = ".type f, %function\nf:\n.cfi_startproc\n    stp x29, x30, [sp, #-32]!\n    .cfi_def_cfa_offset 32\n    \
                    .cfi_offset x29, -32\n    .cfi_offset x30, -24\n    mov x29, sp\n    .cfi_def_cfa_register x29\n    \
                    str x20, [sp, #16]\n";
        let slow = |l: &str, f: &str, back: &str| format!("{l}:\n    mov x20, x1\n    bl {f}\n{back}    add x0, x0, x20\n    \
                    ldr x20, [sp, #16]\n    ldp x29, x30, [sp], #32\n    ret\n");
        let body = |back: &str| format!("{head}.L0:\n    cbz w0, .L2\n    cbnz w2, .L1\n    mov x0, #7\n    ldr x20, [sp, #16]\n    \
                    ldp x29, x30, [sp], #32\n    ret\n{}{}.cfi_endproc\n.size f, .-f\n", slow(".L1", "g", ""), slow(".L2", "h", back));
        let result = peephole_optimize(body(""));
        assert!(result.contains("cbz w0, .Lsw_1\n") && result.contains("cbnz w2, .Lsw_0\n"), "{result}");
        assert_eq!(result.matches("stp x29, x30, [sp, #-32]!").count(), 2, "{result}");
        let (s0, s1) = (result.find(".Lsw_0:").unwrap(), result.find(".Lsw_1:").unwrap());
        assert!(result.find("mov x0, #7\n    ret").unwrap() < s0 && s0 < result.find(".L1:").unwrap(), "{result}");
        assert!(result.find(".L1:").unwrap() < s1 && s1 < result.find(".L2:").unwrap(), "{result}");
        assert!(result[s0..s1].contains(".cfi_remember_state") && result[s1..].contains(".cfi_restore_state"), "{result}");
        // Not when a later block goes back into the frameless blocks: they
        // would run into the prologue again.
        let kept = peephole_optimize(body("    cbz w0, .L0\n"));
        assert!(!kept.contains(".Lsw_"), "{kept}");
    }

    /// Functions are optimized one at a time, unless a function's label is
    /// used outside it: a computed goto's label table keeps its blocks.
    #[test]
    fn test_functions_optimized_one_at_a_time() {
        let f = ".type f, %function\nf:\n    adrp x0, .Lstr0\n    ret\n.size f, .-f\n";
        let g = ".type g, %function\ng:\n    ldr x0, [x0]\n    br x0\n.LBB2:\n    mov x0, #20\n    ret\n.size g, .-g\n";
        let data = ".section .rodata\n.Lstr0:\n    .byte 0\n";
        let chunks = |asm: &str| {
            let lines: Vec<String> = asm.lines().map(String::from).collect();
            let kinds: Vec<LineKind> = lines.iter().map(|l| classify_line(l)).collect();
            local_chunks(&lines, &kinds, lines.len())
        };
        assert_eq!(chunks(&format!("{f}{g}{data}")), Some(vec![(0, 4), (5, 12)]));
        let table = format!("{f}{g}{data}g.labels:\n    .quad .LBB2\n");
        assert_eq!(chunks(&table), None);
        assert!(peephole_optimize(table).contains(".LBB2:\n    mov x0, #20"));
    }

    #[test]
    fn test_move_chain() {
        let input = "    mov x0, x14\n    mov x13, x0\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("mov x13, x14"));
    }

    #[test]
    fn test_move_imm_chain() {
        let input = "    mov x0, #0\n    mov x14, x0\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("mov x14, #0"));
    }

    #[test]
    fn test_store_loadsw_fusion() {
        let input = "    str w1, [sp, #24]\n    ldrsw x0, [sp, #24]\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(!result.contains("ldrsw"));
        assert!(result.contains("sxtw x0, w1"));
    }

    // ── Global store forwarding tests ─────────────────────────────────

    #[test]
    #[ignore] // GSF is disabled due to correctness bug in complex float-array code
    fn test_gsf_same_reg_elimination() {
        // Store x0 then load x0 from same slot (non-adjacent) — load is dead
        let input = "\
    str x0, [sp, #16]\n\
    add x1, x2, x3\n\
    ldr x0, [sp, #16]\n\
    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("str x0, [sp, #16]"));
        assert!(!result.contains("ldr x0, [sp, #16]"));
    }

    #[test]
    #[ignore] // GSF is disabled due to correctness bug in complex float-array code
    fn test_gsf_different_reg_forwarding() {
        // Store x5 then load x10 from same slot — replace load with mov
        let input = "\
    str x5, [sp, #32]\n\
    add x1, x2, x3\n\
    ldr x10, [sp, #32]\n\
    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("str x5, [sp, #32]"));
        assert!(!result.contains("ldr x10, [sp, #32]"));
        assert!(result.contains("mov x10, x5"));
    }

    #[test]
    fn test_gsf_invalidation_on_reg_overwrite() {
        // After x0 is overwritten, the mapping slot 16 → x0 is stale
        let input = "\
    str x0, [sp, #16]\n\
    mov x0, #42\n\
    ldr x1, [sp, #16]\n\
    ret\n";
        let result = peephole_optimize(input.to_string());
        // The load should NOT be forwarded since x0 was overwritten
        assert!(result.contains("ldr x1, [sp, #16]"));
    }

    #[test]
    fn test_gsf_invalidation_at_jump_target() {
        // Mappings are invalidated at jump target labels
        let input = "\
    cbz x0, .LBB1\n\
    str x5, [sp, #16]\n\
    b .LBB1\n\
.LBB1:\n\
    ldr x5, [sp, #16]\n\
    ret\n";
        let result = peephole_optimize(input.to_string());
        // .LBB1 is a jump target, so mappings are invalidated
        assert!(result.contains("ldr x5, [sp, #16]"));
    }

    #[test]
    #[ignore] // GSF is disabled due to correctness bug in complex float-array code
    fn test_gsf_word_forwarding() {
        // Word store forwarded to word load
        let input = "\
    str w3, [sp, #24]\n\
    add x1, x2, x4\n\
    ldr w5, [sp, #24]\n\
    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(!result.contains("ldr w5, [sp, #24]"));
        assert!(result.contains("mov w5, w3"));
    }

    #[test]
    #[ignore] // GSF is disabled due to correctness bug in complex float-array code
    fn test_gsf_ldrsw_forwarding() {
        // Word store forwarded to sign-extending load
        let input = "\
    str w1, [sp, #24]\n\
    add x2, x3, x4\n\
    ldrsw x5, [sp, #24]\n\
    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(!result.contains("ldrsw x5, [sp, #24]"));
        assert!(result.contains("sxtw x5, w1"));
    }

    // ── Copy propagation tests ───────────────────────────────────────

    #[test]
    fn test_copy_prop_word_boundary() {
        // Ensure "x1" doesn't match inside "x11"
        assert_eq!(
            replace_whole_word("x11, x1", "x1", "x5"),
            "x11, x5"
        );
    }

    #[test]
    fn test_copy_prop_no_false_match() {
        // x10 should not be affected when replacing x1
        assert_eq!(
            replace_whole_word("x10", "x1", "x5"),
            "x10"
        );
    }

    // ── Dead store elimination tests ─────────────────────────────────

    #[test]
    fn test_dse_with_address_taken() {
        // When sp address is taken, no stores should be eliminated
        let input = "\
    str w0, [sp, #16]\n\
    add x1, sp, #16\n\
    ret\n";
        let result = peephole_optimize(input.to_string());
        // Store must be preserved because address of stack slot is taken
        assert!(result.contains("str w0, [sp, #16]"));
    }

    #[test]
    fn test_retarget_result_into_dest_reg() {
        let input = "    add x0, x21, x13\n    mov x22, x0\n    mov x0, #1\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("add x22, x21, x13"), "{}", result);
        assert!(!result.contains("mov x22, x0"), "{}", result);
    }

    #[test]
    fn test_retarget_keeps_live_scratch() {
        // x0 is read after the copy, so the add must still write x0.
        let input = "    add x0, x21, x13\n    mov x22, x0\n    str x0, [x9]\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("add x0, x21, x13"), "{}", result);
    }

    #[test]
    fn test_dead_write_removed() {
        let input = "    mov x0, x21\n    mov x0, #5\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(!result.contains("mov x0, x21"), "{}", result);
    }

    #[test]
    fn test_dead_write_kept_before_call() {
        // bl reads x0-x7 implicitly.
        let input = "    mov x0, x21\n    bl foo\n    mov x0, #5\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("mov x0, x21"), "{}", result);
    }

    #[test]
    fn test_dead_load_not_removed() {
        // The load may be volatile or MMIO.
        let input = "    ldr x0, [x9]\n    mov x0, #5\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("ldr x0, [x9]"), "{}", result);
    }

    #[test]
    fn test_dead_write_kept_before_unknown_instruction() {
        // svc reads x8 (and x0-x5) implicitly.
        let input = "    mov x8, #64\n    svc #0\n    mov x8, #1\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("mov x8, #64"), "{}", result);
    }

    #[test]
    fn test_neon_lane_writes_read_one_gpr() {
        // dup/ins read their GPR source and write no GPR, so the dead copy
        // to x10 goes and the source is propagated into the lane writes.
        let input = "    mov w0, w20\n    mov x10, x0\n    dup v27.4s, w0\n    neg x0, x0\n    ins v27.s[1], w0\n    mov x10, #1\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(!result.contains("mov x10, x0"), "{}", result);
        assert!(result.contains("ins v27.s[1], w0"), "{}", result);
    }

    #[test]
    fn test_forward_copy_propagation() {
        let input = "    mov x1, x22\n    add x0, x1, x13\n    str x1, [x9]\n    mov x1, #0\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("add x0, x22, x13"), "{}", result);
        assert!(result.contains("str x22, [x9]"), "{}", result);
    }

    #[test]
    fn test_copy_propagation_stops_at_redefinition() {
        let input = "    mov x1, x22\n    mov x22, #7\n    add x0, x1, x13\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("add x0, x1, x13"), "{}", result);
    }

    #[test]
    fn test_copy_propagation_skips_symbols() {
        // A symbol named like a register must not be rewritten.
        let input = "    mov x1, x22\n    add x0, x0, :lo12:x1\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains(":lo12:x1"), "{}", result);
    }

    #[test]
    fn test_step_folded_into_access() {
        let input = "L1:\n    ldrsw x13, [x10]\n    add x10, x10, #4\n    strb w13, [x11]\n    sub x11, x11, #1\n    cmp x10, x12\n    b.lo L1\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("ldrsw x13, [x10], #4"), "{}", result);
        assert!(result.contains("strb w13, [x11], #-1"), "{}", result);
        assert!(!result.contains("add x10"), "{}", result);
    }

    #[test]
    fn test_step_not_folded() {
        // A load into its own base, and a step too large for the immediate.
        let input = "L1:\n    ldr x10, [x10]\n    add x10, x10, #8\n    ldr x13, [x11]\n    add x11, x11, #256\n    str x13, [x9]\n    cmp x10, x12\n    b.lo L1\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("ldr x10, [x10]\n"), "{}", result);
        assert!(result.contains("add x11, x11, #256"), "{}", result);
    }

    #[test]
    fn test_halfword_swap_becomes_rev16() {
        // get2byte: a halfword load, swapped, zero-extended and masked.
        let input = "    ldrh w12, [x12, x21, lsl #1]\n    rev w0, w12\n    lsr w0, w0, #16\n    and x12, x0, #0xffff\n    and x0, x11, x12\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("rev16 w"), "{}", result);
        assert!(!result.contains("rev w"), "{}", result);
        assert!(!result.contains("#0xffff"), "{}", result);
    }

    #[test]
    fn test_word_swap_not_rev16() {
        // The upper half of a 32-bit load is not known zero: the shift
        // drops the swapped low half, which rev16 would keep.
        let input = "    ldr w12, [x12]\n    rev w0, w12\n    lsr w0, w0, #16\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(!result.contains("rev16"), "{}", result);
        // Nor when the swap's own result is still read.
        let input = "    ldrh w12, [x12]\n    rev w0, w12\n    lsr w1, w0, #16\n    add x0, x0, x1\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(!result.contains("rev16"), "{}", result);
    }

    #[test]
    fn test_signed_byte_load_masked_becomes_ldrb() {
        // (unsigned char)z[i]: the mask goes with the sign extension.
        let input = "    ldrsb x12, [x20, x21]\n    and x12, x12, #0xff\n    ldrb w0, [x13, x12]\n    ret\n";
        let result = peephole_optimize(input.to_string());
        assert!(result.contains("ldrb w12, [x20, x21]"), "{}", result);
        assert!(!result.contains("ldrsb") && !result.contains("#0xff"), "{}", result);
        // A narrower mask into another register, the loaded one dead, stays.
        let result = peephole_optimize(frame("    ldrsh w12, [x1]\n    and w0, w12, #0xff0\n"));
        assert!(result.contains("ldrh w12, [x1]") && result.contains("#0xff0"), "{}", result);
    }

    #[test]
    fn test_signed_load_still_read_stays_signed() {
        // The signed value is read after the mask into another register.
        let result = peephole_optimize(frame("    ldrsb x12, [x1]\n    and x13, x12, #0xff\n    add x0, x12, x13\n"));
        assert!(result.contains("ldrsb x12"), "{}", result);
        // A mask wider than the loaded byte keeps sign bits.
        let result = peephole_optimize(frame("    ldrsb x12, [x1]\n    and x0, x12, #0xfff\n"));
        assert!(result.contains("ldrsb"), "{}", result);
    }

    /// A function with a frame record around the given body.
    fn framed(marker: &str, body: &str) -> String {
        format!(".globl f\n.type f, %function\nf:\n.cfi_startproc\n    stp x29, x30, [sp, #-32]!\n    .cfi_def_cfa_offset 32\n    .cfi_offset x29, -32\n    .cfi_offset x30, -24\n    mov x29, sp\n    .cfi_def_cfa_register x29\n{marker}\n    str x20, [sp, #16]\n{body}    ldr x20, [sp, #16]\n    ldp x29, x30, [sp], #32\n    ret\n.cfi_endproc\n.size f, .-f\n")
    }

    #[test]
    fn test_call_into_epilogue_becomes_tail_call() {
        let body = "    mov x20, x0\n    cbz x0, .L1\n    bl g\n    b .L2\n.L1:\n    add x0, x20, #1\n.L2:\n";
        let result = peephole_optimize(framed(RET_X0_MARKER, body));
        assert!(result.contains("    b g\n") && !result.contains("bl g"), "{}", result);
        // The restore comes first (Phase 4 then drops the frame record, the
        // function being a leaf: `ldr x20, [sp], #16; b g`).
        let b = result.find("    b g\n").unwrap();
        assert!(result[..b].ends_with("    ldr x20, [sp], #16\n"), "{}", result);
        // A 32-bit result's extension goes; a 64-bit one's is a conversion.
        let body = "    mov x20, x0\n    bl g\n    sxtw x0, w0\n";
        assert!(peephole_optimize(framed(RET_W0_MARKER, body)).contains("    b g\n"));
        assert!(peephole_optimize(framed(RET_X0_MARKER, body)).contains("bl g"));
    }

    #[test]
    fn test_no_tail_call_with_frame_address() {
        // A local's address may reach the callee.
        let body = "    add x0, sp, #24\n    bl g\n";
        assert!(peephole_optimize(framed(RET_X0_MARKER, body)).contains("bl g"));
        // Work after the call, a stack argument's pop, or setjmp.
        for body in ["    bl g\n    add x0, x0, #1\n", "    sub sp, sp, #16\n    bl g\n    add sp, sp, #16\n", "    bl setjmp\n"] {
            let result = peephole_optimize(framed(RET_X0_MARKER, body));
            assert!(result.contains("bl "), "{}", result);
        }
    }

    #[test]
    fn test_jump_to_return_block_copied() {
        let asm = ".globl f\n.type f, %function\nf:\n    cbz x0, .L1\n    add x1, x1, #1\n    b .L2\n.L1:\n    sub x1, x1, #1\n.L2:\n    and x0, x1, #0xffff\n    ret\n.size f, .-f\n";
        let result = peephole_optimize(asm.to_string());
        assert!(!result.contains("b .L2") && result.matches("and x0, x1, #0xffff\n    ret").count() == 2, "{}", result);
        // Not a block with a branch in it.
        let asm = asm.replace("    and x0", "    cbz x1, .L1\n    and x0");
        let result = peephole_optimize(asm);
        assert_eq!(result.matches("and x0, x1, #0xffff").count(), 1, "{}", result);
    }

    fn ret_x0(body: &str) -> String {
        format!(".globl f\n.type f, %function\nf:\n{RET_X0_MARKER}\n{body}    ret\n.size f, .-f\n")
    }

    #[test]
    fn test_low_mask_below_power_of_two_is_a_test() {
        let f = |cmp: &str, b: &str, after: &str| ret_x0(&format!(
            "    add x11, x12, x10\n    strh w11, [x2, #22]\n    and x11, x11, #0xffff\n    {cmp}\n    {b} .LBB1\n    mov x0, #4\n    strh w0, [x2, #22]\n.LBB1:\n{after}    mov x0, #1\n"));
        let result = peephole_optimize(f("cmp w11, #4", "b.ge", ""));
        assert!(result.contains("tst w11, #0xfffc") && result.contains("b.ne .LBB1") && !result.contains("and x11"), "{}", result);
        let result = peephole_optimize(f("cmp w11, #16", "b.lo", ""));
        assert!(result.contains("tst w11, #0xfff0") && result.contains("b.eq .LBB1"), "{}", result);
        // Not for a bound that is no power of two, nor a condition other than
        // below/at least, nor with the masked value read again.
        for body in [f("cmp w11, #5", "b.ge", ""), f("cmp w11, #4", "b.gt", ""),
                     f("cmp w11, #4", "b.ge", "    str x11, [x3]\n")] {
            assert!(peephole_optimize(body.clone()).contains("and x11, x11, #0xffff"), "{}", peephole_optimize(body));
        }
    }

    #[test]
    fn test_indirect_call_through_argument_register_reads_it() {
        // The function pointer waits in x4, which the call's argument marker
        // (x0-x2) does not name: the copy into it stays.
        let body = "    stp x29, x30, [sp, #-16]!\n    mov x29, sp\n    mov x4, x3\n    mov x0, #1\n    .ccc_call_uses 0x7\n    blr x4\n    ldp x29, x30, [sp], #16\n";
        let result = peephole_optimize(ret_x0(body));
        assert!(result.contains("mov x4, x3") || result.contains("blr x3") || result.contains("br x3"), "{}", result);
    }

    #[test]
    fn test_temporary_takes_argument_register() {
        // The parameter stays in x0 and the result is computed there.
        let body = "    mov x11, x0\n    ldr x12, [x11]\n    add x11, x11, x12\n    mov x0, x11\n";
        let result = peephole_optimize(ret_x0(body));
        assert!(!result.contains("x11") && result.contains("add x0, x0, x12"), "{}", result);
        assert_eq!(rename_gpr("ldr w11, [x11, #8]", 11, 1), "ldr w1, [x1, #8]");
        assert_eq!(rename_gpr("adrp x11, _x11@PAGE", 11, 1), "adrp x1, _x11@PAGE");
    }

    #[test]
    fn test_scratch_piece_moves_aside_for_parameter() {
        // x0's table address moves to a free temporary; the parameter stays.
        let body = "    mov x11, x0\n    adrp x0, tbl\n    add x0, x0, :lo12:tbl\n    ldrb w12, [x0, x1]\n    ldr x13, [x11, x12]\n    mov x0, x13\n";
        let result = peephole_optimize(ret_x0(body));
        assert!(!result.contains("x11") && result.contains("adrp x9, tbl") && result.contains("[x0, x12]"), "{}", result);
        // Not a piece that crosses a label.
        let body = "    mov x11, x0\n    adrp x0, tbl\n.L1:\n    add x0, x0, :lo12:tbl\n    ldrb w12, [x0, x1]\n    ldr x13, [x11, x12]\n    cbz x13, .L1\n    mov x0, x13\n";
        assert!(peephole_optimize(ret_x0(body)).contains("adrp x0, tbl"));
    }

    #[test]
    fn test_live_temporary_keeps_its_register() {
        // x0 changes while x11 still holds the parameter, or the call
        // changes it.
        for body in ["    mov x11, x0\n    mov x0, #5\n    add x0, x0, x11\n",
                     "    mov x11, x0\n    ldp x11, x0, [x11]\n    add x0, x0, x11\n"] {
            assert!(peephole_optimize(ret_x0(body)).contains("x11"), "{}", body);
        }
    }
}
