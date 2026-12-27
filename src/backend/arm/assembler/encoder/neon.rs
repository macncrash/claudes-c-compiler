use super::*;
use crate::backend::arm::assembler::parser::Operand;

// ── NEON/SIMD ────────────────────────────────────────────────────────────

/// Helper to extract register number from a RegArrangement operand
pub(crate) fn get_neon_reg(operands: &[Operand], idx: usize) -> Result<(u32, String), String> {
    match operands.get(idx) {
        Some(Operand::RegArrangement { reg, arrangement }) => {
            let num = parse_reg_num(reg)
                .ok_or_else(|| format!("invalid NEON register: {}", reg))?;
            Ok((num, arrangement.clone()))
        }
        Some(Operand::Reg(name)) => {
            let num = parse_reg_num(name)
                .ok_or_else(|| format!("invalid register: {}", name))?;
            Ok((num, String::new()))
        }
        other => Err(format!("expected NEON register at operand {}, got {:?}", idx, other)),
    }
}

pub(crate) fn encode_cnt(operands: &[Operand]) -> Result<EncodeResult, String> {
    // CNT Vd.<T>, Vn.<T>
    // Encoding: 0 Q 00 1110 size 10 0000 0101 10 Rn Rd
    // Only valid for .8b (Q=0) and .16b (Q=1)
    if operands.len() < 2 {
        return Err("cnt requires 2 operands".to_string());
    }
    let (rd, arr_d) = get_neon_reg(operands, 0)?;
    let (rn, _arr_n) = get_neon_reg(operands, 1)?;

    let q: u32 = if arr_d == "16b" { 1 } else { 0 }; // .8b -> Q=0, .16b -> Q=1

    // 0 Q 00 1110 00 10 0000 0101 10 Rn Rd
    let word = ((q << 30) | (0b001110 << 24)) | (0b100000 << 16)
        | (0b010110 << 10) | (rn << 5) | rd;
    Ok(EncodeResult::Word(word))
}

// ── NEON three-same register operations ──────────────────────────────────

/// Get Q bit and size from arrangement specifier.
pub(crate) fn neon_arr_to_q_size(arr: &str) -> Result<(u32, u32), String> {
    match arr {
        "8b" => Ok((0, 0b00)),
        "16b" => Ok((1, 0b00)),
        "4h" => Ok((0, 0b01)),
        "8h" => Ok((1, 0b01)),
        "2s" => Ok((0, 0b10)),
        "4s" => Ok((1, 0b10)),
        "1d" => Ok((0, 0b11)),
        "2d" => Ok((1, 0b11)),
        _ => Err(format!("unsupported NEON arrangement: {}", arr)),
    }
}

/// Encode NEON UXTL/SXTL (unsigned/signed extend long).
/// These are aliases for USHLL/SSHLL with shift #0.
///
/// Format: 0 Q U 011110 immh immb 10100 1 Rn Rd
pub(crate) fn encode_neon_xtl(operands: &[Operand], u_bit: u32, is_high: bool) -> Result<EncodeResult, String> {
    if operands.len() < 2 {
        return Err("NEON uxtl/sxtl requires 2 operands".to_string());
    }
    let (rd, _arr_d) = get_neon_reg(operands, 0)?;
    let (rn, arr_n) = get_neon_reg(operands, 1)?;

    // immh encodes the source element size, immb=0 (shift=0)
    let immh = match arr_n.as_str() {
        "8b" | "16b" => 0b0001u32,
        "4h" | "8h" => 0b0010,
        "2s" | "4s" => 0b0100,
        _ => return Err(format!("uxtl/sxtl: unsupported source arrangement: {}", arr_n)),
    };

    let q = if is_high { 1u32 } else { 0 };

    // 0 Q U 011110 immh immb 10100 1 Rn Rd
    let word = (q << 30) | (u_bit << 29) | (0b011110 << 23) | (immh << 19)
        | (0b101001 << 10) | (rn << 5) | rd;
    Ok(EncodeResult::Word(word))
}

/// Encode NEON logical operations: ORR/AND/EOR Vd.T, Vn.T, Vm.T
pub(crate) fn encode_neon_logical(operands: &[Operand], opc: u32) -> Result<EncodeResult, String> {
    let (rd, arr_d) = get_neon_reg(operands, 0)?;
    let (rn, _arr_n) = get_neon_reg(operands, 1)?;
    let (rm, _arr_m) = get_neon_reg(operands, 2)?;

    let q: u32 = if arr_d == "16b" { 1 } else { 0 };

    // NEON logical three-same:
    // ORR: 0 Q 0 01110 10 1 Rm 000111 Rn Rd  (opc=0b01 -> size=10)
    // AND: 0 Q 0 01110 00 1 Rm 000111 Rn Rd  (opc=0b00 -> size=00)
    // EOR: 0 Q 1 01110 00 1 Rm 000111 Rn Rd  (opc=0b10 -> size=00, U=1)
    // BIC: 0 Q 0 01110 01 1 Rm 000111 Rn Rd  (would be opc=0b01 with N=1... but not needed)
    let (u_bit, size_bits): (u32, u32) = match opc {
        0b00 => (0, 0b00),  // AND
        0b01 => (0, 0b10),  // ORR
        0b10 => (1, 0b00),  // EOR
        0b11 => (1, 0b00),  // ANDS - not valid for NEON, fall back
        _ => return Err("unsupported NEON logical opc".to_string()),
    };

    let word = (q << 30) | (u_bit << 29) | (0b01110 << 24) | (size_bits << 22)
        | (1 << 21) | (rm << 16) | (0b000111 << 10) | (rn << 5) | rd;
    Ok(EncodeResult::Word(word))
}

/// Encode NEON MUL Vd.T, Vn.T, Vm.T
pub(crate) fn encode_neon_mul(operands: &[Operand]) -> Result<EncodeResult, String> {
    let (rd, arr_d) = get_neon_reg(operands, 0)?;
    let (rn, _) = get_neon_reg(operands, 1)?;
    let (rm, _) = get_neon_reg(operands, 2)?;
    let (q, size) = neon_arr_to_q_size(&arr_d)?;

    // MUL (vector): 0 Q 0 01110 size 1 Rm 10011 1 Rn Rd
    let word = (q << 30) | (0b001110 << 24) | (size << 22) | (1 << 21)
        | (rm << 16) | (0b100111 << 10) | (rn << 5) | rd;
    Ok(EncodeResult::Word(word))
}

/// Encode NEON PMUL Vd.T, Vn.T, Vm.T (polynomial multiply, bytes only)
pub(crate) fn encode_neon_pmul(operands: &[Operand]) -> Result<EncodeResult, String> {
    let (rd, arr_d) = get_neon_reg(operands, 0)?;
    let (rn, _) = get_neon_reg(operands, 1)?;
    let (rm, _) = get_neon_reg(operands, 2)?;
    let q: u32 = if arr_d == "16b" { 1 } else { 0 };
    // PMUL: 0 Q 1 01110 00 1 Rm 10011 1 Rn Rd (size=00 for bytes, U=1)
    // PMUL encoding: size=00 (bytes) is implicit (zero bits at [23:22])
    let word = (q << 30) | (1 << 29) | (0b01110 << 24) | (1 << 21)
        | (rm << 16) | (0b100111 << 10) | (rn << 5) | rd;
    Ok(EncodeResult::Word(word))
}

/// Encode NEON EXT Vd.T, Vn.T, Vm.T, #index
pub(crate) fn encode_neon_ext(operands: &[Operand]) -> Result<EncodeResult, String> {
    if operands.len() < 4 {
        return Err("ext requires 4 operands".to_string());
    }
    let (rd, arr_d) = get_neon_reg(operands, 0)?;
    let (rn, _) = get_neon_reg(operands, 1)?;
    let (rm, _) = get_neon_reg(operands, 2)?;
    let index = get_imm(operands, 3)? as u32;

    let q: u32 = if arr_d == "16b" { 1 } else { 0 };
    if index >= 8 << q {
        return Err(format!("ext: index {index} out of range for .{arr_d}"));
    }

    // EXT Vd.T, Vn.T, Vm.T, #index
    // Encoding: 0 Q 10 1110 00 0 Rm 0 imm4 0 Rn Rd
    let word = ((((q << 30) | (0b101110 << 24))
        | (rm << 16)) | ((index & 0xF) << 11)) | (rn << 5) | rd;
    Ok(EncodeResult::Word(word))
}

/// Encode NEON UMOV: move element to GP register
pub(crate) fn encode_neon_umov(operands: &[Operand]) -> Result<EncodeResult, String> {
    if operands.len() < 2 {
        return Err("umov requires 2 operands".to_string());
    }
    let (rd, is_64) = get_reg(operands, 0)?;

    // Second operand should be a RegLane (v0.b[0])
    match operands.get(1) {
        Some(Operand::RegLane { reg, elem_size, index }) => {
            let rn = parse_reg_num(reg).ok_or("invalid NEON register")?;
            let q = if is_64 { 1u32 } else { 0 };

            let imm5 = match elem_size.as_str() {
                "b" => ((*index & 0xF) << 1) | 0b00001,
                "h" => ((*index & 0x7) << 2) | 0b00010,
                "s" => ((*index & 0x3) << 3) | 0b00100,
                "d" => ((*index & 0x1) << 4) | 0b01000,
                _ => return Err(format!("unsupported umov element size: {}", elem_size)),
            };

            // UMOV Rd, Vn.Ts[index]: 0 Q 0 01110 000 imm5 0 0111 1 Rn Rd
            let word = (q << 30) | (0b001110000u32 << 21) | (imm5 << 16)
                | (0b001111 << 10) | (rn << 5) | rd;
            Ok(EncodeResult::Word(word))
        }
        _ => Err("umov: expected register lane operand".to_string()),
    }
}

/// Encode NEON DUP: broadcast GP register to all vector lanes
pub(crate) fn encode_neon_dup(operands: &[Operand]) -> Result<EncodeResult, String> {
    if operands.len() < 2 {
        return Err("dup requires 2 operands".to_string());
    }
    let (rd, arr_d) = get_neon_reg(operands, 0)?;

    // DUP <V>d, Vn.T[index] (scalar form, also spelled mov): one lane into
    // the low element of a b/h/s/d register, the rest zeroed.
    if let (Some(Operand::Reg(rd_name)), Some(Operand::RegLane { reg, elem_size, index })) = (operands.first(), operands.get(1)) {
        let rn = parse_reg_num(reg).ok_or("invalid NEON register")?;
        let kind = rd_name.chars().next().map(|c| c.to_ascii_lowercase());
        let imm5 = match (kind, elem_size.as_str()) {
            (Some('b'), "b") => ((*index & 0xF) << 1) | 0b00001,
            (Some('h'), "h") => ((*index & 0x7) << 2) | 0b00010,
            (Some('s'), "s") => ((*index & 0x3) << 3) | 0b00100,
            (Some('d'), "d") => ((*index & 0x1) << 4) | 0b01000,
            _ => return Err(format!("unsupported scalar dup: {} from .{}", rd_name, elem_size)),
        };
        // DUP <V>d, Vn.T[i]: 01 0 11110 000 imm5 0 0000 1 Rn Rd
        return Ok(EncodeResult::Word(0x5e000400 | (imm5 << 16) | (rn << 5) | rd));
    }

    // DUP Vd.T, Rn (general form - broadcast GP reg to vector)
    if let Some(Operand::Reg(rn_name)) = operands.get(1) {
        let rn = parse_reg_num(rn_name).ok_or("invalid rn")?;
        let (q, _) = neon_arr_to_q_size(&arr_d)?;

        // imm5 encoding for element size:
        // .8b/.16b: imm5 = 00001
        // .4h/.8h:  imm5 = 00010
        // .2s/.4s:  imm5 = 00100
        // .2d:      imm5 = 01000
        let imm5 = match arr_d.as_str() {
            "8b" | "16b" => 0b00001u32,
            "4h" | "8h" => 0b00010,
            "2s" | "4s" => 0b00100,
            "2d" => 0b01000,
            _ => return Err(format!("unsupported dup arrangement: {}", arr_d)),
        };

        // DUP Vd.T, Rn: 0 Q 0 01110 000 imm5 0 0001 1 Rn Rd
        let word = (q << 30) | (0b001110000u32 << 21) | (imm5 << 16)
            | (0b000011 << 10) | (rn << 5) | rd;
        return Ok(EncodeResult::Word(word));
    }

    // DUP Vd.T, Vn.Ts[index] (broadcast element to all lanes)
    if let Some(Operand::RegLane { reg, elem_size, index }) = operands.get(1) {
        let rn = parse_reg_num(reg).ok_or("invalid NEON register")?;
        let (q, _) = neon_arr_to_q_size(&arr_d)?;

        // imm5 encodes both element size and index:
        // .b[i]: imm5 = (i << 1) | 0b00001
        // .h[i]: imm5 = (i << 2) | 0b00010
        // .s[i]: imm5 = (i << 3) | 0b00100
        // .d[i]: imm5 = (i << 4) | 0b01000
        let imm5 = match elem_size.as_str() {
            "b" => ((*index & 0xF) << 1) | 0b00001,
            "h" => ((*index & 0x7) << 2) | 0b00010,
            "s" => ((*index & 0x3) << 3) | 0b00100,
            "d" => ((*index & 0x1) << 4) | 0b01000,
            _ => return Err(format!("unsupported dup element size: {}", elem_size)),
        };

        // DUP Vd.T, Vn.Ts[i]: 0 Q 0 01110 000 imm5 0 0000 1 Rn Rd
        let word = (q << 30) | (0b001110000u32 << 21) | (imm5 << 16)
            | (0b000001 << 10) | (rn << 5) | rd;
        return Ok(EncodeResult::Word(word));
    }

    Err("unsupported dup operands".to_string())
}

