//! Full unrolling of small loops that run a constant number of times.
//!
//!   h: %k = phi [1, pre], [%k1, b]          h: %k = copy 1
//!      %c = cmp slt %k, 8                       br b
//!      condbr %c, b, exit               =>  b: <body, k = 1>
//!   b: <body>                                  <body, k = 2> ... <body, k = 7>
//!      %k1 = add %k, 1                         br exit
//!      br h
//!
//! zlib's braided CRC steps through the 8 bytes of each word with
//! `for (k = 1; k < W; k++)`, a variable shift and table row per byte.
//! Unrolled, each copy's `k` is a constant: the shift and the mask fold into
//! a bit-field extract and the row into the load's address, as clang does.
//!
//! Only the simplest shape: a header holding phis and one compare of a phi
//! with a constant, branching to a single body block (straight-line code,
//! no calls, atomics or inline asm) that branches back, the phi stepping by
//! a constant in the body. The trip count is found by running the
//! loop on its constants (the induction variable may go through casts:
//! an int compared and stepped at 64 bits); at most MAX_TRIPS iterations
//! and MAX_UNROLLED instructions in all. The header's own instructions
//! after its phis (casts of the counter, the compare) are copied into each
//! iteration too. Each copy reads the values the previous copy gave
//! the phis (through copies, which copy propagation removes), and uses
//! after the loop read the values after the last copy.

use crate::common::fx_hash::{FxHashMap, FxHashSet};
use crate::common::source::Span;
use crate::common::types::IrType;
use crate::ir::analysis;
use crate::ir::reexports::{BasicBlock, BlockId, Instruction, IrBinOp, IrFunction, Operand, Terminator, Value};
use super::copy_prop::{replace_operands_in_instruction, replace_operands_in_terminator};
use super::loop_analysis;

/// Most iterations unrolled for a single-block loop.
const MAX_TRIPS: u64 = 16;
/// Most iterations unrolled for a multi-block loop (e.g. a 2-trip outer loop
/// enclosing an inner search loop, like scalar-bench's tree lookup).
const MAX_MULTI_TRIPS: u64 = 4;
/// Maximum blocks allowed in a multi-block loop before unrolling.
const MAX_MULTI_BLOCKS: usize = 16;
/// Most instructions the unrolled body may hold, not counting copies, casts
/// and symbol addresses (most fold away or cost nothing).
const MAX_UNROLLED: usize = 600;

pub(crate) fn unroll_function_with_labels(func: &mut IrFunction, next_block_id: &mut u32) -> usize {
    let mut total = 0;
    // Each unrolling changes the CFG; find the next loop afresh.
    for _ in 0..32 {
        if func.blocks.len() < 3 || !unroll_one(func, next_block_id) {
            break;
        }
        total += 1;
    }
    total
}

#[cfg(test)]
pub(crate) fn unroll_function(func: &mut IrFunction) -> usize {
    let mut next_block_id = func.blocks.iter().map(|b| b.label.0).max().unwrap_or(0) + 1;
    unroll_function_with_labels(func, &mut next_block_id)
}

/// A value truncated to `ty` and extended back by its signedness.
fn wrap(v: i64, ty: IrType) -> i64 {
    match (ty.size(), ty.is_unsigned()) {
        (1, true) => v as u8 as i64,
        (1, false) => v as i8 as i64,
        (2, true) => v as u16 as i64,
        (2, false) => v as i16 as i64,
        (4, true) => v as u32 as i64,
        (4, false) => v as i32 as i64,
        _ => v,
    }
}

fn konst(op: &Operand) -> Option<i64> {
    match op {
        Operand::Const(c) => c.to_i64_exact(),
        Operand::Value(_) => None,
    }
}

/// Whether the body may be copied: straight-line code without side effects
/// beyond plain memory accesses.
fn copyable(inst: &Instruction) -> bool {
    matches!(inst, Instruction::BinOp { .. } | Instruction::UnaryOp { .. } | Instruction::Cmp { .. }
        | Instruction::Cast { .. } | Instruction::Copy { .. } | Instruction::GetElementPtr { .. }
        | Instruction::Select { .. } | Instruction::GlobalAddr { .. }
        | Instruction::Load { volatile: false, .. } | Instruction::Store { volatile: false, .. })
}

/// An instruction without memory access or side effects.
fn pure(inst: &Instruction) -> bool {
    copyable(inst) && !matches!(inst, Instruction::Load { .. } | Instruction::Store { .. })
}

/// Whether v is used outside the given set of loop blocks.
fn used_outside_set(func: &IrFunction, body: &FxHashSet<usize>, v: Value) -> bool {
    func.blocks.iter().enumerate().filter(|&(k, _)| !body.contains(&k)).any(|(_, block)| {
        let mut used = false;
        for inst in &block.instructions {
            inst.for_each_used_value(|u| used |= u == v.0);
        }
        block.terminator.for_each_used_value(|u| used |= u == v.0);
        used
    })
}