/// Encode NEON INS (insert element from GP register): INS Vd.Ts[index], Xn
pub(crate) fn encode_neon_ins(operands: &[Operand]) -> Result<EncodeResult, String> {
    if operands.len() < 2 {
        return Err("ins requires 2 operands".to_string());
    }
    match (&operands[0], &operands[1]) {
        // INS Vd.Ts[dst_idx], Xn (general register to element)
        (Operand::RegLane { reg, elem_size, index }, Operand::Reg(rn_name)) => {
            let rd = parse_reg_num(reg).ok_or("invalid NEON register")?;
            let rn = parse_reg_num(rn_name).ok_or("invalid register")?;

            let imm5 = match elem_size.as_str() {
                "b" => ((*index & 0xF) << 1) | 0b00001,
                "h" => ((*index & 0x7) << 2) | 0b00010,
                "s" => ((*index & 0x3) << 3) | 0b00100,
                "d" => ((*index & 0x1) << 4) | 0b01000,
                _ => return Err(format!("unsupported ins element size: {}", elem_size)),
            };

            // INS Vd.Ts[i], Xn: 0 1 0 01110 000 imm5 0 0011 1 Rn Rd
            let word = (0b01001110000u32 << 21) | (imm5 << 16)
                | (0b000111 << 10) | (rn << 5) | rd;
            Ok(EncodeResult::Word(word))
        }
        // INS Vd.Ts[dst_idx], Vn.Ts[src_idx] (element to element)
        (Operand::RegLane { reg: rd_name, elem_size: dst_size, index: dst_idx },
         Operand::RegLane { reg: rn_name, elem_size: _src_size, index: src_idx }) => {
            let rd = parse_reg_num(rd_name).ok_or("invalid NEON rd")?;
            let rn = parse_reg_num(rn_name).ok_or("invalid NEON rn")?;

            let (imm5, imm4) = match dst_size.as_str() {
                "b" => (
                    ((*dst_idx & 0xF) << 1) | 0b00001,
                    *src_idx & 0xF,
                ),
                "h" => (
                    ((*dst_idx & 0x7) << 2) | 0b00010,
                    (*src_idx & 0x7) << 1,
                ),
                "s" => (
                    ((*dst_idx & 0x3) << 3) | 0b00100,
                    (*src_idx & 0x3) << 2,
                ),
                "d" => (
                    ((*dst_idx & 0x1) << 4) | 0b01000,
                    (*src_idx & 0x1) << 3,
                ),
                _ => return Err(format!("unsupported ins element size: {}", dst_size)),
            };

            // INS Vd.Ts[dst], Vn.Ts[src]: 0 1 1 01110 000 imm5 0 imm4 1 Rn Rd
            let word = (0b01101110000u32 << 21) | (imm5 << 16)
                | (imm4 << 11) | (1 << 10) | (rn << 5) | rd;
            Ok(EncodeResult::Word(word))
        }
        _ => Err("ins: expected (RegLane, Reg) or (RegLane, RegLane) operands".to_string()),
    }
}

/// Encode NEON NOT (bitwise NOT): NOT Vd.T, Vn.T
pub(crate) fn encode_neon_not(operands: &[Operand]) -> Result<EncodeResult, String> {
    if operands.len() < 2 {
        return Err("not requires 2 operands".to_string());
    }
    let (rd, arr_d) = get_neon_reg(operands, 0)?;
    let (rn, _) = get_neon_reg(operands, 1)?;

    let q: u32 = if arr_d == "16b" { 1 } else { 0 };

    // NOT Vd.T, Vn.T (alias of MVN): 0 Q 1 01110 00 10000 00101 10 Rn Rd
    let word = ((q << 30) | (1 << 29) | (0b01110 << 24))
        | (0b10000 << 17) | (0b00101 << 12) | (0b10 << 10) | (rn << 5) | rd;
    Ok(EncodeResult::Word(word))
}

/// Encode NEON MOVI (move immediate to vector)
pub(crate) fn encode_neon_movi(operands: &[Operand]) -> Result<EncodeResult, String> {
    if operands.len() < 2 {
        return Err("movi requires 2 operands".to_string());
    }
    let (rd, arr_d) = get_neon_reg(operands, 0)?;
    let imm = get_imm(operands, 1)?;

    match arr_d.as_str() {
        "16b" | "8b" => {
            // MOVI Vd.16b, #imm8
            // Encoding: 0 Q 00 1111 00000 abc 1110 01 defgh Rd
            // where imm8 = abc:defgh
            let q: u32 = if arr_d == "16b" { 1 } else { 0 };
            let imm8 = imm as u32 & 0xFF;
            let abc = (imm8 >> 5) & 0x7;
            let defgh = imm8 & 0x1F;
            // 0 Q op 0 1111 0 a b c cmode(1110) o2(0) 1 defgh Rd
            let word = (q << 30) | (0b0011110 << 23) | ((abc >> 2) << 18) | (((abc >> 1) & 1) << 17)
                | ((abc & 1) << 16) | (0b1110 << 12) | (0b01 << 10) | (defgh << 5) | rd;
            Ok(EncodeResult::Word(word))
        }
        "2d" => {
            // MOVI Vd.2d, #imm
            // The 64-bit immediate is encoded as 8 bits, where each bit expands
            // to 8 bits (0x00 or 0xFF) in the result.
            // Convert the 64-bit value to the 8-bit encoding.
            let imm64 = imm as u64;
            let mut imm8 = 0u32;
            for i in 0..8 {
                let byte_val = (imm64 >> (i * 8)) & 0xFF;
                if byte_val == 0xFF {
                    imm8 |= 1 << i;
                } else if byte_val != 0 {
                    return Err(format!("movi .2d: each byte of immediate must be 0x00 or 0xFF, got 0x{:02x} at byte {}", byte_val, i));
                }
            }
            let abc = (imm8 >> 5) & 0x7;
            let defgh = imm8 & 0x1F;
            // MOVI Vd.2d, #imm: 0 1 1 0 1111 00 abc 1110 01 defgh Rd  (op=1, Q=1)
            let word = (0b01101111 << 24) | ((abc >> 2) << 18) | (((abc >> 1) & 1) << 17)
                | ((abc & 1) << 16) | (0b111001 << 10) | (defgh << 5) | rd;
            Ok(EncodeResult::Word(word))
        }
        "2s" | "4s" => {
            // MOVI Vd.2s/4s, #imm8 (32-bit element, no shift)
            // Encoding: 0 Q op(0) 0 1111 0 abc cmode(0000) o2(0) 1 defgh Rd
            let q: u32 = if arr_d == "4s" { 1 } else { 0 };
            let imm8 = imm as u32 & 0xFF;
            let abc = (imm8 >> 5) & 0x7;
            let defgh = imm8 & 0x1F;

            // Check for optional LSL shift operand
            let (cmode, shift_val) = if operands.len() > 2 {
                if let Some(Operand::Shift { kind, amount }) = operands.get(2) {
                    if kind == "lsl" {
                        match amount {
                            0 => (0b0000u32, 0),
                            8 => (0b0010, 8),
                            16 => (0b0100, 16),
                            24 => (0b0110, 24),
                            _ => return Err(format!("movi: unsupported shift amount: {}", amount)),
                        }
                    } else {
                        (0b0000, 0)
                    }
                } else {
                    (0b0000, 0)
                }
            } else {
                (0b0000, 0)
            };
            let _ = shift_val;

            let word = (q << 30) | (0b0011110 << 23) | ((abc >> 2) << 18) | (((abc >> 1) & 1) << 17)
                | ((abc & 1) << 16) | (cmode << 12) | (0b01 << 10) | (defgh << 5) | rd;
            Ok(EncodeResult::Word(word))
        }
        "4h" | "8h" => {
            // MOVI Vd.4h/8h, #imm8
            let q: u32 = if arr_d == "8h" { 1 } else { 0 };
            let imm8 = imm as u32 & 0xFF;
            let abc = (imm8 >> 5) & 0x7;
            let defgh = imm8 & 0x1F;
            // cmode=1000 for .4h/.8h with no shift
            let word = (q << 30) | (0b0011110 << 23) | ((abc >> 2) << 18) | (((abc >> 1) & 1) << 17)
                | ((abc & 1) << 16) | (0b1000 << 12) | (0b01 << 10) | (defgh << 5) | rd;
            Ok(EncodeResult::Word(word))
        }
        _ => Err(format!("movi: unsupported arrangement: {}", arr_d)),
    }
}


/// Encode NEON BIC (bitwise clear vector): BIC Vd.T, Vn.T, Vm.T
pub(crate) fn encode_neon_bic(operands: &[Operand]) -> Result<EncodeResult, String> {
    if operands.len() < 3 {
        return Err("bic requires 3 operands".to_string());
    }
    let (rd, arr_d) = get_neon_reg(operands, 0)?;
    let (rn, _) = get_neon_reg(operands, 1)?;
    let (rm, _) = get_neon_reg(operands, 2)?;

    let q: u32 = if arr_d == "16b" { 1 } else { 0 };

    // BIC Vd.T, Vn.T, Vm.T: 0 Q 0 01110 01 1 Rm 000111 Rn Rd
    let word = (q << 30) | (0b001110 << 24) | (0b01 << 22) | (1 << 21)
        | (rm << 16) | (0b000111 << 10) | (rn << 5) | rd;
    Ok(EncodeResult::Word(word))
}

/// Encode NEON BSL (bitwise select): BSL Vd.T, Vn.T, Vm.T
pub(crate) fn encode_neon_bsl(operands: &[Operand]) -> Result<EncodeResult, String> {
    if operands.len() < 3 {
        return Err("bsl requires 3 operands".to_string());
    }
    let (rd, arr_d) = get_neon_reg(operands, 0)?;
    let (rn, _) = get_neon_reg(operands, 1)?;
    let (rm, _) = get_neon_reg(operands, 2)?;

    let q: u32 = if arr_d == "16b" { 1 } else { 0 };

    // BSL Vd.T, Vn.T, Vm.T: 0 Q 1 01110 01 1 Rm 000111 Rn Rd
    let word = (q << 30) | (1 << 29) | (0b01110 << 24) | (0b01 << 22) | (1 << 21)
        | (rm << 16) | (0b000111 << 10) | (rn << 5) | rd;
    Ok(EncodeResult::Word(word))
}

/// Encode NEON REV64: reverse elements within 64-bit doublewords
pub(crate) fn encode_neon_rev64(operands: &[Operand]) -> Result<EncodeResult, String> {
    if operands.len() < 2 {
        return Err("rev64 requires 2 operands".to_string());
    }
    let (rd, arr_d) = get_neon_reg(operands, 0)?;
    let (rn, _) = get_neon_reg(operands, 1)?;

    let (q, size) = neon_arr_to_q_size(&arr_d)?;

    // REV64 Vd.T, Vn.T: 0 Q 0 01110 size 10 0000 0000 10 Rn Rd
    let word = (q << 30) | (0b001110 << 24) | (size << 22)
        | (0b100000 << 16) | (0b000010 << 10) | (rn << 5) | rd;
    Ok(EncodeResult::Word(word))
}

/// Encode NEON TBL: table vector lookup
pub(crate) fn encode_neon_tbl(operands: &[Operand]) -> Result<EncodeResult, String> {
    // TBL Vd.T, {Vn.T}, Vm.T  (single register table)
    // TBL Vd.T, {Vn.T, Vn+1.T}, Vm.T  (two register table)
    // etc.
    if operands.len() < 3 {
        return Err("tbl requires 3 operands".to_string());
    }
    let (rd, arr_d) = get_neon_reg(operands, 0)?;
    let q: u32 = if arr_d == "16b" { 1 } else { 0 };

    // The second operand is a register list
    let (rn, num_regs) = match &operands[1] {
        Operand::RegList(regs) => {
            let first_reg = match &regs[0] {
                Operand::RegArrangement { reg, .. } => parse_reg_num(reg).ok_or("invalid reg")?,
                Operand::Reg(name) => parse_reg_num(name).ok_or("invalid reg")?,
                _ => return Err("tbl: expected register in list".to_string()),
            };
            (first_reg, regs.len() as u32)
        }
        _ => return Err("tbl: expected register list as second operand".to_string()),
    };

    let (rm, _) = get_neon_reg(operands, 2)?;

    // len field: 1 reg -> 00, 2 -> 01, 3 -> 10, 4 -> 11
    let len = (num_regs - 1) & 0x3;

    // TBL: 0 Q 00 1110 000 Rm 0 len 0 00 Rn Rd
    let word = ((((q << 30) | (0b001110 << 24))
        | (rm << 16)) | (len << 13)) | (rn << 5) | rd;
    Ok(EncodeResult::Word(word))
}

/// Encode NEON TBX: table vector lookup with insert (preserves out-of-range lanes)
pub(crate) fn encode_neon_tbx(operands: &[Operand]) -> Result<EncodeResult, String> {
    if operands.len() < 3 {
        return Err("tbx requires 3 operands".to_string());
    }
    let (rd, arr_d) = get_neon_reg(operands, 0)?;
    let q: u32 = if arr_d == "16b" { 1 } else { 0 };

    let (rn, num_regs) = match &operands[1] {
        Operand::RegList(regs) => {
            let first_reg = match &regs[0] {
                Operand::RegArrangement { reg, .. } => parse_reg_num(reg).ok_or("invalid reg")?,
                Operand::Reg(name) => parse_reg_num(name).ok_or("invalid reg")?,
                _ => return Err("tbx: expected register in list".to_string()),
            };
            (first_reg, regs.len() as u32)
        }
        _ => return Err("tbx: expected register list as second operand".to_string()),
    };

    let (rm, _) = get_neon_reg(operands, 2)?;
    let len = (num_regs - 1) & 0x3;

    // TBX: 0 Q 00 1110 000 Rm 0 len 1 00 Rn Rd (op=1 for TBX vs op=0 for TBL)
    let word = (q << 30) | (0b001110 << 24) | (rm << 16) | (len << 13)
        | (1 << 12) | (rn << 5) | rd;
    Ok(EncodeResult::Word(word))
}

/// Encode NEON LD1R: load single structure and replicate to all lanes
pub(crate) fn encode_neon_ld1r(operands: &[Operand]) -> Result<EncodeResult, String> {
    // LD1R {Vt.T}, [Xn]
    if operands.len() < 2 {
        return Err("ld1r requires 2 operands".to_string());
    }

    let (rt, arr) = match &operands[0] {
        Operand::RegList(regs) => {
            if regs.len() != 1 {
                return Err("ld1r expects exactly one register in list".to_string());
            }
            match &regs[0] {
                Operand::RegArrangement { reg, arrangement } => {
                    let num = parse_reg_num(reg).ok_or("invalid reg")?;
                    (num, arrangement.clone())
                }
                _ => return Err("ld1r: expected register with arrangement".to_string()),
            }
        }
        _ => return Err("ld1r: expected register list as first operand".to_string()),
    };

    let (q, size) = match arr.as_str() {
        "8b"  => (0u32, 0b00u32),
        "16b" => (1, 0b00),
        "4h"  => (0, 0b01),
        "8h"  => (1, 0b01),
        "2s"  => (0, 0b10),
        "4s"  => (1, 0b10),
        "1d"  => (0, 0b11),
        "2d"  => (1, 0b11),
        _ => return Err(format!("ld1r: unsupported arrangement: {}", arr)),
    };

    match &operands[1] {
        Operand::Mem { base, offset: 0 } => {
            let rn = parse_reg_num(base).ok_or("invalid base reg")?;
            // LD1R: 0 Q 0 01101 0 1 0 00000 110 0 size Rn Rt (no post-index)
            let word = (q << 30) | (0b001101 << 24) | (1 << 22) | (0b110 << 13)
                | (size << 10) | (rn << 5) | rt;
            Ok(EncodeResult::Word(word))
        }
        Operand::MemPostIndex { base, offset } => {
            let rn = parse_reg_num(base).ok_or("invalid base reg")?;
            // LD1R post-index (immediate): 0 Q 0 01101 1 1 0 11111 110 0 size Rn Rt
            // Rm=11111 means post-index by element size
            let _ = offset; // offset must match element size, not encoded separately
            let word = (q << 30) | (0b001101 << 24) | (1 << 23) | (1 << 22)
                | (0b11111 << 16) | (0b110 << 13) | (size << 10) | (rn << 5) | rt;
            Ok(EncodeResult::Word(word))
        }
        _ => Err("ld1r: expected [Xn] or [Xn], #imm memory operand".to_string()),
    }
}

/// Encode NEON LD1 (vector load, multiple structures)
/// Dispatch LD/ST1-4: choose between "multiple structures" and "single structure (element)" encoding.
pub(crate) fn encode_neon_ld_st_dispatch(operands: &[Operand], is_load: bool, num_structs: u32) -> Result<EncodeResult, String> {
    // If the first operand is a RegListIndexed, use single-element encoding
    if let Some(Operand::RegListIndexed { .. }) = operands.first() {
        return encode_neon_ld_st_single(operands, is_load, num_structs);
    }
    // Multiple-structures encoding for ld1-4/st1-4
    encode_neon_ld_st_multi(operands, is_load, num_structs)
}

/// Encode NEON LD/ST single structure (element):
/// st1 {v0.s}[0], [x3]
/// st2 {v0.s, v1.s}[0], [x3]
/// st4 {v0.s, v1.s, v2.s, v3.s}[0], [x3]
/// ld2 {v0.s, v1.s}[0], [x3]
// TODO: add post-index form [Xn], #imm
pub(crate) fn encode_neon_ld_st_single(operands: &[Operand], is_load: bool, num_structs: u32) -> Result<EncodeResult, String> {
    if operands.len() < 2 {
        return Err(format!("ld/st{} single element requires at least 2 operands", num_structs));
    }

    let (regs, index) = match &operands[0] {
        Operand::RegListIndexed { regs, index } => (regs, *index),
        _ => return Err("expected register list with index".to_string()),
    };

    if regs.len() as u32 != num_structs {
        return Err(format!("expected {} registers in list, got {}", num_structs, regs.len()));
    }
    // TODO: validate that registers in the list are consecutive (ARM ISA requirement)

    // Get element size and first register from the list
    let (rt, elem_size) = match &regs[0] {
        Operand::RegArrangement { reg, arrangement } => {
            (parse_reg_num(reg).ok_or("invalid register in list")?, arrangement.clone())
        }
        _ => return Err("expected register with arrangement in list".to_string()),
    };

    // Get base register and check for post-index
    let (rn, post_index) = match &operands[1] {
        Operand::Mem { base, offset: 0 } => {
            let rn = parse_reg_num(base).ok_or_else(|| format!("invalid base register: {}", base))?;
            // Check for post-index immediate: operands[2] is the post-index offset
            let pi = if operands.len() > 2 {
                match &operands[2] {
                    Operand::Imm(off) => Some(*off),
                    _ => None,
                }
            } else {
                None
            };
            (rn, pi)
        }
        Operand::MemPostIndex { base, offset } => {
            let rn = parse_reg_num(base).ok_or_else(|| format!("invalid base register: {}", base))?;
            (rn, Some(*offset))
        }
        _ => return Err("expected [Xn] memory operand".to_string()),
    };

    let l_bit = if is_load { 1u32 } else { 0u32 };

    // R bit: 0 for 1,3 registers; 1 for 2,4 registers
    let r_bit = match num_structs {
        1 | 3 => 0u32,
        2 | 4 => 1u32,
        _ => return Err(format!("unsupported struct count: {}", num_structs)),
    };

    // Compute opcode, S, Q, size based on element size and index
    let (opcode, s_bit, q_bit, size_field) = match elem_size.as_str() {
        "b" => {
            // opcode = 000 (1,2 regs) or 001 (3,4 regs)
            let base_opc = if num_structs <= 2 { 0b000u32 } else { 0b001u32 };
            // index bits: Q:S:size[1]:size[0] = 4 bits for 0-15
            let q = (index >> 3) & 1;
            let s = (index >> 2) & 1;
            let sz = index & 3;
            (base_opc, s, q, sz)
        }
        "h" => {
            let base_opc = if num_structs <= 2 { 0b010u32 } else { 0b011u32 };
            // index bits: Q:S:size[1] = 3 bits for 0-7, size[0]=0
            let q = (index >> 2) & 1;
            let s = (index >> 1) & 1;
            let sz = (index & 1) << 1;
            (base_opc, s, q, sz)
        }
        "s" => {
            let base_opc = if num_structs <= 2 { 0b100u32 } else { 0b101u32 };
            // index bits: Q:S = 2 bits for 0-3, size=00
            let q = (index >> 1) & 1;
            let s = index & 1;
            (base_opc, s, q, 0b00u32)
        }
        "d" => {
            let base_opc = if num_structs <= 2 { 0b100u32 } else { 0b101u32 };
            // index bits: Q = 1 bit for 0-1, S=0, size=01
            let q = index & 1;
            (base_opc, 0u32, q, 0b01u32)
        }
        _ => return Err(format!("unsupported element size for ld/st single: {}", elem_size)),
    };

    if let Some(_offset) = post_index {
        // Post-index form: Q 0011011 L R 11111 opcode S size Rn Rt
        // (Rm=11111 means immediate post-index, the amount is implicit from element size)
        let word = (q_bit << 30) | (0b0011011 << 23) | (l_bit << 22) | (r_bit << 21)
            | (0b11111 << 16) | (opcode << 13) | (s_bit << 12) | (size_field << 10) | (rn << 5) | rt;
        Ok(EncodeResult::Word(word))
    } else {
        // No post-index: Q 0011010 L R 00000 opcode S size Rn Rt
        let word = (q_bit << 30) | (0b0011010 << 23) | (l_bit << 22) | (r_bit << 21)
            | (opcode << 13) | (s_bit << 12) | (size_field << 10) | (rn << 5) | rt;
        Ok(EncodeResult::Word(word))
    }
}