/// Whether v is used outside blocks h and b.
fn used_outside(func: &IrFunction, h: usize, b: usize, v: Value) -> bool {
    func.blocks.iter().enumerate().filter(|&(k, _)| k != h && k != b).any(|(_, block)| {
        let mut used = false;
        for inst in &block.instructions {
            inst.for_each_used_value(|u| used |= u == v.0);
        }
        block.terminator.for_each_used_value(|u| used |= u == v.0);
        used
    })
}

/// Evaluate the integer copies, casts, operations and compares of insts
/// whose operands are known, adding their values to known (each held as
/// its type holds it: sign- or zero-extended).
fn evaluate(insts: &[Instruction], known: &mut FxHashMap<u32, i64>) {
    for inst in insts {
        let val = |o: &Operand, known: &FxHashMap<u32, i64>| match o {
            Operand::Const(c) => c.to_i64_exact(),
            Operand::Value(v) => known.get(&v.0).copied(),
        };
        let r = match inst {
            Instruction::Copy { dest, src } => val(src, known).map(|x| (*dest, x)),
            Instruction::Cast { dest, src, from_ty, to_ty } if from_ty.is_integer() && to_ty.is_integer() && to_ty.size() <= 8 => {
                val(src, known).map(|x| (*dest, wrap(x, *to_ty)))
            }
            Instruction::BinOp { dest, op, lhs, rhs, ty } if ty.is_integer() && ty.size() <= 8 => {
                match (val(lhs, known), val(rhs, known)) {
                    (Some(a), Some(b)) => binop(*op, a, b, *ty).map(|x| (*dest, wrap(x, *ty))),
                    _ => None,
                }
            }
            Instruction::Cmp { dest, op, lhs, rhs, ty } if ty.is_integer() && ty.size() <= 8 => {
                match (val(lhs, known), val(rhs, known)) {
                    (Some(a), Some(b)) => Some((*dest, op.eval_i64(wrap(a, *ty), wrap(b, *ty)) as i64)),
                    _ => None,
                }
            }
            _ => None,
        };
        if let Some((d, x)) = r {
            known.insert(d.0, x);
        }
    }
}

/// The integer operations evaluate handles, at the width of ty.
fn binop(op: IrBinOp, a: i64, b: i64, ty: IrType) -> Option<i64> {
    let bits = ty.size() as u32 * 8;
    let unsigned = |x: i64| if bits == 64 { x as u64 } else { x as u64 & ((1u64 << bits) - 1) };
    Some(match op {
        IrBinOp::Add => a.wrapping_add(b),
        IrBinOp::Sub => a.wrapping_sub(b),
        IrBinOp::Mul => a.wrapping_mul(b),
        IrBinOp::And => a & b,
        IrBinOp::Or => a | b,
        IrBinOp::Xor => a ^ b,
        IrBinOp::Shl if (0..bits as i64).contains(&b) => a.wrapping_shl(b as u32),
        IrBinOp::LShr if (0..bits as i64).contains(&b) => (unsigned(a) >> b) as i64,
        IrBinOp::AShr if (0..bits as i64).contains(&b) => a >> b,
        _ => return None,
    })
}

fn set_dest(inst: &mut Instruction, v: Value) {
    match inst {
        Instruction::BinOp { dest, .. } | Instruction::UnaryOp { dest, .. } | Instruction::Cmp { dest, .. }
        | Instruction::Cast { dest, .. } | Instruction::Copy { dest, .. } | Instruction::GetElementPtr { dest, .. }
        | Instruction::Select { dest, .. } | Instruction::GlobalAddr { dest, .. } | Instruction::Load { dest, .. }
        | Instruction::Phi { dest, .. } => {
            *dest = v
        }
        _ => {}
    }
}

fn remap_term_labels(term: &mut Terminator, map: &FxHashMap<BlockId, BlockId>) {
    let r = |l: &mut BlockId| {
        if let Some(&n) = map.get(l) {
            *l = n;
        }
    };
    match term {
        Terminator::Branch(t) => r(t),
        Terminator::CondBranch { true_label, false_label, .. } => {
            r(true_label);
            r(false_label);
        }
        Terminator::Switch { default, cases, .. } => {
            r(default);
            for (_, t) in cases {
                r(t);
            }
        }
        Terminator::Return(_) | Terminator::IndirectBranch { .. } | Terminator::Unreachable => {}
    }
}