/// Common encoder for LD1/ST1 (multiple structures)
pub(crate) fn encode_neon_ld_st_multi(operands: &[Operand], is_load: bool, num_structs: u32) -> Result<EncodeResult, String> {
    if operands.len() < 2 {
        return Err(format!("ld{}/st{} requires at least 2 operands", num_structs, num_structs));
    }

    // First operand: register list {Vt.T} or {Vt.T, Vt+1.T, ...}
    let (rt, arr, num_regs) = match &operands[0] {
        Operand::RegList(regs) => {
            let (first_reg, arrangement) = match &regs[0] {
                Operand::RegArrangement { reg, arrangement } => {
                    (parse_reg_num(reg).ok_or("invalid reg")?, arrangement.clone())
                }
                _ => return Err(format!("ld{}/st{}: expected RegArrangement in list", num_structs, num_structs)),
            };
            (first_reg, arrangement, regs.len() as u32)
        }
        _ => return Err(format!("ld{}/st{}: expected register list", num_structs, num_structs)),
    };

    let (q, size) = neon_arr_to_q_size(&arr)?;

    // Second operand: [Xn] memory base or [Xn], #imm (post-index, merged by parser)
    let (rn, post_index) = match &operands[1] {
        Operand::Mem { base, offset: 0 } => {
            let r = parse_reg_num(base).ok_or_else(|| format!("invalid base register: {}", base))?;
            (r, None)
        }
        Operand::MemPostIndex { base, offset } => {
            let r = parse_reg_num(base).ok_or_else(|| format!("invalid base register: {}", base))?;
            (r, Some(*offset))
        }
        _ => return Err(format!("ld{}/st{}: expected [Xn] memory operand", num_structs, num_structs)),
    };

    // opcode field based on structure count and number of registers:
    // LD1/ST1: 1 reg=0111, 2 reg=1010, 3 reg=0110, 4 reg=0010
    // LD2/ST2: 2 reg=1000
    // LD3/ST3: 3 reg=0100
    // LD4/ST4: 4 reg=0000
    let opcode = match num_structs {
        1 => match num_regs {
            1 => 0b0111u32,
            2 => 0b1010,
            3 => 0b0110,
            4 => 0b0010,
            _ => return Err(format!("ld1/st1: unsupported register count: {}", num_regs)),
        },
        2 => 0b1000u32,
        3 => 0b0100,
        4 => 0b0000,
        _ => return Err(format!("unsupported structure count: {}", num_structs)),
    };

    let l_bit = if is_load { 1u32 } else { 0u32 };

    // Handle post-index form from merged MemPostIndex
    if let Some(_imm) = post_index {
        // Post-index with immediate: use Rm=11111 (0x1F)
        let word = ((q << 30) | (0b001100 << 24) | (1 << 23) | (l_bit << 22)) | (0b11111 << 16) | (opcode << 12) | (size << 10) | (rn << 5) | rt;
        return Ok(EncodeResult::Word(word));
    }

    // Check for post-index form via separate operands: [Xn], Xm
    if operands.len() > 2 {
        match &operands[2] {
            Operand::Imm(_) => {
                // Post-index with immediate: use Rm=11111
                let word = ((q << 30) | (0b001100 << 24) | (1 << 23) | (l_bit << 22)) | (0b11111 << 16) | (opcode << 12) | (size << 10) | (rn << 5) | rt;
                return Ok(EncodeResult::Word(word));
            }
            Operand::Reg(rm_name) => {
                let rm = parse_reg_num(rm_name).ok_or("invalid rm")?;
                let word = ((q << 30) | (0b001100 << 24) | (1 << 23) | (l_bit << 22)) | (rm << 16) | (opcode << 12) | (size << 10) | (rn << 5) | rt;
                return Ok(EncodeResult::Word(word));
            }
            _ => {}
        }
    }

    // No post-index: LD1/ST1 {Vt.T...}, [Xn]
    // 0 Q 001100 0 L 0 00000 opcode size Rn Rt
    let word = (((q << 30) | (0b001100 << 24)) | (l_bit << 22)) | (opcode << 12) | (size << 10) | (rn << 5) | rt;
    Ok(EncodeResult::Word(word))
}

/// Encode NEON UZP1/UZP2/ZIP1/ZIP2
pub(crate) fn encode_neon_zip_uzp(operands: &[Operand], op_bits: u32, _is_zip: bool) -> Result<EncodeResult, String> {
    if operands.len() < 3 {
        return Err("uzp/zip requires 3 operands".to_string());
    }
    let (rd, arr_d) = get_neon_reg(operands, 0)?;
    let (rn, _) = get_neon_reg(operands, 1)?;
    let (rm, _) = get_neon_reg(operands, 2)?;
    let (q, size) = neon_arr_to_q_size(&arr_d)?;

    // UZP1: 0 Q 0 01110 size 0 Rm 0 001 10 Rn Rd  (op_bits=001)
    // UZP2: 0 Q 0 01110 size 0 Rm 0 101 10 Rn Rd  (op_bits=101)
    // ZIP1: 0 Q 0 01110 size 0 Rm 0 011 10 Rn Rd  (op_bits=011)
    // ZIP2: 0 Q 0 01110 size 0 Rm 0 111 10 Rn Rd  (op_bits=111)
    let word = (((q << 30) | (0b001110 << 24) | (size << 22)) | (rm << 16)) | (op_bits << 12) | (0b10 << 10) | (rn << 5) | rd;
    Ok(EncodeResult::Word(word))
}

/// Encode NEON EOR3 (three-way XOR, SHA3 extension): EOR3 Vd.16b, Vn.16b, Vm.16b, Vk.16b
pub(crate) fn encode_neon_eor3(operands: &[Operand]) -> Result<EncodeResult, String> {
    if operands.len() < 4 {
        return Err("eor3 requires 4 operands".to_string());
    }
    let (rd, _) = get_neon_reg(operands, 0)?;
    let (rn, _) = get_neon_reg(operands, 1)?;
    let (rm, _) = get_neon_reg(operands, 2)?;
    let (rk, _) = get_neon_reg(operands, 3)?;

    // EOR3 Vd.16b, Vn.16b, Vm.16b, Vk.16b
    // Encoding: 11001110 000 Rm 0 Rk(4:0) 00 Rn Rd
    let word = ((0b11001110u32 << 24) | (rm << 16)) | (rk << 10) | (rn << 5) | rd;
    Ok(EncodeResult::Word(word))
}

/// Encode NEON AES instructions (AESE, AESD, AESMC, AESIMC)
pub(crate) fn encode_neon_aes(operands: &[Operand], opcode: u32) -> Result<EncodeResult, String> {
    if operands.len() < 2 {
        return Err("aes instruction requires 2 operands".to_string());
    }
    let (rd, _) = get_neon_reg(operands, 0)?;
    let (rn, _) = get_neon_reg(operands, 1)?;

    // AES instructions: 0100 1110 0010 1000 opcode 10 Rn Rd
    // AESE:  opcode = 00100 (0x4)
    // AESD:  opcode = 00101 (0x5)
    // AESMC: opcode = 00110 (0x6)
    // AESIMC:opcode = 00111 (0x7)
    let word = (0b01001110 << 24) | (0b0010100 << 17) | (opcode << 12)
        | (0b10 << 10) | (rn << 5) | rd;
    Ok(EncodeResult::Word(word))
}

/// Encode NEON ADD/SUB (vector integer): ADD/SUB Vd.T, Vn.T, Vm.T
pub(crate) fn encode_neon_add_sub(operands: &[Operand], is_sub: bool) -> Result<EncodeResult, String> {
    let (rd, arr_d) = get_neon_reg(operands, 0)?;
    let (rn, _) = get_neon_reg(operands, 1)?;
    let (rm, _) = get_neon_reg(operands, 2)?;
    let (q, size) = neon_arr_to_q_size(&arr_d)?;
    let u = if is_sub { 1u32 } else { 0u32 };

    // ADD: 0 Q 0 01110 size 1 Rm 10000 1 Rn Rd
    // SUB: 0 Q 1 01110 size 1 Rm 10000 1 Rn Rd
    let word = (q << 30) | (u << 29) | (0b01110 << 24) | (size << 22) | (1 << 21)
        | (rm << 16) | (0b10000 << 11) | (1 << 10) | (rn << 5) | rd;
    Ok(EncodeResult::Word(word))
}

// ── NEON RBIT (vector bit reverse) ───────────────────────────────────────

/// Encode NEON RBIT Vd.T, Vn.T (per-byte bit reversal in each element).
pub(crate) fn encode_neon_rbit(operands: &[Operand]) -> Result<EncodeResult, String> {
    if operands.len() < 2 {
        return Err("neon rbit requires 2 operands".to_string());
    }
    let (rd, arr_d) = get_neon_reg(operands, 0)?;
    let (rn, _) = get_neon_reg(operands, 1)?;

    // Only .8b and .16b arrangements are valid for NEON RBIT
    if arr_d != "8b" && arr_d != "16b" {
        return Err(format!("neon rbit: unsupported arrangement .{}, expected .8b or .16b", arr_d));
    }
    let q: u32 = if arr_d == "16b" { 1 } else { 0 };
    // RBIT Vd.T, Vn.T: 0 Q 1 01110 01 10000 00101 10 Rn Rd
    let word = (q << 30) | (1 << 29) | (0b01110 << 24) | (0b01 << 22)
        | (0b10000 << 17) | (0b00101 << 12) | (0b10 << 10) | (rn << 5) | rd;
    Ok(EncodeResult::Word(word))
}

// ── NEON MVNI (move NOT immediate) ───────────────────────────────────────

/// Encode NEON MVNI Vd.T, #imm (move bitwise NOT immediate to vector).
pub(crate) fn encode_neon_mvni(operands: &[Operand]) -> Result<EncodeResult, String> {
    if operands.len() < 2 {
        return Err("mvni requires 2 operands".to_string());
    }
    let (rd, arr_d) = get_neon_reg(operands, 0)?;
    let imm = get_imm(operands, 1)?;
    let imm8 = imm as u32 & 0xFF;

    // Extract abc:defgh for encoding
    let abc = (imm8 >> 5) & 0x7;
    let defgh = imm8 & 0x1f;

    match arr_d.as_str() {
        "2s" | "4s" => {
            let q: u32 = if arr_d == "4s" { 1 } else { 0 };
            // Check for optional shift
            let cmode = if let Some(Operand::Shift { kind, amount }) = operands.get(2) {
                if kind.to_lowercase() == "lsl" {
                    match *amount {
                        0 => 0b0000u32,
                        8 => 0b0010,
                        16 => 0b0100,
                        24 => 0b0110,
                        _ => return Err(format!("mvni: unsupported shift amount: {}", amount)),
                    }
                } else if kind.to_lowercase() == "msl" {
                    match *amount {
                        8 => 0b1100u32,
                        16 => 0b1101,
                        _ => return Err(format!("mvni: unsupported MSL shift: {}", amount)),
                    }
                } else {
                    0b0000
                }
            } else {
                0b0000
            };
            // MVNI: 0 Q 1 0 1111 00 abc cmode 01 defgh Rd  (op=1)
            let word = (q << 30) | (1 << 29) | (0b0111100 << 22)
                | (abc << 16) | (cmode << 12) | (0b01 << 10) | (defgh << 5) | rd;
            Ok(EncodeResult::Word(word))
        }
        "4h" | "8h" => {
            let q: u32 = if arr_d == "8h" { 1 } else { 0 };
            // MVNI 16-bit: cmode=1000, op=1
            let word = (q << 30) | (1 << 29) | (0b0111100 << 22)
                | (abc << 16) | (0b1000 << 12) | (0b01 << 10) | (defgh << 5) | rd;
            Ok(EncodeResult::Word(word))
        }
        _ => Err(format!("mvni: unsupported arrangement: {}", arr_d)),
    }
}