/// Find one loop of the supported shape and unroll it.
fn unroll_one(func: &mut IrFunction, next_block_id: &mut u32) -> bool {
    let cfg = analysis::CfgAnalysis::build(func);
    let loops = loop_analysis::find_natural_loops(cfg.num_blocks, &cfg.preds, &cfg.succs, &cfg.idom);
    let max_id = func.max_value_id() as usize;
    // Uses of each value, to make sure the header's compare feeds only its branch.
    let mut uses = vec![0u32; max_id + 1];
    for block in &func.blocks {
        for inst in &block.instructions {
            inst.for_each_used_value(|v| if let Some(u) = uses.get_mut(v as usize) { *u += 1 });
        }
        block.terminator.for_each_used_value(|v| if let Some(u) = uses.get_mut(v as usize) { *u += 1 });
    }
    for lp in &loops {
        if lp.body.len() == 2 {
            let h = lp.header;
            let Some(&b) = lp.body.iter().find(|&&x| x != h) else { continue };
            if cfg.preds.len(h) != 2 || cfg.preds.row(b) != [h as u32] {
                continue;
            }
            let Some(&p) = cfg.preds.row(h).iter().find(|&&x| x as usize != b) else { continue };
            let p = p as usize;
            let (hl, bl, pl) = (func.blocks[h].label, func.blocks[b].label, func.blocks[p].label);
            let Terminator::CondBranch { cond: Operand::Value(c), true_label, false_label } = func.blocks[h].terminator else { continue };
            let (stay_on_true, exit) = if true_label == bl { (true, false_label) } else if false_label == bl { (false, true_label) } else { continue };
            if exit == hl || !matches!(func.blocks[b].terminator, Terminator::Branch(t) if t == hl) {
                continue;
            }
            // The header: phis, then pure instructions ending in the compare,
            // whose values are used only in the loop.
            let hinsts = &func.blocks[h].instructions;
            let nphis = hinsts.iter().take_while(|i| matches!(i, Instruction::Phi { .. })).count();
            let (phis, hpure) = hinsts.split_at(nphis);
            if uses.get(c.0 as usize) != Some(&1) || !hpure.iter().all(pure)
                || !hpure.iter().any(|i| i.dest() == Some(c))
                || hpure.iter().filter_map(|i| i.dest()).any(|d| used_outside(func, h, b, d))
            {
                continue;
            }
            // Each phi: (dest, type, value from before the loop, value from the body).
            let mut carried: Vec<(Value, Operand, Operand)> = Vec::new();
            let mut known: FxHashMap<u32, i64> = FxHashMap::default();
            for inst in phis {
                let Instruction::Phi { dest, incoming, ty } = inst else { continue };
                let from = |l| incoming.iter().find(|(_, x)| *x == l).map(|(o, _)| *o);
                match (incoming.len(), from(pl), from(bl)) {
                    (2, Some(init), Some(next)) => {
                        if let Some(k) = konst(&init) {
                            known.insert(dest.0, wrap(k, *ty));
                        }
                        carried.push((*dest, init, next));
                    }
                    _ => break,
                }
            }
            if carried.len() != phis.len() {
                continue;
            }
            let binsts = &func.blocks[b].instructions;
            if binsts.is_empty() || !binsts.iter().all(copyable) {
                continue;
            }
            // Run the loop on the values known from constants: the branch must
            // be decided at every check.
            let phi_ty: FxHashMap<u32, IrType> = phis.iter().filter_map(|i| match i {
                Instruction::Phi { dest, ty, .. } => Some((dest.0, *ty)),
                _ => None,
            }).collect();
            let mut trips = 0u64;
            let decided = loop {
                evaluate(hpure, &mut known);
                let Some(&cv) = known.get(&c.0) else { break false };
                if (cv != 0) != stay_on_true {
                    break true;
                }
                trips += 1;
                if trips > MAX_TRIPS {
                    break false;
                }
                evaluate(binsts, &mut known);
                let next: FxHashMap<u32, i64> = carried.iter().filter_map(|(d, _, n)| {
                    let k = match n {
                        Operand::Const(c) => c.to_i64_exact(),
                        Operand::Value(v) => known.get(&v.0).copied(),
                    }?;
                    Some((d.0, wrap(k, phi_ty[&d.0])))
                }).collect();
                known = next;
            };
            let size = hpure.iter().chain(binsts).filter(|i| !matches!(i,
                Instruction::Copy { .. } | Instruction::Cast { .. } | Instruction::GlobalAddr { .. })).count();
            if !decided || trips == 0 || size * trips as usize > MAX_UNROLLED {
                continue;
            }
            unroll(func, h, b, exit, &carried, trips as usize);
            return true;
        }

        // Small multi-block constant-trip loops (up to MAX_MULTI_TRIPS, e.g.
        // `for (k = 0; k < 2; k++)` around an inner search loop): single header
        // exit, single unconditional latch, copyable instructions, no external
        // uses of body-defined values except through header phis.
        if lp.body.len() > 2 && lp.body.len() <= MAX_MULTI_BLOCKS {
            let h = lp.header;
            if cfg.preds.len(h) != 2 {
                continue;
            }
            let preds_h = cfg.preds.row(h);
            let (p, latch) = match (lp.body.contains(&(preds_h[0] as usize)), lp.body.contains(&(preds_h[1] as usize))) {
                (false, true) => (preds_h[0] as usize, preds_h[1] as usize),
                (true, false) => (preds_h[1] as usize, preds_h[0] as usize),
                _ => continue,
            };
            if latch == h {
                continue;
            }
            let (hl, ll, pl) = (func.blocks[h].label, func.blocks[latch].label, func.blocks[p].label);
            if !matches!(func.blocks[latch].terminator, Terminator::Branch(t) if t == hl) {
                continue;
            }
            let Terminator::CondBranch { cond: Operand::Value(c), true_label, false_label } = func.blocks[h].terminator else { continue };
            let label_to_idx: FxHashMap<BlockId, usize> =
                func.blocks.iter().enumerate().map(|(i, b)| (b.label, i)).collect();
            let (Some(&ti), Some(&fi)) = (label_to_idx.get(&true_label), label_to_idx.get(&false_label)) else { continue };
            let (stay_on_true, entry_b, exit) = match (lp.body.contains(&ti) && ti != h, lp.body.contains(&fi) && fi != h) {
                (true, false) => (true, ti, false_label),
                (false, true) => (false, fi, true_label),
                _ => continue,
            };
            if exit == hl {
                continue;
            }
            let body_set: FxHashSet<usize> = lp.body.iter().copied().collect();
            let body_labels: FxHashSet<BlockId> = body_set.iter().map(|&i| func.blocks[i].label).collect();
            let mut body_blocks: Vec<usize> = body_set.iter().copied().filter(|&i| i != h).collect();
            body_blocks.sort_unstable();
            // Every non-header block must stay strictly inside the loop (no
            // side entries, no early exits, copyable/phi instructions only,
            // and no values used outside the loop).
            let region_ok = body_blocks.iter().all(|&k| {
                let blk = &func.blocks[k];
                cfg.preds.row(k).iter().all(|&pr| body_set.contains(&(pr as usize)))
                    && cfg.succs.row(k).iter().all(|&sc| body_set.contains(&(sc as usize)))
                    && matches!(blk.terminator, Terminator::Branch(_) | Terminator::CondBranch { .. } | Terminator::Switch { .. })
                    && blk.instructions.iter().all(|inst| match inst {
                        Instruction::Phi { incoming, .. } => incoming.iter().all(|(_, l)| body_labels.contains(l)),
                        other => copyable(other),
                    })
                    && blk.instructions.iter().filter_map(|i| i.dest()).all(|d| !used_outside_set(func, &body_set, d))
            });
            if !region_ok {
                continue;
            }
            let hinsts = &func.blocks[h].instructions;
            let nphis = hinsts.iter().take_while(|i| matches!(i, Instruction::Phi { .. })).count();
            let (phis, hpure) = hinsts.split_at(nphis);
            if uses.get(c.0 as usize) != Some(&1) || !hpure.iter().all(pure)
                || !hpure.iter().any(|i| i.dest() == Some(c))
                || hpure.iter().filter_map(|i| i.dest()).any(|d| used_outside_set(func, &body_set, d))
            {
                continue;
            }
            let mut carried: Vec<(Value, Operand, Operand)> = Vec::new();
            let mut known: FxHashMap<u32, i64> = FxHashMap::default();
            for inst in phis {
                let Instruction::Phi { dest, incoming, ty } = inst else { continue };
                let from = |l| incoming.iter().find(|(_, x)| *x == l).map(|(o, _)| *o);
                match (incoming.len(), from(pl), from(ll)) {
                    (2, Some(init), Some(next)) => {
                        if let Some(k) = konst(&init) {
                            known.insert(dest.0, wrap(k, *ty));
                        }
                        carried.push((*dest, init, next));
                    }
                    _ => break,
                }
            }
            if carried.len() != phis.len() {
                continue;
            }
            let phi_ty: FxHashMap<u32, IrType> = phis.iter().filter_map(|i| match i {
                Instruction::Phi { dest, ty, .. } => Some((dest.0, *ty)),
                _ => None,
            }).collect();
            let entry_once = cfg.preds.row(entry_b) == [h as u32];
            let latch_insts: Vec<Instruction> = func.blocks[latch]
                .instructions
                .iter()
                .filter(|i| !matches!(i, Instruction::Phi { .. }))
                .cloned()
                .collect();
            let entry_insts: Vec<Instruction> = if entry_once && entry_b != latch {
                func.blocks[entry_b]
                    .instructions
                    .iter()
                    .filter(|i| !matches!(i, Instruction::Phi { .. }))
                    .cloned()
                    .collect()
            } else {
                Vec::new()
            };
            let mut trips = 0u64;
            let decided = loop {
                evaluate(hpure, &mut known);
                let Some(&cv) = known.get(&c.0) else { break false };
                if (cv != 0) != stay_on_true {
                    break true;
                }
                trips += 1;
                if trips > MAX_MULTI_TRIPS {
                    break false;
                }
                if !entry_insts.is_empty() {
                    evaluate(&entry_insts, &mut known);
                }
                evaluate(&latch_insts, &mut known);
                let next: FxHashMap<u32, i64> = carried.iter().filter_map(|(d, _, n)| {
                    let k = match n {
                        Operand::Const(c) => c.to_i64_exact(),
                        Operand::Value(v) => known.get(&v.0).copied(),
                    }?;
                    Some((d.0, wrap(k, phi_ty[&d.0])))
                }).collect();
                known = next;
            };
            let size: usize = hpure.iter()
                .chain(body_blocks.iter().flat_map(|&k| func.blocks[k].instructions.iter()))
                .filter(|i| !matches!(i,
                    Instruction::Copy { .. } | Instruction::Cast { .. } | Instruction::GlobalAddr { .. } | Instruction::Phi { .. }))
                .count();
            if !decided || trips == 0 || size * trips as usize > MAX_UNROLLED {
                continue;
            }
            unroll_multi(func, h, entry_b, latch, &body_blocks, exit, &carried, trips as usize, next_block_id);
            return true;
        }
    }
    false
}

fn unroll(func: &mut IrFunction, h: usize, b: usize, exit: BlockId, carried: &[(Value, Operand, Operand)], trips: usize) {
    let mut next_id = func.next_value_id.max(func.max_value_id() + 1);
    // Maps are indexed by the values the loop had, all below next_id.
    let map_size = next_id as usize + 1;
    let mut fresh = || {
        next_id += 1;
        Value(next_id - 1)
    };
    let hl = func.blocks[h].label;
    let bl = func.blocks[b].label;
    // Each copy runs the header's instructions after its phis, then the body.
    let nphis = func.blocks[h].instructions.iter().take_while(|i| matches!(i, Instruction::Phi { .. })).count();
    let hspans_all = std::mem::take(&mut func.blocks[h].source_spans);
    let mut body: Vec<Instruction> = func.blocks[h].instructions.split_off(nphis);
    let hparallel = hspans_all.len() == nphis + body.len();
    let mut body_spans: Vec<Span> = if hparallel { hspans_all[nphis..].to_vec() } else { Vec::new() };
    let bspans = std::mem::take(&mut func.blocks[b].source_spans);
    let binsts = std::mem::take(&mut func.blocks[b].instructions);
    let parallel = hparallel && bspans.len() == binsts.len();
    body_spans.extend(bspans.iter().copied());
    body.extend(binsts);
    if !parallel {
        body_spans.clear();
    }
    let span = body_spans.first().copied().unwrap_or(Span::new(0, 0, 0));
    // The value an operand of the previous copy has, through `map`.
    let through = |op: &Operand, map: &[Option<Operand>]| match op {
        Operand::Value(v) => map.get(v.0 as usize).copied().flatten().unwrap_or(*op),
        Operand::Const(_) => *op,
    };
    let mut insts: Vec<Instruction> = Vec::with_capacity(body.len() * trips + carried.len() * trips);
    let mut spans: Vec<Span> = Vec::new();
    let mut prev: Vec<Option<Operand>> = vec![None; map_size];
    for i in 0..trips {
        let mut map: Vec<Option<Operand>> = vec![None; map_size];
        if i > 0 {
            // The phis' values in this copy: what the previous copy gave them.
            for (d, _, next) in carried {
                let v = fresh();
                insts.push(Instruction::Copy { dest: v, src: through(next, &prev) });
                spans.push(span);
                map[d.0 as usize] = Some(Operand::Value(v));
            }
        }
        for (j, inst) in body.iter().enumerate() {
            let mut inst = inst.clone();
            if i > 0 {
                replace_operands_in_instruction(&mut inst, &map);
                if let Some(d) = inst.dest() {
                    let v = fresh();
                    set_dest(&mut inst, v);
                    map[d.0 as usize] = Some(Operand::Value(v));
                }
            }
            insts.push(inst);
            spans.push(if parallel { body_spans[j] } else { span });
        }
        prev = map;
    }
    // The phis' values after the loop.
    let mut after: Vec<Option<Operand>> = vec![None; map_size];
    for (d, _, next) in carried {
        let v = fresh();
        insts.push(Instruction::Copy { dest: v, src: through(next, &prev) });
        spans.push(span);
        after[d.0 as usize] = Some(Operand::Value(v));
    }
    let keep_spans = parallel;
    func.blocks[b].instructions = insts;
    func.blocks[b].source_spans = if keep_spans { spans } else { Vec::new() };
    func.blocks[b].terminator = Terminator::Branch(exit);
    // The header sets the phis to their values before the loop.
    let hspans = !hspans_all.is_empty();
    let hspan = hspans_all.first().copied().unwrap_or(span);
    func.blocks[h].instructions = carried.iter().map(|(d, init, _)| Instruction::Copy { dest: *d, src: *init }).collect();
    func.blocks[h].source_spans = if hspans { vec![hspan; carried.len()] } else { Vec::new() };
    func.blocks[h].terminator = Terminator::Branch(bl);
    // Everything after the loop reads the values after the last copy, and
    // the exit's phis come from the body now.
    for (k, block) in func.blocks.iter_mut().enumerate() {
        if k == h || k == b {
            continue;
        }
        for inst in &mut block.instructions {
            if let Instruction::Phi { incoming, .. } = inst {
                for (_, l) in incoming.iter_mut() {
                    if *l == hl && block.label == exit {
                        *l = bl;
                    }
                }
            }
            replace_operands_in_instruction(inst, &after);
        }
        replace_operands_in_terminator(&mut block.terminator, &after);
    }
    func.next_value_id = next_id;
}