// ── NEON SSHLL/USHLL (shift left long) ───────────────────────────────────
/// Format: 0 Q U 011110 immh immb 10100 1 Rn Rd
pub(crate) fn encode_neon_shll(operands: &[Operand], u_bit: u32, is_high: bool) -> Result<EncodeResult, String> {
    if operands.len() < 3 { return Err("sshll/ushll requires 3 operands".to_string()); }
    let (rd, _) = get_neon_reg(operands, 0)?;
    let (rn, arr_n) = get_neon_reg(operands, 1)?;
    let shift = get_imm(operands, 2)? as u32;
    let base_val = match arr_n.as_str() {
        "8b" | "16b" => 8u32, "4h" | "8h" => 16, "2s" | "4s" => 32,
        _ => return Err(format!("sshll/ushll: unsupported source: {}", arr_n)), };
    if shift >= base_val { return Err(format!("sshll/ushll: shift {shift} out of range")); }
    let immhb = base_val + shift;
    let q = if is_high { 1u32 } else { 0 };
    let word = (q << 30) | (u_bit << 29) | (0b011110 << 23) | ((immhb >> 3) << 19) | ((immhb & 7) << 16)
        | (0b101001 << 10) | (rn << 5) | rd;
    Ok(EncodeResult::Word(word))
}

// ── NEON pairwise add (UADDLP/SADDLP/UADALP/SADALP) ────────────────────

// ── NEON three-different extras: UABAL/SABAL/ADDHN/RADDHN/SUBHN/RSUBHN ──
// Already have encode_neon_three_diff which handles these opcodes.

// ── NEON SQXTUN ──────────────────────────────────────────────────────────
// Two-reg misc with U=1, opcode=10010. Reuse encode_neon_two_misc_narrow.

// ── NEON ADDHN/RADDHN/SUBHN/RSUBHN ──────────────────────────────────────
/// Three-different narrowing high: Format: 0 Q U 01110 size 1 Rm opcode 00 Rn Rd
pub(crate) fn encode_neon_three_diff_narrow(operands: &[Operand], u_bit: u32, opcode: u32, is_high: bool) -> Result<EncodeResult, String> {
    if operands.len() < 3 { return Err("addhn/subhn requires 3 operands".to_string()); }
    let (rd, _) = get_neon_reg(operands, 0)?;
    let (rn, arr_n) = get_neon_reg(operands, 1)?;
    let (rm, _) = get_neon_reg(operands, 2)?;
    let size = match arr_n.as_str() { "8h" => 0b00u32, "4s" => 0b01, "2d" => 0b10,
        _ => return Err(format!("addhn: unsupported source: {}", arr_n)), };
    let q = if is_high { 1u32 } else { 0 };
    let word = (q << 30) | (u_bit << 29) | (0b01110 << 24) | (size << 22) | (1 << 21)
        | (rm << 16) | (opcode << 12) | (rn << 5) | rd;
    Ok(EncodeResult::Word(word))
}

// ── NEON LD2R/LD3R/LD4R ──────────────────────────────────────────────────
pub(crate) fn encode_neon_ldnr(operands: &[Operand], num_structs: u32) -> Result<EncodeResult, String> {
    if operands.len() < 2 { return Err(format!("ld{}r requires 2 operands", num_structs)); }
    let (rt, arr, num_regs) = match &operands[0] {
        Operand::RegList(regs) => {
            let (first_reg, arrangement) = match &regs[0] {
                Operand::RegArrangement { reg, arrangement } =>
                    (parse_reg_num(reg).ok_or("invalid reg")?, arrangement.clone()),
                _ => return Err("expected RegArrangement in list".to_string()),
            };
            (first_reg, arrangement, regs.len() as u32)
        }
        _ => return Err("expected register list".to_string()),
    };
    if num_regs != num_structs { return Err(format!("ld{}r: expected {} regs, got {}", num_structs, num_structs, num_regs)); }
    let (q, size) = match arr.as_str() {
        "8b" => (0u32, 0b00u32), "16b" => (1, 0b00),
        "4h" => (0, 0b01), "8h" => (1, 0b01),
        "2s" => (0, 0b10), "4s" => (1, 0b10),
        "1d" => (0, 0b11), "2d" => (1, 0b11),
        _ => return Err(format!("ld{}r: unsupported arrangement: {}", num_structs, arr)),
    };
    // R:opcode: ld1r=0:110, ld2r=1:110, ld3r=0:111, ld4r=1:111
    let (opcode, r_bit) = match num_structs {
        1 => (0b110u32, 0u32),
        2 => (0b110, 1),
        3 => (0b111, 0),
        4 => (0b111, 1),
        _ => return Err(format!("unsupported: ld{}r", num_structs)),
    };
    let base = match &operands[1] {
        Operand::Mem { base, .. } => parse_reg_num(base).ok_or("invalid base")?,
        Operand::MemPostIndex { base, .. } => parse_reg_num(base).ok_or("invalid base")?,
        _ => return Err("expected memory operand".to_string()),
    };
    // check for post-index
    let rm = match &operands[1] {
        Operand::MemPostIndex { .. } => 0b11111u32, // immediate post-index
        _ => 0u32,
    };
    let has_post = rm != 0;
    let word = (q << 30) | (0b001101 << 24) | (if has_post { 1u32 } else { 0 } << 23)
        | (1 << 22) | (if has_post { rm } else { 0 } << 16) | (r_bit << 21) | (opcode << 13) | (size << 10) | (base << 5) | rt;
    Ok(EncodeResult::Word(word))
}

// ── NEON FCVTL/FCVTN ────────────────────────────────────────────────────
/// FCVTL: half→single or single→double widening float convert
/// Format: 0 Q 0 01110 0 sz 10000 10111 10 Rn Rd
pub(crate) fn encode_neon_fcvtl(operands: &[Operand], is_high: bool) -> Result<EncodeResult, String> {
    let (rd, arr_d) = get_neon_reg(operands, 0)?;
    let (rn, _) = get_neon_reg(operands, 1)?;
    let sz = match arr_d.as_str() { "4s" | "2s" => 0u32, "2d" => 1,
        _ => return Err(format!("fcvtl: unsupported dest: {}", arr_d)), };
    let q = if is_high { 1u32 } else { 0 };
    let word = (q << 30) | (0b01110 << 24) | (sz << 22) | (0b10000 << 17)
        | (0b10111 << 12) | (0b10 << 10) | (rn << 5) | rd;
    Ok(EncodeResult::Word(word))
}

/// FCVTN: single→half or double→single narrowing float convert
pub(crate) fn encode_neon_fcvtn(operands: &[Operand], is_high: bool) -> Result<EncodeResult, String> {
    let (rd, _) = get_neon_reg(operands, 0)?;
    let (rn, arr_n) = get_neon_reg(operands, 1)?;
    let sz = match arr_n.as_str() { "4s" | "2s" => 0u32, "2d" => 1,
        _ => return Err(format!("fcvtn: unsupported source: {}", arr_n)), };
    let q = if is_high { 1u32 } else { 0 };
    let word = (q << 30) | (0b01110 << 24) | (sz << 22) | (0b10000 << 17)
        | (0b10110 << 12) | (0b10 << 10) | (rn << 5) | rd;
    Ok(EncodeResult::Word(word))
}

// ── BIT/BIF (bitwise insert if true/false) ──────────────────────────────
/// Encodes BIT (size=10) and BIF (size=11) instructions.
/// Same format as BSL but with different size field.
/// Format: 0 Q 1 01110 ss 1 Rm 000111 Rn Rd
pub(crate) fn encode_neon_bitwise_insert(operands: &[Operand], size: u32) -> Result<EncodeResult, String> {
    if operands.len() < 3 {
        return Err("bit/bif requires 3 operands".to_string());
    }
    let (rd, arr_d) = get_neon_reg(operands, 0)?;
    let (rn, _) = get_neon_reg(operands, 1)?;
    let (rm, _) = get_neon_reg(operands, 2)?;
    let q: u32 = if arr_d == "16b" { 1 } else { 0 };
    let word = (q << 30) | (1 << 29) | (0b01110 << 24) | (size << 22) | (1 << 21)
        | (rm << 16) | (0b000111 << 10) | (rn << 5) | rd;
    Ok(EncodeResult::Word(word))
}

// ── FADDP (float pairwise add) ──────────────────────────────────────────
/// FADDP — float add pairwise
/// Vector form: FADDP Vd.T, Vn.T, Vm.T
///   Format: 0 Q 1 01110 0 sz 1 Rm 110101 Rn Rd
/// Scalar form: FADDP Sd, Vn.2S  or FADDP Dd, Vn.2D
///   Format: 01 1 11110 0 sz 11000 01101 10 Rn Rd
pub(crate) fn encode_neon_faddp(operands: &[Operand]) -> Result<EncodeResult, String> {
    if operands.len() >= 3 {
        // Vector form: 3 operands
        let (rd, arr_d) = get_neon_reg(operands, 0)?;
        let (rn, _) = get_neon_reg(operands, 1)?;
        let (rm, _) = get_neon_reg(operands, 2)?;
        let (q, sz) = match arr_d.as_str() {
            "2s" => (0u32, 0u32),
            "4s" => (1, 0),
            "2d" => (1, 1),
            _ => return Err(format!("faddp: unsupported arrangement: {}", arr_d)),
        };
        let word = (q << 30) | (1 << 29) | (0b01110 << 24) | (sz << 22) | (1 << 21)
            | (rm << 16) | (0b110101 << 10) | (rn << 5) | rd;
        Ok(EncodeResult::Word(word))
    } else if operands.len() == 2 {
        // Scalar form: FADDP Sd, Vn.2S or FADDP Dd, Vn.2D
        let rd = match &operands[0] {
            Operand::Reg(r) => parse_reg_num(r).ok_or("invalid dest reg")?,
            _ => return Err("faddp scalar: expected register".to_string()),
        };
        let (rn, arr_n) = get_neon_reg(operands, 1)?;
        let sz = match arr_n.as_str() {
            "2s" => 0u32,
            "2d" => 1,
            _ => return Err(format!("faddp scalar: unsupported source: {}", arr_n)),
        };
        // 01 1 11110 0 sz 11000 01101 10 Rn Rd
        let word = (0b01 << 30) | (1 << 29) | (0b11110 << 24) | (sz << 22)
            | (0b11000 << 17) | (0b01101 << 12) | (0b10 << 10) | (rn << 5) | rd;
        Ok(EncodeResult::Word(word))
    } else {
        Err("faddp requires 2 or 3 operands".to_string())
    }
}

// ── SADDLV/UADDLV (signed/unsigned add long across vector) ─────────────
/// Format: 0 Q U 01110 size 11000 00011 10 Rn Rd
pub(crate) fn encode_neon_across_long(operands: &[Operand], u: u32, opcode: u32) -> Result<EncodeResult, String> {
    if operands.len() < 2 {
        return Err("saddlv/uaddlv requires 2 operands".to_string());
    }
    // Destination is a scalar register (e.g., s16), source is a vector arrangement
    let rd = match &operands[0] {
        Operand::Reg(r) => parse_reg_num(r).ok_or("invalid dest reg")?,
        Operand::RegArrangement { reg, .. } => parse_reg_num(reg).ok_or("invalid dest reg")?,
        _ => return Err("saddlv: expected register".to_string()),
    };
    let (rn, arr_n) = get_neon_reg(operands, 1)?;
    let (q, size) = neon_arr_to_q_size(&arr_n)?;
    let word = (q << 30) | (u << 29) | (0b01110 << 24) | (size << 22)
        | (0b11000 << 17) | (opcode << 12) | (0b10 << 10) | (rn << 5) | rd;
    Ok(EncodeResult::Word(word))
}

// ── Helper: detect scalar d-register 3-operand NEON operations ──────────────
pub(crate) fn is_neon_scalar_d_reg_op(operands: &[Operand]) -> bool {
    if operands.len() < 3 { return false; }
    match &operands[0] {
        Operand::Reg(r) => {
            let r = r.to_lowercase();
            r.starts_with('d') && r[1..].parse::<u32>().is_ok()
        }
        _ => false,
    }
}

// ── NEON scalar three-same: ADD/SUB Dd, Dn, Dm ────────────────────────────
/// Encode scalar NEON three-same: 01 U 11110 size 1 Rm opcode 1 Rn Rd
pub(crate) fn encode_neon_scalar_three_same(operands: &[Operand], u_bit: u32, opcode: u32, size: u32) -> Result<EncodeResult, String> {
    if operands.len() < 3 { return Err("scalar three-same requires 3 operands".to_string()); }
    let rd = match &operands[0] { Operand::Reg(r) => parse_reg_num(r).ok_or("invalid reg")?, _ => return Err("expected register".to_string()) };
    let rn = match &operands[1] { Operand::Reg(r) => parse_reg_num(r).ok_or("invalid reg")?, _ => return Err("expected register".to_string()) };
    let rm = match &operands[2] { Operand::Reg(r) => parse_reg_num(r).ok_or("invalid reg")?, _ => return Err("expected register".to_string()) };
    let word = (0b01 << 30) | (u_bit << 29) | (0b11110 << 24) | (size << 22) | (1 << 21)
        | (rm << 16) | (opcode << 11) | (1 << 10) | (rn << 5) | rd;
    Ok(EncodeResult::Word(word))
}

// ── NEON scalar ADDP: addp Dd, Vn.2d ──────────────────────────────────────
pub(crate) fn encode_neon_scalar_addp(operands: &[Operand]) -> Result<EncodeResult, String> {
    if operands.len() < 2 { return Err("scalar addp requires 2 operands".to_string()); }
    let rd = match &operands[0] { Operand::Reg(r) => parse_reg_num(r).ok_or("invalid reg")?, _ => return Err("expected d register".to_string()) };
    let rn = match &operands[1] {
        Operand::RegArrangement { reg, arrangement } => {
            if arrangement != "2d" { return Err(format!("scalar addp requires .2d source, got .{}", arrangement)); }
            parse_reg_num(reg).ok_or("invalid reg")?
        }
        _ => return Err("scalar addp: expected Vn.2d source".to_string()),
    };
    // Scalar ADDP: 01 0 11110 11 11000 11011 10 Rn Rd
    let word = (0b01 << 30) | (0b011110 << 24) | (0b11 << 22) | (0b11000 << 17)
        | (0b11011 << 12) | (0b10 << 10) | (rn << 5) | rd;
    Ok(EncodeResult::Word(word))
}

// ── NEON addp (integer pairwise add) — already handled in three-same as addp ──

// ── Forms shared by vector and scalar AdvSIMD encodings ──────────────────
//
// The scalar encoding of an AdvSIMD instruction is its vector encoding with
// bits 30 and 28 set, so one encoder covers both. These encoders reject
// operand shapes the architecture has no encoding for.

/// Bits that turn a vector encoding into the scalar one.
const SIMD_SCALAR: u32 = (1 << 30) | (1 << 28);

/// Register number, form bits (Q for a vector, `SIMD_SCALAR` for a scalar)
/// and element size (0=b, 1=h, 2=s, 3=d) of a `Vn.<T>` or b/h/s/d operand.
fn simd_shape(operands: &[Operand], idx: usize) -> Result<(u32, u32, u32), String> {
    match operands.get(idx) {
        Some(Operand::RegArrangement { reg, arrangement }) if arrangement != "1d" => {
            let num = parse_reg_num(reg).ok_or_else(|| format!("invalid NEON register: {reg}"))?;
            let (q, size) = neon_arr_to_q_size(arrangement)?;
            Ok((num, q << 30, size))
        }
        Some(Operand::Reg(name)) => {
            let num = parse_reg_num(name).ok_or_else(|| format!("invalid register: {name}"))?;
            let size = match name.as_bytes()[0].to_ascii_lowercase() {
                b'b' => 0,
                b'h' => 1,
                b's' if !name.eq_ignore_ascii_case("sp") => 2,
                b'd' => 3,
                _ => return Err(format!("expected SIMD scalar register, got {name}")),
            };
            Ok((num, SIMD_SCALAR, size))
        }
        other => Err(format!("expected SIMD register at operand {idx}, got {other:?}")),
    }
}

/// Like `simd_shape` for operand 0, requiring operands 1..`regs` to have the
/// same shape and the instruction to have exactly `total` operands.
fn simd_same_shape(operands: &[Operand], regs: usize, total: usize) -> Result<(u32, u32, u32), String> {
    if operands.len() != total {
        return Err(format!("expected {} operands, got {}", total, operands.len()));
    }
    let (rd, form, size) = simd_shape(operands, 0)?;
    for idx in 1..regs {
        let (_, f, s) = simd_shape(operands, idx)?;
        if (f, s) != (form, size) {
            return Err(format!("operand {idx} does not match the destination's shape"));
        }
    }
    Ok((rd, form, size))
}

/// `sz` bit for a float element size; only s and d elements are supported.
fn simd_float_sz(size: u32) -> Result<u32, String> {
    if size >= 2 { Ok(size - 2) } else { Err("expected single or double precision elements".to_string()) }
}

/// FMAXP/FMINP/FMAXNMP/FMINNMP: vector `Vd.T, Vn.T, Vm.T` or scalar
/// `Sd, Vn.2s` / `Dd, Vn.2d`.
pub(crate) fn encode_neon_fminmax_pairwise(operands: &[Operand], is_min: bool, vec_opcode: u32, scalar_opcode: u32) -> Result<EncodeResult, String> {
    let size_hi = is_min as u32;
    if operands.len() != 2 {
        if matches!(operands.first(), Some(Operand::Reg(_))) {
            return Err("scalar pairwise requires 2 operands".to_string());
        }
        return encode_neon_float_three_same(operands, 1, size_hi, vec_opcode);
    }
    let (rd, form, size) = simd_shape(operands, 0)?;
    let sz = simd_float_sz(size)?;
    let (rn, arr) = get_neon_reg(operands, 1)?;
    if form != SIMD_SCALAR || arr != ["2s", "2d"][sz as usize] {
        return Err("pairwise: expected Sd, Vn.2s or Dd, Vn.2d".to_string());
    }
    Ok(EncodeResult::Word(form | (1 << 29) | (0b01110 << 24) | (size_hi << 23) | (sz << 22) | (0b11000 << 17)
        | (scalar_opcode << 12) | (0b10 << 10) | (rn << 5) | rd))
}

/// FMAXV/FMINV/FMAXNMV/FMINNMV `Sd, Vn.4s`.
pub(crate) fn encode_neon_float_across(operands: &[Operand], is_min: bool, opcode: u32) -> Result<EncodeResult, String> {
    let (rd, form, size) = simd_shape(operands, 0)?;
    let (rn, arr) = get_neon_reg(operands, 1)?;
    if operands.len() != 2 || form != SIMD_SCALAR || size != 2 || arr != "4s" {
        return Err("float across-vector: expected Sd, Vn.4s".to_string());
    }
    Ok(EncodeResult::Word((1 << 30) | (1 << 29) | (0b01110 << 24) | ((is_min as u32) << 23) | (0b11000 << 17)
        | (opcode << 12) | (0b10 << 10) | (rn << 5) | rd))
}

/// URECPE/URSQRTE, `.2s` and `.4s` only.
pub(crate) fn encode_neon_int_estimate(operands: &[Operand], u_bit: u32) -> Result<EncodeResult, String> {
    let (rd, form, size) = simd_same_shape(operands, 2, 2)?;
    if form == SIMD_SCALAR || size != 2 {
        return Err("urecpe/ursqrte: expected .2s or .4s operands".to_string());
    }
    let rn = simd_shape(operands, 1)?.0;
    Ok(EncodeResult::Word(form | (u_bit << 29) | (0b01110 << 24) | (1 << 23) | (0b10000 << 17)
        | (0b11100 << 12) | (0b10 << 10) | (rn << 5) | rd))
}

/// FCVTXN `Vd.2s, Vn.2d` / `Sd, Dn` and FCVTXN2 `Vd.4s, Vn.2d`.
pub(crate) fn encode_neon_fcvtxn(operands: &[Operand], is_high: bool) -> Result<EncodeResult, String> {
    const Q: u32 = 1 << 30;
    let (rd, dform, dsize) = simd_shape(operands, 0)?;
    let (rn, nform, nsize) = simd_shape(operands, 1)?;
    let ok = match (dform, nform) {
        (0, Q) => !is_high,
        (Q, Q) => is_high,
        (SIMD_SCALAR, SIMD_SCALAR) => !is_high,
        _ => false,
    };
    if operands.len() != 2 || !ok || (dsize, nsize) != (2, 3) {
        return Err("fcvtxn: invalid operand combination".to_string());
    }
    Ok(EncodeResult::Word(dform | (1 << 29) | (0b01110 << 24) | (1 << 22) | (0b10000 << 17)
        | (0b10110 << 12) | (0b10 << 10) | (rn << 5) | rd))
}

/// SHLL/SHLL2 `Vd.Ta, Vn.Tb, #shift`, where shift is the source element width.
pub(crate) fn encode_neon_shll_full(operands: &[Operand], is_high: bool) -> Result<EncodeResult, String> {
    let (rd, arr_d) = get_neon_reg(operands, 0)?;
    let (rn, arr_n) = get_neon_reg(operands, 1)?;
    let shift = get_imm(operands, 2)?;
    let (q, size) = match (arr_d.as_str(), arr_n.as_str()) {
        ("8h", "8b") => (0, 0),
        ("8h", "16b") => (1, 0),
        ("4s", "4h") => (0, 1),
        ("4s", "8h") => (1, 1),
        ("2d", "2s") => (0, 2),
        ("2d", "4s") => (1, 2),
        _ => return Err(format!("shll: unsupported arrangements: {arr_d}, {arr_n}")),
    };
    if operands.len() != 3 || q != is_high as u32 {
        return Err("shll/shll2: invalid operand combination".to_string());
    }
    if shift != 8i64 << size {
        return Err(format!("shll: shift must be {}, got {}", 8 << size, shift));
    }
    Ok(EncodeResult::Word((q << 30) | (1 << 29) | (0b01110 << 24) | (size << 22) | (0b10000 << 17)
        | (0b10011 << 12) | (0b10 << 10) | (rn << 5) | rd))
}

/// SMOV `Wd, Vn.{b,h}[i]` / `Xd, Vn.{b,h,s}[i]`.
pub(crate) fn encode_neon_smov(operands: &[Operand]) -> Result<EncodeResult, String> {
    let (rd, is_64) = get_reg(operands, 0)?;
    let gpr = matches!(operands.first(), Some(Operand::Reg(r))
        if (is_64bit_reg(r) || is_32bit_reg(r)) && !r.to_lowercase().ends_with("sp"));
    let Some(Operand::RegLane { reg, elem_size, index }) = operands.get(1) else {
        return Err("smov: expected register lane operand".to_string());
    };
    if !gpr || operands.len() != 2 {
        return Err("smov: expected Wd or Xd and one vector lane".to_string());
    }
    let rn = parse_reg_num(reg).ok_or_else(|| format!("invalid NEON register: {reg}"))?;
    let imm5 = match (elem_size.as_str(), *index) {
        ("b", i @ 0..=15) => (i << 1) | 1,
        ("h", i @ 0..=7) => (i << 2) | 2,
        ("s", i @ 0..=3) if is_64 => (i << 3) | 4,
        _ => return Err(format!("smov: invalid lane {reg}.{elem_size}[{index}]")),
    };
    Ok(EncodeResult::Word(((is_64 as u32) << 30) | (0b01110 << 24) | (imm5 << 16)
        | (0b001011 << 10) | (rn << 5) | rd))
}

/// True if operand `idx` is a `Vn.<T>` or b/h/s/d register, as opposed to a
/// general-purpose register.
pub(crate) fn is_simd_operand(operands: &[Operand], idx: usize) -> bool {
    simd_shape(operands, idx).is_ok()
}

/// True for the zero operand of a float compare: `#0.0` or `#0`.
pub(crate) fn is_float_zero(operand: Option<&Operand>) -> bool {
    match operand {
        Some(Operand::Imm(0)) => true,
        Some(Operand::Expr(s) | Operand::Symbol(s)) => s.parse::<f64>().is_ok_and(|v| v == 0.0 && v.is_sign_positive()),
        _ => false,
    }
}