/// Unroll a multi-block constant-trip loop by keeping iteration 0's body blocks
/// in-place and cloning `body_blocks` for iterations `1..trips`, chaining each
/// latch into the next copy's entry block and routing the final latch to `exit`.
#[allow(clippy::too_many_arguments)]
fn unroll_multi(
    func: &mut IrFunction,
    h: usize,
    entry_b: usize,
    latch: usize,
    body_blocks: &[usize],
    exit: BlockId,
    carried: &[(Value, Operand, Operand)],
    trips: usize,
    next_block_id: &mut u32,
) {
    let mut next_id = func.next_value_id.max(func.max_value_id() + 1);
    let map_size = next_id as usize + 1;
    let mut fresh = || {
        next_id += 1;
        Value(next_id - 1)
    };
    let mut fresh_block = || {
        let id = BlockId(*next_block_id);
        *next_block_id += 1;
        id
    };

    let hl = func.blocks[h].label;
    let entry_label = func.blocks[entry_b].label;

    let nphis = func.blocks[h].instructions.iter().take_while(|i| matches!(i, Instruction::Phi { .. })).count();
    let hspans_all = std::mem::take(&mut func.blocks[h].source_spans);
    let hpure: Vec<Instruction> = func.blocks[h].instructions.split_off(nphis);
    let hparallel = hspans_all.len() == nphis + hpure.len();
    let hpure_spans: Vec<Span> = if hparallel { hspans_all[nphis..].to_vec() } else { Vec::new() };
    let default_span = hspans_all.first().copied().unwrap_or(Span::new(0, 0, 0));

    // Snapshot original body blocks before mutating latch for copy 0 -> copy 1.
    let orig_blocks: Vec<BasicBlock> = body_blocks.iter().map(|&k| func.blocks[k].clone()).collect();
    let latch_pos = body_blocks.iter().position(|&k| k == latch).unwrap();

    // Rewrite header for iteration 0: initialize carried phis, keep hpure, branch to entry_b.
    let mut h_insts: Vec<Instruction> = carried
        .iter()
        .map(|(d, init, _)| Instruction::Copy { dest: *d, src: *init })
        .collect();
    let mut h_spans: Vec<Span> = if hparallel { vec![default_span; carried.len()] } else { Vec::new() };
    h_insts.extend(hpure.iter().cloned());
    if hparallel {
        h_spans.extend(hpure_spans.iter().copied());
    }
    func.blocks[h].instructions = h_insts;
    func.blocks[h].source_spans = h_spans;
    func.blocks[h].terminator = Terminator::Branch(entry_label);

    let through = |op: &Operand, map: &[Option<Operand>]| match op {
        Operand::Value(v) => map.get(v.0 as usize).copied().flatten().unwrap_or(*op),
        Operand::Const(_) => *op,
    };

    let mut prev_val_map: Vec<Option<Operand>> = vec![None; map_size];
    let mut prev_latch_idx: usize = latch;
    let mut all_loop_indices: FxHashSet<usize> = body_blocks.iter().copied().collect();
    all_loop_indices.insert(h);

    for _copy in 1..trips {
        let prev_latch_label = func.blocks[prev_latch_idx].label;
        let mut label_map: FxHashMap<BlockId, BlockId> = FxHashMap::default();
        label_map.insert(hl, prev_latch_label);
        let new_labels: Vec<BlockId> = orig_blocks
            .iter()
            .map(|blk| {
                let nl = fresh_block();
                label_map.insert(blk.label, nl);
                nl
            })
            .collect();

        // Pass 1: allocate fresh SSA values for carried phis, hpure, and all
        // defs across all body blocks (required for inner-loop phi backedges).
        let mut val_map: Vec<Option<Operand>> = vec![None; map_size];
        let mut step_insts: Vec<Instruction> = Vec::with_capacity(carried.len() + hpure.len());
        let mut step_spans: Vec<Span> = Vec::new();
        for (d, _, next) in carried {
            let v = fresh();
            step_insts.push(Instruction::Copy { dest: v, src: through(next, &prev_val_map) });
            step_spans.push(default_span);
            val_map[d.0 as usize] = Some(Operand::Value(v));
        }
        for (j, inst) in hpure.iter().enumerate() {
            let mut cloned = inst.clone();
            replace_operands_in_instruction(&mut cloned, &val_map);
            if let Some(d) = cloned.dest() {
                let v = fresh();
                set_dest(&mut cloned, v);
                val_map[d.0 as usize] = Some(Operand::Value(v));
            }
            step_insts.push(cloned);
            step_spans.push(if hparallel { hpure_spans[j] } else { default_span });
        }
        for blk in &orig_blocks {
            for inst in &blk.instructions {
                if let Some(d) = inst.dest() {
                    let v = fresh();
                    val_map[d.0 as usize] = Some(Operand::Value(v));
                }
            }
        }

        // Append copy's header step to previous latch and redirect it to copy's entry.
        let new_entry_label = label_map[&entry_label];
        {
            let pl_blk = &mut func.blocks[prev_latch_idx];
            let keep_pl_spans = pl_blk.source_spans.len() == pl_blk.instructions.len() && !pl_blk.source_spans.is_empty();
            pl_blk.instructions.extend(step_insts);
            if keep_pl_spans {
                pl_blk.source_spans.extend(step_spans);
            } else {
                pl_blk.source_spans.clear();
            }
            pl_blk.terminator = Terminator::Branch(new_entry_label);
        }

        // Pass 2: clone every body block with remapped values and labels.
        let base_idx = func.blocks.len();
        for (bi, orig) in orig_blocks.iter().enumerate() {
            let mut new_insts = Vec::with_capacity(orig.instructions.len());
            for inst in &orig.instructions {
                let mut cloned = inst.clone();
                if let Instruction::Phi { incoming, .. } = &mut cloned {
                    for (_, l) in incoming.iter_mut() {
                        if let Some(&nl) = label_map.get(l) {
                            *l = nl;
                        }
                    }
                }
                replace_operands_in_instruction(&mut cloned, &val_map);
                if let Some(d) = inst.dest() {
                    if let Some(Operand::Value(nv)) = val_map[d.0 as usize] {
                        set_dest(&mut cloned, nv);
                    }
                }
                new_insts.push(cloned);
            }
            let mut new_term = orig.terminator.clone();
            replace_operands_in_terminator(&mut new_term, &val_map);
            remap_term_labels(&mut new_term, &label_map);
            let new_spans = if orig.source_spans.len() == new_insts.len() {
                orig.source_spans.clone()
            } else {
                Vec::new()
            };
            func.blocks.push(BasicBlock {
                label: new_labels[bi],
                instructions: new_insts,
                terminator: new_term,
                source_spans: new_spans,
            });
            all_loop_indices.insert(base_idx + bi);
        }

        prev_latch_idx = base_idx + latch_pos;
        prev_val_map = val_map;
    }

    // Final latch computes post-loop phi values and branches to exit.
    let mut after: Vec<Option<Operand>> = vec![None; map_size];
    let final_latch_label = func.blocks[prev_latch_idx].label;
    {
        let fl_blk = &mut func.blocks[prev_latch_idx];
        let keep_fl_spans = fl_blk.source_spans.len() == fl_blk.instructions.len() && !fl_blk.source_spans.is_empty();
        for (d, _, next) in carried {
            let v = fresh();
            fl_blk.instructions.push(Instruction::Copy { dest: v, src: through(next, &prev_val_map) });
            if keep_fl_spans {
                fl_blk.source_spans.push(default_span);
            }
            after[d.0 as usize] = Some(Operand::Value(v));
        }
        fl_blk.terminator = Terminator::Branch(exit);
    }

    // Update outside uses of carried phis and exit phis coming from header.
    for (k, block) in func.blocks.iter_mut().enumerate() {
        if all_loop_indices.contains(&k) {
            continue;
        }
        for inst in &mut block.instructions {
            if let Instruction::Phi { incoming, .. } = inst {
                for (_, l) in incoming.iter_mut() {
                    if *l == hl && block.label == exit {
                        *l = final_latch_label;
                    }
                }
            }
            replace_operands_in_instruction(inst, &after);
        }
        replace_operands_in_terminator(&mut block.terminator, &after);
    }
    func.next_value_id = next_id;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::reexports::{BasicBlock, IrCmpOp, IrConst};

    fn v(n: u32) -> Operand {
        Operand::Value(Value(n))
    }

    /// entry -> h: k = phi [1, entry], [k1, b]; s = phi [0, entry], [s1, b];
    /// c = k < 4 -> b: t = shl s, 1; s1 = add t, k; k1 = add k, 1 -> h; exit: ret s.
    fn sum_loop() -> IrFunction {
        let mut func = IrFunction::new("t".to_string(), IrType::I32, vec![], false);
        let i32c = |k| Operand::Const(IrConst::I32(k));
        func.blocks = vec![
            BasicBlock { label: BlockId(0), instructions: vec![], terminator: Terminator::Branch(BlockId(1)), source_spans: Vec::new() },
            BasicBlock {
                label: BlockId(1),
                instructions: vec![
                    Instruction::Phi { dest: Value(1), ty: IrType::I32, incoming: vec![(i32c(1), BlockId(0)), (v(4), BlockId(2))] },
                    Instruction::Phi { dest: Value(2), ty: IrType::I32, incoming: vec![(i32c(0), BlockId(0)), (v(5), BlockId(2))] },
                    Instruction::Cmp { dest: Value(3), op: IrCmpOp::Slt, lhs: v(1), rhs: i32c(4), ty: IrType::I32 },
                ],
                terminator: Terminator::CondBranch { cond: v(3), true_label: BlockId(2), false_label: BlockId(3) },
                source_spans: Vec::new(),
            },
            BasicBlock {
                label: BlockId(2),
                instructions: vec![
                    Instruction::BinOp { dest: Value(6), op: IrBinOp::Shl, lhs: v(2), rhs: i32c(1), ty: IrType::I32 },
                    Instruction::BinOp { dest: Value(5), op: IrBinOp::Add, lhs: v(6), rhs: v(1), ty: IrType::I32 },
                    Instruction::BinOp { dest: Value(4), op: IrBinOp::Add, lhs: v(1), rhs: i32c(1), ty: IrType::I32 },
                ],
                terminator: Terminator::Branch(BlockId(1)),
                source_spans: Vec::new(),
            },
            BasicBlock { label: BlockId(3), instructions: vec![], terminator: Terminator::Return(Some(v(2))), source_spans: Vec::new() },
        ];
        func.next_value_id = 7;
        func
    }

    /// Runs the straight-line function, evaluating BinOps and Copies.
    fn run(func: &IrFunction) -> i64 {
        let mut vals = vec![0i64; func.next_value_id as usize + 1];
        let get = |vals: &[i64], o: &Operand| match o {
            Operand::Value(v) => vals[v.0 as usize],
            Operand::Const(c) => c.to_i64_exact().unwrap(),
        };
        let mut b = 0;
        loop {
            for inst in &func.blocks[b].instructions {
                match inst {
                    Instruction::Copy { dest, src } => vals[dest.0 as usize] = get(&vals, src),
                    Instruction::BinOp { dest, op, lhs, rhs, .. } => {
                        let (l, r) = (get(&vals, lhs), get(&vals, rhs));
                        vals[dest.0 as usize] = match op {
                            IrBinOp::Add => l + r,
                            IrBinOp::Shl => l << r,
                            _ => unreachable!(),
                        };
                    }
                    Instruction::Cmp { .. } => {}
                    _ => unreachable!("{:?}", inst),
                }
            }
            match &func.blocks[b].terminator {
                Terminator::Branch(l) => b = func.blocks.iter().position(|x| x.label == *l).unwrap(),
                Terminator::Return(Some(o)) => return get(&vals, o),
                t => unreachable!("{:?}", t),
            }
        }
    }

    #[test]
    fn constant_trip_loop_unrolled() {
        let mut func = sum_loop();
        assert_eq!(unroll_function(&mut func), 1);
        // k = 1, 2, 3: s = ((0*2+1)*2+2)*2+3 = 11.
        assert_eq!(run(&func), 11);
        assert!(matches!(func.blocks[1].terminator, Terminator::Branch(BlockId(2))));
        assert!(matches!(func.blocks[2].terminator, Terminator::Branch(BlockId(3))));
        assert_eq!(func.blocks[2].instructions.iter().filter(|i| matches!(i, Instruction::BinOp { op: IrBinOp::Shl, .. })).count(), 3);
    }

    #[test]
    fn long_or_unknown_loops_left_alone() {
        let mut func = sum_loop();
        if let Instruction::Cmp { rhs, .. } = &mut func.blocks[1].instructions[2] {
            *rhs = Operand::Const(IrConst::I32(100));
        }
        assert_eq!(unroll_function(&mut func), 0);
        let mut func = sum_loop();
        if let Instruction::Cmp { rhs, .. } = &mut func.blocks[1].instructions[2] {
            *rhs = v(2);
        }
        assert_eq!(unroll_function(&mut func), 0);
    }

    #[test]
    fn multi_block_loop_unrolled_with_module_labels() {
        // Outer loop k=0..2 with a 2-block body (entry_b -> latch -> h),
        // verifying cloning uses the caller-supplied module-wide next_block_id.
        let mut func = IrFunction::new("m".to_string(), IrType::I32, vec![], false);
        let i32c = |k| Operand::Const(IrConst::I32(k));
        func.blocks = vec![
            BasicBlock { label: BlockId(0), instructions: vec![], terminator: Terminator::Branch(BlockId(1)), source_spans: Vec::new() },
            BasicBlock {
                label: BlockId(1),
                instructions: vec![
                    Instruction::Phi { dest: Value(1), ty: IrType::I32, incoming: vec![(i32c(0), BlockId(0)), (v(6), BlockId(3))] },
                    Instruction::Phi { dest: Value(2), ty: IrType::I32, incoming: vec![(i32c(1), BlockId(0)), (v(5), BlockId(3))] },
                    Instruction::Cmp { dest: Value(3), op: IrCmpOp::Slt, lhs: v(1), rhs: i32c(2), ty: IrType::I32 },
                ],
                terminator: Terminator::CondBranch { cond: v(3), true_label: BlockId(2), false_label: BlockId(4) },
                source_spans: Vec::new(),
            },
            BasicBlock {
                label: BlockId(2),
                instructions: vec![
                    Instruction::BinOp { dest: Value(4), op: IrBinOp::Shl, lhs: v(2), rhs: i32c(1), ty: IrType::I32 },
                ],
                terminator: Terminator::Branch(BlockId(3)),
                source_spans: Vec::new(),
            },
            BasicBlock {
                label: BlockId(3),
                instructions: vec![
                    Instruction::BinOp { dest: Value(5), op: IrBinOp::Add, lhs: v(4), rhs: v(1), ty: IrType::I32 },
                    Instruction::BinOp { dest: Value(6), op: IrBinOp::Add, lhs: v(1), rhs: i32c(1), ty: IrType::I32 },
                ],
                terminator: Terminator::Branch(BlockId(1)),
                source_spans: Vec::new(),
            },
            BasicBlock { label: BlockId(4), instructions: vec![], terminator: Terminator::Return(Some(v(2))), source_spans: Vec::new() },
        ];
        func.next_value_id = 7;
        let mut next_lbl = 100u32;
        assert_eq!(unroll_function_with_labels(&mut func, &mut next_lbl), 1);
        assert_eq!(next_lbl, 102);
        // k=0: s = 1*2+0 = 2; k=1: s = 2*2+1 = 5.
        assert_eq!(run(&func), 5);
    }
}