/// Require that a scalar operand has one of the element sizes in `sizes`.
fn simd_check_scalar(form: u32, size: u32, sizes: &[u32]) -> Result<(), String> {
    if form == SIMD_SCALAR && !sizes.contains(&size) {
        return Err("no scalar form with this register size".to_string());
    }
    Ok(())
}

/// Shapes of a long, wide or narrow operation: the vector or scalar operand
/// `wide` must have elements twice the size of those of `narrow`, whose Q bit
/// is `is_high`. Returns the form bits and the narrow element size.
fn simd_widening(operands: &[Operand], wide: usize, narrow: usize, is_high: bool) -> Result<(u32, u32), String> {
    const Q: u32 = 1 << 30;
    let (_, wform, wsize) = simd_shape(operands, wide)?;
    let (_, nform, nsize) = simd_shape(operands, narrow)?;
    let ok = match (wform, nform) {
        (SIMD_SCALAR, SIMD_SCALAR) => !is_high,
        (Q, 0) => !is_high,
        (Q, Q) => is_high,
        _ => false,
    };
    if !ok || wsize != nsize + 1 {
        return Err("operand arrangements do not match a long/narrow form".to_string());
    }
    Ok((nform, nsize))
}

/// Integer three-same, vector or scalar.
/// Format: 0 Q U 01110 size 1 Rm opcode 1 Rn Rd
///
/// `u_bit`: U field (bit 29), `opcode`: bits 15-11
pub(crate) fn encode_neon_three_same(operands: &[Operand], u_bit: u32, opcode: u32) -> Result<EncodeResult, String> {
    let (rd, form, size) = simd_same_shape(operands, 3, 3)?;
    let (scalar_sizes, vector_sizes): (&[u32], &[u32]) = match opcode {
        0b00001 | 0b00101 | 0b01001 | 0b01011 => (&[0, 1, 2, 3], &[0, 1, 2, 3]), // saturating add/sub/shift
        0b00110 | 0b00111 | 0b01000 | 0b01010 | 0b10001 => (&[3], &[0, 1, 2, 3]), // compares, shifts
        0b10110 => (&[1, 2], &[1, 2]),            // sqdmulh, sqrdmulh
        0b10000 | 0b10111 => (&[], &[0, 1, 2, 3]), // add/sub, addp
        _ => (&[], &[0, 1, 2]),
    };
    simd_check_scalar(form, size, scalar_sizes)?;
    if !vector_sizes.contains(&size) {
        return Err("unsupported element size".to_string());
    }
    let (rn, rm) = (simd_shape(operands, 1)?.0, simd_shape(operands, 2)?.0);
    Ok(EncodeResult::Word(form | (u_bit << 29) | (0b01110 << 24) | (size << 22) | (1 << 21)
        | (rm << 16) | (opcode << 11) | (1 << 10) | (rn << 5) | rd))
}

/// Float three-same, vector or scalar. Callers with a separate scalar
/// instruction class (FADD, FMUL, ...) dispatch scalar operands elsewhere.
/// Format: 0 Q U 01110 size_hi:sz 1 Rm opcode 1 Rn Rd
pub(crate) fn encode_neon_float_three_same(operands: &[Operand], u_bit: u32, size_hi: u32, opcode: u32) -> Result<EncodeResult, String> {
    let (rd, form, size) = simd_same_shape(operands, 3, 3)?;
    let has_scalar = matches!((u_bit, size_hi, opcode),
        (1, 1, 0b11010) | (0, 0, 0b11011) | (_, _, 0b11100 | 0b11101) | (0, _, 0b11111));
    simd_check_scalar(form, size, if has_scalar { &[2, 3] } else { &[] })?;
    let sz = simd_float_sz(size)?;
    let (rn, rm) = (simd_shape(operands, 1)?.0, simd_shape(operands, 2)?.0);
    Ok(EncodeResult::Word(form | (u_bit << 29) | (0b01110 << 24) | (size_hi << 23) | (sz << 22) | (1 << 21)
        | (rm << 16) | (opcode << 11) | (1 << 10) | (rn << 5) | rd))
}

/// Integer two-register misc, vector or scalar: ABS, NEG, SQABS, SUQADD, CLZ, ...
/// Format: 0 Q U 01110 size 10000 opcode 10 Rn Rd
pub(crate) fn encode_neon_two_misc(operands: &[Operand], u_bit: u32, opcode: u32) -> Result<EncodeResult, String> {
    let (rd, form, size) = simd_same_shape(operands, 2, 2)?;
    let (scalar_sizes, max_size): (&[u32], u32) = match opcode {
        0b00011 | 0b00111 => (&[0, 1, 2, 3], 3), // suqadd/usqadd, sqabs/sqneg
        0b01011 => (&[3], 3),                    // abs, neg
        0b00000 => (&[], 1),                     // rev32
        0b00001 => (&[], 0),                     // rev16
        _ => (&[], 2),
    };
    simd_check_scalar(form, size, scalar_sizes)?;
    if size > max_size {
        return Err("unsupported element size".to_string());
    }
    let rn = simd_shape(operands, 1)?.0;
    Ok(EncodeResult::Word(form | (u_bit << 29) | (0b01110 << 24) | (size << 22) | (0b10000 << 17)
        | (opcode << 12) | (0b10 << 10) | (rn << 5) | rd))
}

/// Float two-register misc, vector or scalar: FRECPE, FCVTNS, SCVTF, FNEG, ...
/// Callers with a separate scalar instruction class dispatch scalars elsewhere.
/// Format: 0 Q U 01110 size_hi:sz 10000 opcode 10 Rn Rd
pub(crate) fn encode_neon_float_two_misc(operands: &[Operand], u_bit: u32, size_hi: u32, opcode: u32) -> Result<EncodeResult, String> {
    let (rd, form, size) = simd_same_shape(operands, 2, 2)?;
    let sz = simd_float_sz(size)?;
    let rn = simd_shape(operands, 1)?.0;
    Ok(EncodeResult::Word(form | (u_bit << 29) | (0b01110 << 24) | (size_hi << 23) | (sz << 22) | (0b10000 << 17)
        | (opcode << 12) | (0b10 << 10) | (rn << 5) | rd))
}

/// Integer compare with zero, vector or d-register: CMEQ/CMGE/... `Vd, Vn, #0`.
pub(crate) fn encode_neon_cmp_zero(operands: &[Operand], u_bit: u32, opcode: u32) -> Result<EncodeResult, String> {
    let (rd, form, size) = simd_same_shape(operands, 2, 3)?;
    simd_check_scalar(form, size, &[3])?;
    if !matches!(operands[2], Operand::Imm(0)) {
        return Err("compare with zero: expected #0".to_string());
    }
    let rn = simd_shape(operands, 1)?.0;
    Ok(EncodeResult::Word(form | (u_bit << 29) | (0b01110 << 24) | (size << 22) | (0b10000 << 17)
        | (opcode << 12) | (0b10 << 10) | (rn << 5) | rd))
}

/// Float compare with zero, vector or scalar: FCMEQ/FCMGE/... `Vd, Vn, #0.0`.
pub(crate) fn encode_neon_float_cmp_zero(operands: &[Operand], u_bit: u32, opcode: u32) -> Result<EncodeResult, String> {
    let (rd, form, size) = simd_same_shape(operands, 2, 3)?;
    let sz = simd_float_sz(size)?;
    if !is_float_zero(operands.get(2)) {
        return Err("float compare with zero: expected #0.0".to_string());
    }
    let rn = simd_shape(operands, 1)?.0;
    Ok(EncodeResult::Word(form | (u_bit << 29) | (0b01110 << 24) | (1 << 23) | (sz << 22) | (0b10000 << 17)
        | (opcode << 12) | (0b10 << 10) | (rn << 5) | rd))
}

/// SADDLP/UADDLP/SADALP/UADALP. `size` is that of the source elements.
pub(crate) fn encode_neon_pairwise_long(operands: &[Operand], u_bit: u32, opcode: u32) -> Result<EncodeResult, String> {
    let (rd, arr_d) = get_neon_reg(operands, 0)?;
    let (rn, arr_n) = get_neon_reg(operands, 1)?;
    let ok = matches!((arr_d.as_str(), arr_n.as_str()),
        ("4h", "8b") | ("8h", "16b") | ("2s", "4h") | ("4s", "8h") | ("1d", "2s") | ("2d", "4s"));
    if operands.len() != 2 || !ok {
        return Err(format!("pairwise long: unsupported arrangements: {arr_d}, {arr_n}"));
    }
    let (q, size) = neon_arr_to_q_size(&arr_n)?;
    Ok(EncodeResult::Word((q << 30) | (u_bit << 29) | (0b01110 << 24) | (size << 22) | (0b10000 << 17)
        | (opcode << 12) | (0b10 << 10) | (rn << 5) | rd))
}

/// Narrowing two-register misc: XTN (vector), SQXTN/UQXTN/SQXTUN (also scalar).
pub(crate) fn encode_neon_two_misc_narrow(operands: &[Operand], u_bit: u32, opcode: u32, is_high: bool) -> Result<EncodeResult, String> {
    let (form, size) = simd_widening(operands, 1, 0, is_high)?;
    if operands.len() != 2 || (form == SIMD_SCALAR && (u_bit, opcode) == (0, 0b10010)) {
        return Err("invalid operands for narrowing instruction".to_string());
    }
    let (rd, rn) = (simd_shape(operands, 0)?.0, simd_shape(operands, 1)?.0);
    Ok(EncodeResult::Word(form | (u_bit << 29) | (0b01110 << 24) | (size << 22) | (0b10000 << 17)
        | (opcode << 12) | (0b10 << 10) | (rn << 5) | rd))
}

/// Narrowing shift right: SHRN/RSHRN (vector), SQSHRN/UQSHRN/SQSHRUN and
/// their rounding variants (also scalar).
/// Format: 0 Q U 011110 immh:immb opcode 1 Rn Rd, immh:immb = 2*esize - shift
pub(crate) fn encode_neon_shift_narrow(operands: &[Operand], u_bit: u32, opcode: u32, is_high: bool) -> Result<EncodeResult, String> {
    let (form, size) = simd_widening(operands, 1, 0, is_high)?;
    if operands.len() != 3 || (form == SIMD_SCALAR && u_bit == 0 && opcode & 0b10 == 0) {
        return Err("invalid operands for narrowing shift".to_string());
    }
    let (rd, rn) = (simd_shape(operands, 0)?.0, simd_shape(operands, 1)?.0);
    let immhb = simd_right_shift(get_imm(operands, 2)?, size)?;
    Ok(EncodeResult::Word(form | (u_bit << 29) | (0b011110 << 23) | (immhb << 16)
        | (opcode << 11) | (1 << 10) | (rn << 5) | rd))
}

/// immh:immb for a right shift (or fixed-point fraction width) of 1..=esize.
fn simd_right_shift(shift: i64, size: u32) -> Result<u32, String> {
    let esize = 8i64 << size;
    if !(1..=esize).contains(&shift) {
        return Err(format!("shift {shift} out of range 1..={esize}"));
    }
    Ok((2 * esize - shift) as u32)
}

/// Shift right by immediate, vector or d-register: SSHR, USRA, SRSHR, SRI, ...
/// Format: 0 Q U 011110 immh:immb opcode Rn Rd, with bit 10 part of `opcode`.
pub(crate) fn encode_neon_shift_right(operands: &[Operand], u_bit: u32, opcode: u32) -> Result<EncodeResult, String> {
    let (rd, form, size) = simd_same_shape(operands, 2, 3)?;
    simd_check_scalar(form, size, &[3])?;
    let rn = simd_shape(operands, 1)?.0;
    let immhb = simd_right_shift(get_imm(operands, 2)?, size)?;
    Ok(EncodeResult::Word(form | (u_bit << 29) | (0b011110 << 23) | (immhb << 16)
        | (opcode << 10) | (rn << 5) | rd))
}

/// Shift left by immediate, vector or scalar: SHL, SLI (d-register only),
/// SQSHL, UQSHL, SQSHLU.
/// Format: 0 Q U 011110 immh:immb opcode 1 Rn Rd, immh:immb = esize + shift
pub(crate) fn encode_neon_shift_left_imm(operands: &[Operand], u_bit: u32, opcode: u32) -> Result<EncodeResult, String> {
    let (rd, form, size) = simd_same_shape(operands, 2, 3)?;
    simd_check_scalar(form, size, if opcode == 0b01010 { &[3] } else { &[0, 1, 2, 3] })?;
    let rn = simd_shape(operands, 1)?.0;
    let shift = get_imm(operands, 2)?;
    let esize = 8u32 << size;
    if !(0..esize as i64).contains(&shift) {
        return Err(format!("shift {} out of range 0..={}", shift, esize - 1));
    }
    Ok(EncodeResult::Word(form | (u_bit << 29) | (0b011110 << 23) | ((esize + shift as u32) << 16)
        | (opcode << 11) | (1 << 10) | (rn << 5) | rd))
}

/// Three-different long: `Vd.Ta, Vn.Tb, Vm.Tb`, and the scalar SQDMULL,
/// SQDMLAL, SQDMLSL.
/// Format: 0 Q U 01110 size 1 Rm opcode 00 Rn Rd
///
/// `opcode`: bits 15-12, `is_high`: true for the "2" variant (upper half)
pub(crate) fn encode_neon_three_diff(operands: &[Operand], u_bit: u32, opcode: u32, is_high: bool) -> Result<EncodeResult, String> {
    let (form, size) = simd_widening(operands, 0, 1, is_high)?;
    let saturating = matches!(opcode, 0b1001 | 0b1011 | 0b1101);
    simd_check_scalar(form, size, if saturating { &[1, 2] } else { &[] })?;
    let (rm, mform, msize) = simd_shape(operands, 2)?;
    if operands.len() != 3 || (mform, msize) != (form, size) || (saturating && size == 0) {
        return Err("invalid operands for long instruction".to_string());
    }
    let (rd, rn) = (simd_shape(operands, 0)?.0, simd_shape(operands, 1)?.0);
    Ok(EncodeResult::Word(form | (u_bit << 29) | (0b01110 << 24) | (size << 22) | (1 << 21)
        | (rm << 16) | (opcode << 12) | (rn << 5) | rd))
}

/// Three-different wide: SADDW/UADDW/SSUBW/USUBW `Vd.Ta, Vn.Ta, Vm.Tb`.
pub(crate) fn encode_neon_three_diff_wide(operands: &[Operand], u_bit: u32, opcode: u32, is_high: bool) -> Result<EncodeResult, String> {
    let (form, size) = simd_widening(operands, 1, 2, is_high)?;
    let (rd, _, _) = simd_same_shape(operands, 2, 3)?;
    simd_check_scalar(form, size, &[])?;
    let (rn, rm) = (simd_shape(operands, 1)?.0, simd_shape(operands, 2)?.0);
    Ok(EncodeResult::Word(form | (u_bit << 29) | (0b01110 << 24) | (size << 22) | (1 << 21)
        | (rm << 16) | (opcode << 12) | (rn << 5) | rd))
}

/// PMULL/PMULL2: `Vd.8h` from bytes or `Vd.1q` from doublewords.
pub(crate) fn encode_neon_pmull(operands: &[Operand], is_pmull2: bool) -> Result<EncodeResult, String> {
    let (rd, arr_d) = get_neon_reg(operands, 0)?;
    if arr_d == "8h" {
        return encode_neon_three_diff(operands, 0, 0b1110, is_pmull2);
    }
    let (rn, arr_n) = get_neon_reg(operands, 1)?;
    let (rm, arr_m) = get_neon_reg(operands, 2)?;
    let src = if is_pmull2 { "2d" } else { "1d" };
    if operands.len() != 3 || arr_d != "1q" || arr_n != src || arr_m != src {
        return Err(format!("pmull: unsupported arrangements: {arr_d}, {arr_n}, {arr_m}"));
    }
    Ok(EncodeResult::Word(((is_pmull2 as u32) << 30) | (0b01110 << 24) | (0b11 << 22) | (1 << 21)
        | (rm << 16) | (0b1110 << 12) | (rn << 5) | rd))
}

/// L, M, Rm and H bits of a `Vm.<T>[index]` operand for elements of `size`.
fn simd_lane(operand: Option<&Operand>, size: u32) -> Result<u32, String> {
    let Some(Operand::RegLane { reg, elem_size, index }) = operand else {
        return Err(format!("expected register lane, got {operand:?}"));
    };
    let rm = parse_reg_num(reg).ok_or_else(|| format!("invalid NEON register: {reg}"))?;
    match (elem_size.as_str(), size, *index) {
        // The index is H:L:M, which leaves four bits for Rm.
        ("h", 1, i @ 0..=7) if rm < 16 => Ok(((i >> 2) << 11) | (((i >> 1) & 1) << 21) | ((i & 1) << 20) | (rm << 16)),
        // The index is H:L, and M:Rm are five contiguous bits.
        ("s", 2, i @ 0..=3) => Ok(((i >> 1) << 11) | ((i & 1) << 21) | (rm << 16)),
        ("d", 3, i @ 0..=1) => Ok((i << 11) | (rm << 16)),
        _ => Err(format!("invalid lane {reg}.{elem_size}[{index}]")),
    }
}

/// By-element multiply: MUL/MLA/MLS (vector), SQDMULH/SQRDMULH (also scalar).
/// Format: 0 Q U 01111 size L M Rm opcode H 0 Rn Rd
pub(crate) fn encode_neon_elem(operands: &[Operand], u_bit: u32, opcode: u32) -> Result<EncodeResult, String> {
    let (rd, form, size) = simd_same_shape(operands, 2, 3)?;
    simd_check_scalar(form, size, if matches!(opcode, 0b1100 | 0b1101) { &[1, 2] } else { &[] })?;
    if size == 3 {
        return Err("unsupported element size for by-element".to_string());
    }
    let rn = simd_shape(operands, 1)?.0;
    Ok(EncodeResult::Word(form | (u_bit << 29) | (0b01111 << 24) | (size << 22)
        | simd_lane(operands.get(2), size)? | (opcode << 12) | (rn << 5) | rd))
}

/// By-element long multiply: SMULL, UMLAL, ... (vector), and SQDMULL,
/// SQDMLAL, SQDMLSL (also scalar).
pub(crate) fn encode_neon_elem_long(operands: &[Operand], u_bit: u32, opcode: u32, is_high: bool) -> Result<EncodeResult, String> {
    let (form, size) = simd_widening(operands, 0, 1, is_high)?;
    simd_check_scalar(form, size, if matches!(opcode, 0b0011 | 0b0111 | 0b1011) { &[1, 2] } else { &[] })?;
    if operands.len() != 3 {
        return Err("by-element long requires 3 operands".to_string());
    }
    let (rd, rn) = (simd_shape(operands, 0)?.0, simd_shape(operands, 1)?.0);
    Ok(EncodeResult::Word(form | (u_bit << 29) | (0b01111 << 24) | (size << 22)
        | simd_lane(operands.get(2), size)? | (opcode << 12) | (rn << 5) | rd))
}

/// Float by-element multiply, vector or scalar: FMUL, FMLA, FMLS, FMULX.
pub(crate) fn encode_neon_float_elem(operands: &[Operand], u_bit: u32, opcode: u32) -> Result<EncodeResult, String> {
    let (rd, form, size) = simd_same_shape(operands, 2, 3)?;
    let sz = simd_float_sz(size)?;
    let rn = simd_shape(operands, 1)?.0;
    Ok(EncodeResult::Word(form | (u_bit << 29) | (0b01111 << 24) | (1 << 23) | (sz << 22)
        | simd_lane(operands.get(2), size)? | (opcode << 12) | (rn << 5) | rd))
}

/// Integer across-vector reductions: ADDV, SMAXV, UMAXV, SMINV, UMINV.
/// Format: 0 Q U 01110 size 11000 opcode 10 Rn Rd
pub(crate) fn encode_neon_across(operands: &[Operand], u_bit: u32, opcode: u32) -> Result<EncodeResult, String> {
    let (rd, dform, dsize) = simd_shape(operands, 0)?;
    let (rn, nform, nsize) = simd_shape(operands, 1)?;
    let ok = operands.len() == 2 && dform == SIMD_SCALAR && nform != SIMD_SCALAR && dsize == nsize;
    // .2s and .2d have no across-vector form.
    if !ok || nsize == 3 || (nsize, nform) == (2, 0) {
        return Err("across-vector: unsupported operands".to_string());
    }
    Ok(EncodeResult::Word(nform | (u_bit << 29) | (0b01110 << 24) | (nsize << 22) | (0b11000 << 17)
        | (opcode << 12) | (0b10 << 10) | (rn << 5) | rd))
}

/// Conversions between floating point and fixed point with `#fbits`:
/// SCVTF/UCVTF/FCVTZS/FCVTZU, vector, SIMD scalar, or with a general register.
pub(crate) fn encode_fixed_point_convert(operands: &[Operand], u_bit: u32, to_float: bool) -> Result<EncodeResult, String> {
    if operands.len() != 3 {
        return Err("fixed-point conversion requires 3 operands".to_string());
    }
    let fbits = get_imm(operands, 2)?;
    if is_simd_operand(operands, 0) && is_simd_operand(operands, 1) {
        let (rd, form, size) = simd_same_shape(operands, 2, 3)?;
        simd_float_sz(size)?;
        let rn = simd_shape(operands, 1)?.0;
        let opcode = if to_float { 0b11100 } else { 0b11111 };
        return Ok(EncodeResult::Word(form | (u_bit << 29) | (0b011110 << 23) | (simd_right_shift(fbits, size)? << 16)
            | (opcode << 11) | (1 << 10) | (rn << 5) | rd));
    }
    // sf 0011110 ftype 0 rmode opcode scale Rn Rd, scale = 64 - fbits
    let (fp, gp) = if to_float { (0, 1) } else { (1, 0) };
    let (fp_reg, form, size) = simd_shape(operands, fp)?;
    let sz = simd_float_sz(size)?;
    let (gp_reg, is_64) = get_reg(operands, gp)?;
    if form != SIMD_SCALAR || !(1..=if is_64 { 64 } else { 32 }).contains(&fbits) {
        return Err("invalid operands for fixed-point conversion".to_string());
    }
    let (rd, rn, op) = if to_float { (fp_reg, gp_reg, 0b00010) } else { (gp_reg, fp_reg, 0b11000) };
    Ok(EncodeResult::Word(((is_64 as u32) << 31) | (0b11110 << 24) | (sz << 22) | ((op | u_bit) << 16)
        | ((64 - fbits as u32) << 10) | (rn << 5) | rd))
}

/// FCVT{N,M,A,P,Z}{S,U}: to a vector or SIMD scalar, or to a general register.
/// `size_hi`/`opcode` select the SIMD encoding, `rmode`/`gp_opcode` the other.
pub(crate) fn encode_fcvt_to_int(operands: &[Operand], u_bit: u32, size_hi: u32, opcode: u32, rmode: u32, gp_opcode: u32) -> Result<EncodeResult, String> {
    if is_simd_operand(operands, 0) {
        encode_neon_float_two_misc(operands, u_bit, size_hi, opcode)
    } else {
        encode_fcvt_rounding(operands, rmode, gp_opcode | u_bit)
    }
}

/// SCVTF/UCVTF of an integer: from a vector or SIMD scalar, or from a general
/// register.
pub(crate) fn encode_int_convert_to_float(operands: &[Operand], u_bit: u32) -> Result<EncodeResult, String> {
    if operands.len() == 3 {
        encode_fixed_point_convert(operands, u_bit, true)
    } else if is_simd_operand(operands, 1) {
        encode_neon_float_two_misc(operands, u_bit, 0, 0b11101)
    } else {
        encode_int_to_float(operands, u_bit == 0)
    }
}
