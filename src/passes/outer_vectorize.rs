//! Vectorize an outer counted loop across a counted inner float loop: four
//! outer iterations at a time, one per lane (AArch64 NEON, f32 lanes).
//!
//!   for (i = i0; i < n; i++) {            ho: %i = phi; condbr (i < n), p, exit
//!       pre:  addresses, loads              p: ...; br hi
//!       for (w = w0; w < nw; w++)          hi: %w, sums, pointers = phi; condbr (w < nw), bi, q
//!           sums += terms                  bi: ...; br hi
//!       post: float math, f32 stores        q: ...; %i1 = add %i, 1; br ho
//!   }
//!
//! Every value of the loop is the same in all four iterations (it does not
//! depend on `i`: kept scalar, computed once for the four lanes and broadcast
//! where a lane operation takes it), an integer or address that depends on
//! `i` (recomputed per lane by the loop's own instructions, with `i + k` for
//! the counter), or a float that depends on `i` (a 16-byte vector, one lane
//! per iteration). Each lane does exactly the scalar loop's operations in the
//! scalar loop's order, fused multiply-adds included, so the results are the
//! same bit for bit.
//!
//! * A float load of the pre block whose address steps 4 bytes per `i` is one
//!   16-byte copy; any other one is a gather from the four lane addresses.
//! * A sum of the inner loop that differs per lane lives in a 16-byte alloca
//!   of the entry block, set before the inner loop (copy or broadcast) and
//!   updated in place by each `add`, `sub` or `fma` of its chain.
//! * A float load of the inner loop whose address differs per lane reads
//!   through four pointers stepped once per `w`; two such loads 4 bytes apart
//!   are one `VecGatherPair4`, a lone one a `VecGather4`.
//! * The stores of the post block are done lane by lane, each lane's in the
//!   block's order: the order the scalar loop stores in.
//!
//! The loop may already be strength-reduced: the outer header may also hold
//! pointers stepped by a constant (a pointer phi of the vector loop steps
//! four times as far, and lane `k` reads it `k` steps on), the inner counter
//! may step by a power of two (a byte offset, its bound scaled alike), and an
//! address may be an I64 `add` of a pointer and an integer as well as a GEP.
//!
//! The vector loop reads memory earlier than the scalar loop does (four
//! iterations' loads before the first one's stores), and reads the loads that
//! do not depend on `i` once. That is the same only when no store of the loop
//! writes a byte the loop reads, which is checked before the vector loop is
//! entered: every address is affine in `i` (and in `w`), so it is evaluated
//! at `i0` and at `n - 1`, in 64-bit arithmetic with every 32-bit step
//! checked to fit, and the byte range between is compared with the range of
//! each group of stores. If a range overlaps, an address steps backwards,
//! anything overflows, or there are fewer than four iterations or no inner
//! iteration, the scalar loop runs as before. It also runs the 0-3 iterations
//! the vector loop leaves.

use crate::common::fx_hash::{FxHashMap, FxHashSet};
use crate::common::types::{AddressSpace, AliasClass, IrType};
use crate::ir::analysis;
use crate::ir::reexports::{
    BasicBlock, BlockId, Instruction, IntrinsicOp, IrBinOp, IrCmpOp, IrConst, IrFunction, IrModule, IrUnaryOp,
    Operand, Terminator, Value, VecElem, VecOpKind,
};
use super::loop_analysis;

/// Lanes of a 16-byte vector of floats.
const LANES: usize = 4;
/// The largest step (bytes per iteration) and linear coefficient taken.
const MAX_STRIDE: i64 = 1 << 16;
/// The largest inner bound taken (checked at run time): with it, every
/// 32-bit value of the inner loop that lin_of takes cannot wrap.
const MAX_INNER_BOUND: i64 = 1 << 24;
/// The most bits an address offset that depends on `i` may need, so that the
/// difference of two of them is exact in 64 bits.
const MAX_BITS: u32 = 60;

pub(crate) fn vectorize_module(module: &mut IrModule) -> usize {
    let mut next_label = module.functions.iter().flat_map(|f| &f.blocks).map(|b| b.label.0 + 1).max().unwrap_or(0);
    module.functions.iter_mut()
        .filter(|f| !f.is_declaration && f.blocks.len() > 5)
        .map(|f| {
            let count = vectorize_function(f, &mut next_label);
            if count > 0 {
                // Lane copies of the counters' own steps, which nothing reads.
                super::dce::eliminate_dead_code(f);
            }
            count
        })
        .sum()
}

fn vectorize_function(func: &mut IrFunction, next_label: &mut u32) -> usize {
    let mut count = 0;
    // Headers of loops rewritten, and every block made: never again.
    let mut done: FxHashSet<u32> = FxHashSet::default();
    loop {
        let cfg = analysis::CfgAnalysis::build(func);
        let loops = loop_analysis::find_natural_loops(cfg.num_blocks, &cfg.preds, &cfg.succs, &cfg.idom);
        let mut loops = loop_analysis::merge_loops_by_header(loops);
        loops.sort_by_key(|l| l.header);
        let plan = loops.into_iter().find_map(|lp| {
            if lp.body.len() != 5 || done.contains(&func.blocks[lp.header].label.0) {
                return None;
            }
            let pre = loop_analysis::find_preheader(lp.header, &lp.body, &cfg.preds)?;
            analyze(func, &cfg, lp.header, &lp.body, pre)
        });
        let Some(plan) = plan else { return count };
        done.insert(func.blocks[plan.ho].label.0);
        let first_new = *next_label;
        rewrite(func, &plan, next_label);
        for l in first_new..*next_label {
            done.insert(l);
        }
        count += 1;
    }
}

fn k64(n: i64) -> Operand {
    Operand::Const(IrConst::I64(n))
}

/// What a value of the loop is across the four lanes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cls {
    /// The same in every lane: a scalar.
    Inv,
    /// An integer or address that depends on the outer counter.
    VarInt,
    /// A float that differs per lane: a vector.
    VarF,
}

/// An integer or address affine in the outer counter.
#[derive(Clone, Copy, Debug)]
struct Aff {
    /// Its step per outer iteration, when a constant.
    stride: Option<i64>,
    /// Its magnitude (an address: its offset's) is below 2^bits.
    bits: u32,
}

/// A linear form: sum of coef * atom, plus a constant.
#[derive(Clone, PartialEq, Eq, Debug)]
struct Lin {
    terms: Vec<(u32, i64)>,
    k: i64,
}

impl Lin {
    fn atom(v: u32) -> Lin {
        Lin { terms: vec![(v, 1)], k: 0 }
    }
    fn konst(k: i64) -> Lin {
        Lin { terms: Vec::new(), k }
    }
    fn add(mut self, other: &Lin, sign: i64) -> Option<Lin> {
        for &(v, c) in &other.terms {
            let c = c.checked_mul(sign)?;
            match self.terms.iter_mut().find(|t| t.0 == v) {
                Some(t) => t.1 = t.1.checked_add(c)?,
                None => self.terms.push((v, c)),
            }
        }
        self.terms.retain(|t| t.1 != 0);
        self.terms.sort_unstable();
        self.k = self.k.checked_add(other.k.checked_mul(sign)?)?;
        Some(self)
    }
    fn scale(mut self, m: i64) -> Option<Lin> {
        for t in &mut self.terms {
            t.1 = t.1.checked_mul(m)?;
        }
        self.terms.retain(|t| t.1 != 0);
        self.k = self.k.checked_mul(m)?;
        Some(self)
    }
}

/// A pointer phi of the inner or outer header stepped by a constant.
struct Stepped {
    phi: Value,
    init: Value,
    step: i64,
}

/// A float load of the inner body: its address is `terms + k`.
struct FLoad {
    at: usize,
    terms: Vec<(u32, i64)>,
    k: i64,
    /// Bytes its address steps per inner iteration.
    stride: i64,
    /// Whether the address differs per lane.
    var: bool,
}

/// A sum of the inner loop that differs per lane.
struct Acc {
    phi: Value,
    init: Operand,
}

struct Plan {
    pre: usize,
    ho: usize,
    p: usize,
    hi: usize,
    bi: usize,
    q: usize,
    counter: Value,
    counter_init: Operand,
    bound: Operand,
    /// Pointer phis of the outer header, each stepping forward by a
    /// constant per outer iteration.
    outer_ptrs: Vec<Stepped>,
    wcounter: Value,
    w0: i64,
    /// The inner counter's step, a power of two (more than 1 once lftr has
    /// made it a byte offset).
    wstep: i64,
    wbound: Operand,
    cls: FxHashMap<u32, Cls>,
    aff: FxHashMap<u32, Aff>,
    types: FxHashMap<u32, IrType>,
    /// Values that do not depend on `i`, computed once before the loop.
    hoist: FxHashSet<u32>,
    stepped: Vec<Stepped>,
    loads: Vec<FLoad>,
    accs: Vec<Acc>,
    /// Inner body index of each update of a sum -> the sum.
    chain_at: FxHashMap<usize, usize>,
    /// Uses of each value in the loop.
    uses: FxHashMap<u32, usize>,
}

fn value_types(func: &IrFunction) -> FxHashMap<u32, IrType> {
    let mut types: FxHashMap<u32, IrType> = FxHashMap::default();
    for inst in func.blocks.iter().flat_map(|b| &b.instructions) {
        if let (Some(d), Some(t)) = (inst.dest(), inst.result_type()) {
            types.insert(d.0, t);
        }
    }
    // Copies, and addresses made by integer arithmetic: `add I64 p, off`
    // with one operand an address is the address `gep p, off`; one of two
    // addresses (perhaps found in a later round) is an integer. Run until
    // nothing changes: without phis the definitions followed are acyclic,
    // and each round settles at least one more block of a chain down the
    // dominator tree, so the bound is only for IR that is not SSA.
    for _ in 0..func.blocks.len() + 2 {
        let mut changed = false;
        for inst in func.blocks.iter().flat_map(|b| &b.instructions) {
            let (dest, t) = match inst {
                Instruction::Copy { dest, src: Operand::Value(s) } => (dest, types.get(&s.0).copied()),
                Instruction::BinOp { dest, op: IrBinOp::Add, lhs, rhs, ty: IrType::I64 } => {
                    let one = is_ptr(lhs, &types) != is_ptr(rhs, &types);
                    (dest, Some(if one { IrType::Ptr } else { IrType::I64 }))
                }
                _ => continue,
            };
            if let Some(t) = t.filter(|t| types.get(&dest.0) != Some(t)) {
                types.insert(dest.0, t);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    types
}

/// `inst` as an address plus a constant: (the address, the constant).
fn ptr_step(inst: &Instruction, types: &FxHashMap<u32, IrType>) -> Option<(Value, i64)> {
    match inst {
        Instruction::GetElementPtr { base, offset: Operand::Const(c), .. } => Some((*base, c.to_i64_exact()?)),
        Instruction::BinOp { op: IrBinOp::Add, lhs, rhs, ty: IrType::I64, .. } => match (lhs, rhs) {
            (Operand::Value(b), Operand::Const(c)) | (Operand::Const(c), Operand::Value(b))
                if types.get(&b.0) == Some(&IrType::Ptr) => Some((*b, c.to_i64_exact()?)),
            _ => None,
        },
        _ => None,
    }
}

/// Integer and address arithmetic that cannot trap.
fn int_inst(inst: &Instruction) -> bool {
    match inst {
        Instruction::BinOp { op, ty: IrType::I32 | IrType::I64, .. } => matches!(op,
            IrBinOp::Add | IrBinOp::Sub | IrBinOp::Mul | IrBinOp::Shl | IrBinOp::And | IrBinOp::Or | IrBinOp::Xor
            | IrBinOp::AShr | IrBinOp::LShr),
        Instruction::Cast { from_ty: IrType::I32, to_ty: IrType::I64, .. }
        | Instruction::Cast { from_ty: IrType::I64, to_ty: IrType::I32, .. }
        | Instruction::GetElementPtr { .. } => true,
        _ => false,
    }
}

/// Float operations with a lane form.
fn float_inst(inst: &Instruction) -> bool {
    match inst {
        Instruction::BinOp { op, ty: IrType::F32, .. } =>
            matches!(op, IrBinOp::Add | IrBinOp::Sub | IrBinOp::Mul | IrBinOp::SDiv),
        Instruction::UnaryOp { op: IrUnaryOp::Neg, ty: IrType::F32, .. } => true,
        Instruction::Intrinsic { dest: Some(_), op: IntrinsicOp::Fma { f64: false, .. }, args, .. } => args.len() == 3,
        Instruction::Intrinsic { dest: Some(_), op: IntrinsicOp::SqrtF32, args, .. } => args.len() == 1,
        _ => false,
    }
}

fn op_cls(cls: &FxHashMap<u32, Cls>, op: &Operand) -> Cls {
    match op {
        Operand::Value(v) => cls.get(&v.0).copied().unwrap_or(Cls::Inv),
        Operand::Const(_) => Cls::Inv,
    }
}

/// The affine form of an operand of an instruction that depends on `i`.
fn operand_aff(op: &Operand, cls: &FxHashMap<u32, Cls>, aff: &FxHashMap<u32, Aff>, types: &FxHashMap<u32, IrType>) -> Option<Aff> {
    match op {
        Operand::Const(c) => {
            let k = c.to_i64_exact()?;
            Some(Aff { stride: Some(0), bits: 64 - k.unsigned_abs().leading_zeros() })
        }
        Operand::Value(v) => match cls.get(&v.0) {
            Some(Cls::VarInt) => aff.get(&v.0).copied(),
            Some(Cls::VarF) => None,
            // The inner bound, known to be small (see analyze).
            _ if aff.contains_key(&v.0) => aff.get(&v.0).copied(),
            _ => match types.get(&v.0) {
                Some(IrType::I32) => Some(Aff { stride: Some(0), bits: 32 }),
                Some(IrType::I64) => Some(Aff { stride: Some(0), bits: 64 }),
                // A base address: its offset is zero.
                Some(IrType::Ptr) => Some(Aff { stride: Some(0), bits: 0 }),
                _ => None,
            },
        },
    }
}

fn is_ptr(op: &Operand, types: &FxHashMap<u32, IrType>) -> bool {
    matches!(op, Operand::Value(v) if types.get(&v.0) == Some(&IrType::Ptr))
}

/// The affine form of an integer instruction with an operand that depends on
/// `i`, or None when it is not affine in it (or might not be exact).
fn affine(inst: &Instruction, cls: &FxHashMap<u32, Cls>, aff: &FxHashMap<u32, Aff>, types: &FxHashMap<u32, IrType>) -> Option<Aff> {
    let sum = |a: Option<i64>, b: Option<i64>, sign: i64| -> Option<i64> {
        match (a, b) {
            (Some(x), Some(y)) => x.checked_add(y.checked_mul(sign)?),
            _ => None,
        }
    };
    let out = match inst {
        Instruction::BinOp { dest, op, lhs, rhs, ty } => {
            // Of an address, only a 64-bit `address + integer` (a GEP), and
            // only when the result is known as an address too: the bits
            // below are its offset's, which as an integer's would be wrong.
            let (lp, rp) = (is_ptr(lhs, types), is_ptr(rhs, types));
            if (lp || rp) && (lp == rp || *op != IrBinOp::Add || *ty != IrType::I64
                || types.get(&dest.0) != Some(&IrType::Ptr)) {
                return None;
            }
            let mut a = operand_aff(lhs, cls, aff, types)?;
            let mut b = operand_aff(rhs, cls, aff, types)?;
            if *ty == IrType::I32 {
                // Operands of a 32-bit operation are taken to 32 bits.
                a.bits = a.bits.min(32);
                b.bits = b.bits.min(32);
            }
            let (lv, rv) = (op_cls(cls, lhs) == Cls::VarInt, op_cls(cls, rhs) == Cls::VarInt);
            let (stride, bits) = match op {
                IrBinOp::Add => (sum(a.stride, b.stride, 1), a.bits.max(b.bits) + 1),
                IrBinOp::Sub => (sum(a.stride, b.stride, -1), a.bits.max(b.bits) + 1),
                IrBinOp::Mul => {
                    if lv && rv {
                        return None;
                    }
                    let (var, other) = if lv { (a, rhs) } else { (b, lhs) };
                    let by = match other {
                        Operand::Const(c) => c.to_i64_exact(),
                        Operand::Value(_) => None,
                    };
                    let stride = match (var.stride, by) {
                        (Some(0), _) => Some(0),
                        (Some(s), Some(c)) => s.checked_mul(c),
                        _ => None,
                    };
                    (stride, a.bits + b.bits)
                }
                IrBinOp::Shl => {
                    let Operand::Const(c) = rhs else { return None };
                    let c = c.to_i64_exact().filter(|c| (0..32).contains(c))?;
                    (a.stride.and_then(|s| s.checked_mul(1 << c)), a.bits + c as u32)
                }
                _ => return None,
            };
            Aff { stride, bits: if *ty == IrType::I32 { bits.min(32) } else { bits } }
        }
        Instruction::Cast { src, to_ty, .. } => {
            // (An address's bits are its offset's, not its own.)
            if is_ptr(src, types) {
                return None;
            }
            let a = operand_aff(src, cls, aff, types)?;
            Aff { stride: a.stride, bits: if *to_ty == IrType::I32 { a.bits.min(32) } else { a.bits } }
        }
        Instruction::GetElementPtr { base, offset, .. } => {
            if is_ptr(offset, types) {
                return None;
            }
            let a = operand_aff(&Operand::Value(*base), cls, aff, types)?;
            let b = operand_aff(offset, cls, aff, types)?;
            Aff { stride: sum(a.stride, b.stride, 1), bits: a.bits.max(b.bits) + 1 }
        }
        _ => return None,
    };
    (out.bits <= MAX_BITS).then_some(out)
}

/// Classify the pre block (`post` false) or the post block of the outer loop.
fn classify_outer(b: &BasicBlock, post: bool, loop_defs: &FxHashSet<u32>, cls: &mut FxHashMap<u32, Cls>,
                  aff: &mut FxHashMap<u32, Aff>, types: &FxHashMap<u32, IrType>) -> Option<()> {
    for inst in &b.instructions {
        let (mut any_int, mut any_f, mut unknown) = (false, false, false);
        inst.for_each_used_value(|v| match cls.get(&v) {
            Some(Cls::VarInt) => any_int = true,
            Some(Cls::VarF) => any_f = true,
            Some(Cls::Inv) => {}
            None => unknown |= loop_defs.contains(&v),
        });
        if unknown {
            return None;
        }
        if let Instruction::Store { val, ptr, ty: IrType::F32, seg_override: AddressSpace::Default, volatile: false, .. } = inst {
            if !post || cls.get(&ptr.0) != Some(&Cls::VarInt) || op_cls(cls, val) == Cls::VarInt {
                return None;
            }
            continue;
        }
        let d = inst.dest()?;
        let c = if int_inst(inst) {
            if any_f {
                return None;
            }
            if any_int {
                let a = affine(inst, cls, aff, types)?;
                aff.insert(d.0, a);
                Cls::VarInt
            } else {
                Cls::Inv
            }
        } else if let Instruction::Load { ptr, ty, seg_override: AddressSpace::Default, volatile: false, .. } = inst {
            if post {
                return None;
            }
            if cls.get(&ptr.0) == Some(&Cls::VarInt) {
                if *ty != IrType::F32 {
                    return None;
                }
                Cls::VarF
            } else {
                if !matches!(ty, IrType::F32 | IrType::I32 | IrType::I64 | IrType::Ptr) {
                    return None;
                }
                Cls::Inv
            }
        } else if float_inst(inst) {
            if any_int {
                return None;
            }
            if any_f { Cls::VarF } else { Cls::Inv }
        } else {
            return None;
        };
        cls.insert(d.0, c);
    }
    Some(())
}

/// Classify the inner body, given the classes of everything before it.
fn classify_inner(b: &BasicBlock, base: &FxHashMap<u32, Cls>, loop_defs: &FxHashSet<u32>) -> Option<FxHashMap<u32, Cls>> {
    let mut out: FxHashMap<u32, Cls> = FxHashMap::default();
    for inst in &b.instructions {
        let d = inst.dest()?;
        let (mut any_int, mut any_f, mut unknown) = (false, false, false);
        inst.for_each_used_value(|v| match out.get(&v).or_else(|| base.get(&v)) {
            Some(Cls::VarInt) => any_int = true,
            Some(Cls::VarF) => any_f = true,
            Some(Cls::Inv) => {}
            None => unknown |= loop_defs.contains(&v),
        });
        if unknown {
            return None;
        }
        let c = if int_inst(inst) {
            if any_f {
                return None;
            }
            if any_int { Cls::VarInt } else { Cls::Inv }
        } else if matches!(inst, Instruction::Load { ty: IrType::F32, seg_override: AddressSpace::Default, volatile: false, .. }) {
            if any_int { Cls::VarF } else { Cls::Inv }
        } else if float_inst(inst) {
            if any_int {
                return None;
            }
            if any_f { Cls::VarF } else { Cls::Inv }
        } else {
            return None;
        };
        out.insert(d.0, c);
    }
    Some(out)
}

/// The linear form of an integer or address of the inner body, over the
/// inner counter and values from outside the body. A 32-bit value is taken
/// only as a small multiple of the counter plus a small constant: with the
/// inner bound checked to be at most MAX_INNER_BOUND it cannot wrap.
fn lin_of(op: &Operand, b: &BasicBlock, defs: &FxHashMap<u32, usize>, counter: Value,
          memo: &mut FxHashMap<u32, Option<Lin>>, depth: u32) -> Option<Lin> {
    let v = match op {
        Operand::Const(c) => return Some(Lin::konst(c.to_i64_exact()?)),
        Operand::Value(v) => *v,
    };
    let Some(&at) = defs.get(&v.0) else { return Some(Lin::atom(v.0)) };
    if let Some(l) = memo.get(&v.0) {
        return l.clone();
    }
    if depth > 32 {
        return None;
    }
    let inst = &b.instructions[at];
    let l = match inst {
        Instruction::BinOp { op: bop @ (IrBinOp::Add | IrBinOp::Sub), lhs, rhs, ty: IrType::I32 | IrType::I64, .. } => {
            let l = lin_of(lhs, b, defs, counter, memo, depth + 1);
            let r = lin_of(rhs, b, defs, counter, memo, depth + 1);
            match (l, r) {
                (Some(l), Some(r)) => l.add(&r, if *bop == IrBinOp::Add { 1 } else { -1 }),
                _ => None,
            }
        }
        Instruction::BinOp { op: IrBinOp::Mul, lhs, rhs: Operand::Const(c), ty: IrType::I32 | IrType::I64, .. } => {
            let l = lin_of(lhs, b, defs, counter, memo, depth + 1);
            match (l, c.to_i64_exact()) {
                (Some(l), Some(m)) => l.scale(m),
                _ => None,
            }
        }
        Instruction::BinOp { op: IrBinOp::Mul, lhs: Operand::Const(c), rhs, ty: IrType::I32 | IrType::I64, .. } => {
            let r = lin_of(rhs, b, defs, counter, memo, depth + 1);
            match (r, c.to_i64_exact()) {
                (Some(r), Some(m)) => r.scale(m),
                _ => None,
            }
        }
        Instruction::BinOp { op: IrBinOp::Shl, lhs, rhs: Operand::Const(c), ty: IrType::I32 | IrType::I64, .. } => {
            let l = lin_of(lhs, b, defs, counter, memo, depth + 1);
            match (l, c.to_i64_exact().filter(|k| (0..32).contains(k))) {
                (Some(l), Some(k)) => l.scale(1 << k),
                _ => None,
            }
        }
        Instruction::Cast { src, from_ty: IrType::I64, to_ty: IrType::I32, .. }
        | Instruction::Cast { src, from_ty: IrType::I32, to_ty: IrType::I64, .. } => lin_of(src, b, defs, counter, memo, depth + 1),
        Instruction::GetElementPtr { base, offset, .. } => {
            let l = lin_of(&Operand::Value(*base), b, defs, counter, memo, depth + 1);
            let r = lin_of(offset, b, defs, counter, memo, depth + 1);
            match (l, r) {
                (Some(l), Some(r)) => l.add(&r, 1),
                _ => None,
            }
        }
        _ => None,
    };
    let narrow = matches!(inst, Instruction::BinOp { ty: IrType::I32, .. } | Instruction::Cast { to_ty: IrType::I32, .. });
    let l = l.filter(|l| !narrow || (l.k.unsigned_abs() < (1 << 24) && l.terms.iter().all(|&(t, c)| t == counter.0 && c.unsigned_abs() <= 64)));
    memo.insert(v.0, l.clone());
    l
}

/// `lin` with each atom that is a constant GEP (outside the loop) of another
/// value replaced by that value plus the offset.
fn flatten(mut lin: Lin, outside_geps: &FxHashMap<u32, (u32, i64)>) -> Lin {
    for _ in 0..8 {
        let Some(i) = lin.terms.iter().position(|(v, c)| *c == 1 && outside_geps.contains_key(v)) else { break };
        let (base, off) = outside_geps[&lin.terms[i].0];
        let Some(k) = lin.k.checked_add(off) else { break };
        let mut rest = lin.clone();
        rest.terms.remove(i);
        let Some(l) = rest.add(&Lin::atom(base), 1) else { break };
        lin = Lin { k, ..l };
    }
    lin
}

fn analyze(func: &IrFunction, cfg: &analysis::CfgAnalysis, ho: usize, body: &FxHashSet<usize>, pre: usize) -> Option<Plan> {
    let index_of = |l: BlockId| func.blocks.iter().position(|b| b.label == l);
    if !matches!(func.blocks[pre].terminator, Terminator::Branch(_) | Terminator::CondBranch { .. }) {
        return None;
    }
    let hob = &func.blocks[ho];
    let ho_l = hob.label;
    let pre_l = func.blocks[pre].label;
    let Terminator::CondBranch { cond: Operand::Value(ho_cond), true_label: p_l, false_label: exit_l } = hob.terminator else { return None };
    let p = index_of(p_l)?;
    let exit = index_of(exit_l)?;
    let Terminator::Branch(hi_l) = func.blocks[p].terminator else { return None };
    let hi = index_of(hi_l)?;
    let Terminator::CondBranch { cond: Operand::Value(hi_cond), true_label: bi_l, false_label: q_l } = func.blocks[hi].terminator else { return None };
    let bi = index_of(bi_l)?;
    let q = index_of(q_l)?;
    if !matches!(func.blocks[bi].terminator, Terminator::Branch(t) if t == hi_l)
        || !matches!(func.blocks[q].terminator, Terminator::Branch(t) if t == ho_l)
    {
        return None;
    }
    let all = [ho, p, hi, bi, q];
    for (x, a) in all.iter().enumerate() {
        if !body.contains(a) || all[x + 1..].contains(a) {
            return None;
        }
    }
    if body.contains(&exit) {
        return None;
    }
    let only_pred = |b: usize, from: usize| {
        let r = cfg.preds.row(b);
        r.len() == 1 && r[0] as usize == from
    };
    if !only_pred(p, ho) || !only_pred(bi, hi) || !only_pred(q, hi) || cfg.preds.row(hi).len() != 2 || cfg.preds.row(ho).len() != 2 {
        return None;
    }
    let (pb, hib, bib, qb) = (&func.blocks[p], &func.blocks[hi], &func.blocks[bi], &func.blocks[q]);

    let types = value_types(func);
    let loop_defs: FxHashSet<u32> = all.iter().flat_map(|&b| &func.blocks[b].instructions).filter_map(|i| i.dest()).map(|v| v.0).collect();
    let outside = |op: &Operand| !matches!(op, Operand::Value(v) if loop_defs.contains(&v.0));
    // A counter's start or bound: a 32-bit constant, or an I32 or I64 value
    // (checked at run time to be a 32-bit one).
    let int_operand = |op: &Operand| match op {
        Operand::Const(c) => c.to_i64_exact().is_some_and(|k| i32::try_from(k).is_ok()),
        Operand::Value(v) => matches!(types.get(&v.0), Some(IrType::I32 | IrType::I64)),
    };

    // The outer header: phis, then the exit test `i < n`.
    let (test, outer_phis) = hob.instructions.split_last()?;
    let Instruction::Cmp { dest: test, op: IrCmpOp::Slt, lhs: Operand::Value(counter), rhs: bound, ty: IrType::I64 } = test
        else { return None };
    if *test != ho_cond || !outside(bound) || !int_operand(bound) {
        return None;
    }
    // The constant `next` (defined in `b`) adds to the counter `of`.
    let step_of = |b: &BasicBlock, next: Value, of: Value| b.instructions.iter().find_map(|i| match i {
        Instruction::BinOp { dest, op: IrBinOp::Add, lhs: Operand::Value(x), rhs: Operand::Const(c), ty: IrType::I64 }
            if *dest == next && *x == of => c.to_i64_exact(),
        _ => None,
    });

    let mut cls: FxHashMap<u32, Cls> = FxHashMap::default();
    let mut aff: FxHashMap<u32, Aff> = FxHashMap::default();
    // The inner bound is checked to lie above the inner counter's start and
    // to be at most MAX_INNER_BOUND before anything computed from it is
    // used, so an address may multiply `i` by it even when it is 64-bit
    // (`mat + i * m`). (Before the counters, which would replace this.)
    if let Some(Instruction::Cmp { rhs: Operand::Value(b), .. }) = hib.instructions.last() {
        aff.insert(b.0, Aff { stride: Some(0), bits: 64 - (MAX_INNER_BOUND as u64).leading_zeros() });
    }
    let mut counter_init = None;
    let mut outer_ptrs: Vec<Stepped> = Vec::new();
    for inst in outer_phis {
        let Instruction::Phi { dest, ty, incoming } = inst else { return None };
        if incoming.len() != 2 {
            return None;
        }
        let init = incoming.iter().find(|(_, l)| *l == pre_l)?.0;
        let Operand::Value(next) = incoming.iter().find(|(_, l)| *l == q_l)?.0 else { return None };
        if !outside(&init) {
            return None;
        }
        if dest == counter {
            if *ty != IrType::I64 || !int_operand(&init) || step_of(qb, next, *dest) != Some(1) {
                return None;
            }
            counter_init = Some(init);
            cls.insert(dest.0, Cls::VarInt);
            aff.insert(dest.0, Aff { stride: Some(1), bits: 32 });
            continue;
        }
        // A pointer stepped with `i` (`bias[i]` after strength reduction):
        // `init + step * (i - i0)`, the counters being 32-bit values.
        let Operand::Value(init) = init else { return None };
        let step = pb.instructions.iter().chain(&qb.instructions).find(|i| i.dest() == Some(next))
            .and_then(|i| ptr_step(i, &types))
            .filter(|&(base, step)| base == *dest && (1..=MAX_STRIDE).contains(&step))?.1;
        if *ty != IrType::Ptr {
            return None;
        }
        cls.insert(dest.0, Cls::VarInt);
        aff.insert(dest.0, Aff { stride: Some(step), bits: 32 + 64 - step.leading_zeros() });
        outer_ptrs.push(Stepped { phi: *dest, init, step });
    }
    let counter_init = counter_init?;
    classify_outer(pb, false, &loop_defs, &mut cls, &mut aff, &types)?;

    // The inner header: phis, then the exit test `w < nw`.
    let (wtest, phis) = hib.instructions.split_last()?;
    let Instruction::Cmp { dest: wtest_dest, op: IrCmpOp::Slt, lhs: Operand::Value(wcounter), rhs: wbound, ty: IrType::I64 } = wtest
        else { return None };
    let wbound_ok = outside(wbound) || matches!(wbound, Operand::Value(v) if cls.get(&v.0) == Some(&Cls::Inv));
    if *wtest_dest != hi_cond || !wbound_ok || !int_operand(wbound) {
        return None;
    }
    let bi_defs: FxHashMap<u32, usize> = bib.instructions.iter().enumerate().filter_map(|(k, i)| i.dest().map(|d| (d.0, k))).collect();
    let mut wstart = None;
    let mut stepped: Vec<Stepped> = Vec::new();
    // Float phis: (phi, init, next).
    let mut fphis: Vec<(Value, Operand, Value)> = Vec::new();
    for inst in phis {
        let Instruction::Phi { dest, ty, incoming } = inst else { return None };
        if incoming.len() != 2 {
            return None;
        }
        let init = incoming.iter().find(|(_, l)| *l == p_l)?.0;
        let Operand::Value(next) = incoming.iter().find(|(_, l)| *l == bi_l)?.0 else { return None };
        let &next_at = bi_defs.get(&next.0)?;
        if let Operand::Value(v) = init {
            if loop_defs.contains(&v.0) && !cls.contains_key(&v.0) {
                return None;
            }
        }
        if dest == wcounter {
            let Operand::Const(c) = init else { return None };
            let c = c.to_i64_exact().filter(|c| c.unsigned_abs() <= MAX_INNER_BOUND as u64)?;
            let step = step_of(bib, next, *dest).filter(|s| (1..=MAX_STRIDE).contains(s) && s.count_ones() == 1)?;
            if *ty != IrType::I64 {
                return None;
            }
            wstart = Some((c, step));
            cls.insert(dest.0, Cls::Inv);
            continue;
        }
        match ty {
            IrType::Ptr => {
                let Operand::Value(init) = init else { return None };
                let (base, step) = ptr_step(&bib.instructions[next_at], &types)?;
                if base != *dest || step.unsigned_abs() > MAX_STRIDE as u64 {
                    return None;
                }
                match op_cls(&cls, &Operand::Value(init)) {
                    Cls::Inv => { cls.insert(dest.0, Cls::Inv); }
                    Cls::VarInt => {
                        // The same affine form in `i` as its start, at each `w`.
                        let a = *aff.get(&init.0)?;
                        cls.insert(dest.0, Cls::VarInt);
                        aff.insert(dest.0, a);
                    }
                    Cls::VarF => return None,
                }
                stepped.push(Stepped { phi: *dest, init, step });
            }
            IrType::F32 => {
                let c = match op_cls(&cls, &init) {
                    Cls::VarInt => return None,
                    c => c,
                };
                cls.insert(dest.0, c);
                fphis.push((*dest, init, next));
            }
            _ => return None,
        }
    }
    let (w0, wstep) = wstart?;

    // The inner body. A float phi is a vector when its start or any of its
    // updates is one.
    let bi_cls = loop {
        let m = classify_inner(bib, &cls, &loop_defs)?;
        let mut changed = false;
        for &(phi, _, next) in &fphis {
            if cls.get(&phi.0) == Some(&Cls::Inv) && m.get(&next.0) == Some(&Cls::VarF) {
                cls.insert(phi.0, Cls::VarF);
                changed = true;
            }
        }
        if !changed {
            break m;
        }
    };
    cls.extend(bi_cls);

    // Each vector sum is a chain of updates in place: `s + t`, `s - t` or
    // `fma(a, b, s)`, each result used only by the next.
    let mut bi_uses: FxHashMap<u32, usize> = FxHashMap::default();
    for inst in &bib.instructions {
        inst.for_each_used_value(|v| *bi_uses.entry(v).or_default() += 1);
    }
    let used = |v: Value| bi_uses.get(&v.0).copied().unwrap_or(0);
    let mut accs: Vec<Acc> = Vec::new();
    let mut chain_at: FxHashMap<usize, usize> = FxHashMap::default();
    for &(phi, init, next) in &fphis {
        if cls.get(&phi.0) != Some(&Cls::VarF) {
            continue;
        }
        let mut cur = phi;
        loop {
            if used(cur) != 1 || chain_at.len() > bib.instructions.len() {
                return None;
            }
            let k = bib.instructions.iter().position(|i| i.used_values().contains(&cur.0))?;
            let is = |o: &Operand| matches!(o, Operand::Value(v) if *v == cur);
            let dest = match &bib.instructions[k] {
                Instruction::BinOp { dest, op: IrBinOp::Add, lhs, rhs, ty: IrType::F32 } if is(lhs) != is(rhs) => *dest,
                Instruction::BinOp { dest, op: IrBinOp::Sub, lhs, rhs, ty: IrType::F32 } if is(lhs) && !is(rhs) => *dest,
                Instruction::Intrinsic { dest: Some(dest), op: IntrinsicOp::Fma { f64: false, neg_addend: false, .. }, args, .. }
                    if args.len() == 3 && is(&args[2]) && !is(&args[0]) && !is(&args[1]) => *dest,
                _ => return None,
            };
            if chain_at.insert(k, accs.len()).is_some() {
                return None;
            }
            if dest == next {
                break;
            }
            cur = dest;
        }
        if used(next) != 0 {
            return None;
        }
        accs.push(Acc { phi, init });
    }
    if accs.is_empty() {
        return None;
    }

    // The float loads of the inner body: one address atom, the rest integers.
    let outside_geps: FxHashMap<u32, (u32, i64)> = func.blocks.iter().enumerate()
        .filter(|(i, _)| !body.contains(i))
        .flat_map(|(_, blk)| &blk.instructions)
        .filter_map(|i| {
            let (base, k) = ptr_step(i, &types)?;
            Some((i.dest()?.0, (base.0, k)))
        })
        .collect();
    let mut memo: FxHashMap<u32, Option<Lin>> = FxHashMap::default();
    let mut loads: Vec<FLoad> = Vec::new();
    for (k, inst) in bib.instructions.iter().enumerate() {
        let Instruction::Load { dest, ptr, .. } = inst else { continue };
        let lin = lin_of(&Operand::Value(*ptr), bib, &bi_defs, *wcounter, &mut memo, 0)?;
        let lin = flatten(lin, &outside_geps);
        let var = cls.get(&dest.0) == Some(&Cls::VarF);
        let (mut ptrs, mut stride, mut vars) = (0, 0i64, 0);
        for &(a, c) in &lin.terms {
            if c.unsigned_abs() > MAX_STRIDE as u64 {
                return None;
            }
            let step = if a == wcounter.0 { wstep } else { stepped.iter().find(|s| s.phi.0 == a).map_or(0, |s| s.step) };
            stride = stride.checked_add(c.checked_mul(step)?)?;
            match types.get(&a) {
                Some(IrType::Ptr) => {
                    if c != 1 {
                        return None;
                    }
                    ptrs += 1;
                }
                Some(IrType::I32 | IrType::I64) => {}
                _ => return None,
            }
            if cls.get(&a) == Some(&Cls::VarInt) {
                // Two values of the address differ by less than 2^61 (the
                // pointer) and 2^57 for each of the few others: exact in 64
                // bits.
                vars += 1;
                let most = if types.get(&a) == Some(&IrType::Ptr) { MAX_BITS } else { 40 };
                if aff.get(&a)?.bits > most {
                    return None;
                }
            }
        }
        if ptrs != 1 || !(0..=MAX_STRIDE).contains(&stride) || lin.k.unsigned_abs() > i32::MAX as u64 || (vars > 0) != var || vars > 8 {
            return None;
        }
        loads.push(FLoad { at: k, terms: lin.terms, k: lin.k, stride, var });
    }

    // The post block: float math, the stores and their addresses.
    classify_outer(qb, true, &loop_defs, &mut cls, &mut aff, &types)?;
    if !qb.instructions.iter().any(|i| matches!(i, Instruction::Store { .. })) {
        return None;
    }
    // A pointer of the inner loop that differs per lane exists only as the
    // lane pointers of its loads: nothing after the loop reads it.
    let lane_ptr = |v: &u32| stepped.iter().any(|s| s.phi.0 == *v) && cls.get(v) == Some(&Cls::VarInt);
    if qb.instructions.iter().any(|i| i.used_values().iter().any(|v| lane_ptr(v))) {
        return None;
    }

    // What is computed once before the loop: every invariant of the pre
    // block, and those of the post block that depend on nothing of the
    // inner loop. An address that depends on `i` takes only such operands.
    let mut hoist: FxHashSet<u32> = FxHashSet::default();
    for inst in &pb.instructions {
        if let Some(d) = inst.dest() {
            if cls.get(&d.0) == Some(&Cls::Inv) {
                hoist.insert(d.0);
            }
        }
    }
    for inst in &qb.instructions {
        let Some(d) = inst.dest() else { continue };
        let used = inst.used_values();
        match cls.get(&d.0) {
            Some(Cls::Inv) => {
                if used.iter().all(|v| !loop_defs.contains(v) || hoist.contains(v)) {
                    hoist.insert(d.0);
                }
            }
            Some(Cls::VarInt) => {
                if used.iter().any(|v| loop_defs.contains(v) && cls.get(v) == Some(&Cls::Inv) && !hoist.contains(v)) {
                    return None;
                }
            }
            _ => {}
        }
    }

    let mut uses: FxHashMap<u32, usize> = FxHashMap::default();
    for &b in &all {
        for inst in &func.blocks[b].instructions {
            inst.for_each_used_value(|v| *uses.entry(v).or_default() += 1);
        }
        for v in func.blocks[b].terminator.used_values() {
            *uses.entry(v).or_default() += 1;
        }
    }
    Some(Plan {
        pre, ho, p, hi, bi, q, counter: *counter, counter_init, bound: *bound, outer_ptrs, wcounter: *wcounter, w0, wstep,
        wbound: *wbound, cls, aff, types, hoist, stepped, loads, accs, chain_at, uses,
    })
}

/// New values and vector allocas.
struct Emit {
    next_id: u32,
    allocas: Vec<Instruction>,
}

impl Emit {
    fn fresh(&mut self) -> Value {
        let v = Value(self.next_id);
        self.next_id += 1;
        v
    }
    fn vec(&mut self) -> Value {
        let v = self.fresh();
        self.allocas.push(Instruction::Alloca { dest: v, ty: IrType::Ptr, size: 16, align: 16, volatile: false });
        v
    }
}

fn new_label(next_label: &mut u32) -> BlockId {
    let l = BlockId(*next_label);
    *next_label += 1;
    l
}

/// The chain of blocks checking that the vector loop may run: each check
/// that fails branches to `fail` (the scalar loop).
struct Guard {
    blocks: Vec<BasicBlock>,
    cur: Vec<Instruction>,
    cur_label: BlockId,
    fail: BlockId,
    fail_preds: Vec<BlockId>,
}

impl Guard {
    fn end(&mut self, terminator: Terminator, next: BlockId) {
        let instructions = std::mem::take(&mut self.cur);
        self.blocks.push(BasicBlock { label: self.cur_label, instructions, terminator, source_spans: Vec::new() });
        self.cur_label = next;
    }
    /// Go on only when `cond` holds.
    fn check(&mut self, cond: Value, next_label: &mut u32) {
        let next = new_label(next_label);
        self.fail_preds.push(self.cur_label);
        self.end(Terminator::CondBranch { cond: Operand::Value(cond), true_label: next, false_label: self.fail }, next);
    }
    /// Go on only when `c1` holds or `c2` (computed by `second`) does.
    fn check_either(&mut self, c1: Value, second: Vec<Instruction>, c2: Value, next_label: &mut u32) {
        let other = new_label(next_label);
        let next = new_label(next_label);
        self.end(Terminator::CondBranch { cond: Operand::Value(c1), true_label: next, false_label: other }, other);
        self.cur = second;
        self.fail_preds.push(other);
        self.end(Terminator::CondBranch { cond: Operand::Value(c2), true_label: next, false_label: self.fail }, next);
    }
    /// Go on only when `lhs op rhs` (64-bit) holds.
    fn check_cmp(&mut self, op: IrCmpOp, lhs: Operand, rhs: Operand, e: &mut Emit, next_label: &mut u32) {
        let c = e.fresh();
        self.cur.push(Instruction::Cmp { dest: c, op, lhs, rhs, ty: IrType::I64 });
        self.check(c, next_label);
    }
    /// Go on only when the address `a1` is not below `a0` (their exact
    /// difference fits 64 bits).
    fn check_forward(&mut self, a0: Value, a1: Value, e: &mut Emit, next_label: &mut u32) {
        let d = bin64(IrBinOp::Sub, Operand::Value(a1), Operand::Value(a0), &mut self.cur, e);
        self.check_cmp(IrCmpOp::Sge, d, k64(0), e, next_label);
    }
}

fn res(map: &FxHashMap<u32, Operand>, op: &Operand) -> Operand {
    match op {
        Operand::Value(v) => map.get(&v.0).copied().unwrap_or(*op),
        Operand::Const(_) => *op,
    }
}

fn res2(first: &FxHashMap<u32, Operand>, second: &FxHashMap<u32, Operand>, op: &Operand) -> Operand {
    match op {
        Operand::Value(v) => first.get(&v.0).or_else(|| second.get(&v.0)).copied().unwrap_or(*op),
        Operand::Const(_) => *op,
    }
}

fn val(op: Operand) -> Value {
    match op {
        Operand::Value(v) => v,
        Operand::Const(_) => unreachable!("an address is a value"),
    }
}

/// `inst` (one the analysis classified) defining `dest`, its operands
/// mapped by `f`.
fn clone_with(inst: &Instruction, dest: Value, f: &dyn Fn(&Operand) -> Operand) -> Instruction {
    match inst {
        Instruction::BinOp { op, lhs, rhs, ty, .. } => Instruction::BinOp { dest, op: *op, lhs: f(lhs), rhs: f(rhs), ty: *ty },
        Instruction::UnaryOp { op, src, ty, .. } => Instruction::UnaryOp { dest, op: *op, src: f(src), ty: *ty },
        Instruction::Cast { src, from_ty, to_ty, .. } => Instruction::Cast { dest, src: f(src), from_ty: *from_ty, to_ty: *to_ty },
        Instruction::GetElementPtr { base, offset, ty, .. } =>
            Instruction::GetElementPtr { dest, base: val(f(&Operand::Value(*base))), offset: f(offset), ty: *ty },
        Instruction::Load { ptr, ty, alias, .. } => Instruction::Load {
            dest, ptr: val(f(&Operand::Value(*ptr))), ty: *ty, seg_override: AddressSpace::Default, volatile: false, alias: *alias,
        },
        Instruction::Intrinsic { op, args, .. } =>
            Instruction::Intrinsic { dest: Some(dest), op: *op, dest_ptr: None, args: args.iter().map(|a| f(a)).collect() },
        _ => unreachable!("only classified instructions are cloned"),
    }
}

fn gep_k(base: Value, k: i64, out: &mut Vec<Instruction>, e: &mut Emit) -> Value {
    if k == 0 {
        return base;
    }
    let d = e.fresh();
    out.push(Instruction::GetElementPtr { dest: d, base, offset: k64(k), ty: IrType::I8 });
    d
}

fn bin64(op: IrBinOp, lhs: Operand, rhs: Operand, out: &mut Vec<Instruction>, e: &mut Emit) -> Operand {
    let d = e.fresh();
    out.push(Instruction::BinOp { dest: d, op, lhs, rhs, ty: IrType::I64 });
    Operand::Value(d)
}

fn cast(src: Operand, from_ty: IrType, to_ty: IrType, out: &mut Vec<Instruction>, e: &mut Emit) -> Operand {
    let d = e.fresh();
    out.push(Instruction::Cast { dest: d, src, from_ty, to_ty });
    Operand::Value(d)
}

/// `op` as a 64-bit value: an I32 value is sign-extended.
fn widen(op: Operand, types: &FxHashMap<u32, IrType>, out: &mut Vec<Instruction>, e: &mut Emit) -> Operand {
    match op {
        Operand::Value(v) if types.get(&v.0) == Some(&IrType::I32) => cast(op, IrType::I32, IrType::I64, out, e),
        _ => op,
    }
}

/// Record in `ovf` (nonzero when anything did not fit) whether the 64-bit
/// `x` is a 32-bit signed value.
fn fits32(x: Operand, out: &mut Vec<Instruction>, e: &mut Emit, ovf: &mut Option<Operand>) {
    let t = bin64(IrBinOp::Add, x, k64(1 << 31), out, e);
    let h = bin64(IrBinOp::LShr, t, k64(32), out, e);
    *ovf = Some(match *ovf {
        None => h,
        Some(o) => bin64(IrBinOp::Or, o, h, out, e),
    });
}

/// What evaluates the loop's addresses at one end of the outer counter's
/// range, exactly (in 64 bits, each 32-bit step checked to fit).
struct Wide<'a> {
    smap: &'a FxHashMap<u32, Operand>,
    types: &'a FxHashMap<u32, IrType>,
}

impl Wide<'_> {
    /// The exact value of `op`, an operand of a 32-bit operation when
    /// `narrow`.
    fn operand(&self, op: &Operand, narrow: bool, ctx: &FxHashMap<u32, Operand>, out: &mut Vec<Instruction>, e: &mut Emit,
               ovf: &mut Option<Operand>) -> Operand {
        let v = match op {
            Operand::Const(c) => return c.to_i64_exact().map_or(*op, k64),
            Operand::Value(v) => *v,
        };
        let ty = self.types.get(&v.0).copied();
        if let Some(&x) = ctx.get(&v.0) {
            if narrow && ty != Some(IrType::I32) {
                fits32(x, out, e, ovf);
            }
            return x;
        }
        let r = res(self.smap, op);
        if ty == Some(IrType::I32) {
            cast(r, IrType::I32, IrType::I64, out, e)
        } else if narrow {
            let t = cast(r, IrType::I64, IrType::I32, out, e);
            cast(t, IrType::I32, IrType::I64, out, e)
        } else {
            r
        }
    }

    /// Evaluate `inst` (an integer or address that depends on `i`), with
    /// the values of `ctx`, and add its value to `ctx`.
    fn eval(&self, inst: &Instruction, d: Value, ctx: &mut FxHashMap<u32, Operand>, out: &mut Vec<Instruction>, e: &mut Emit,
            ovf: &mut Option<Operand>) {
        let x = match inst {
            Instruction::BinOp { op, lhs, rhs, ty, .. } => {
                let narrow = *ty == IrType::I32;
                let a = self.operand(lhs, narrow, ctx, out, e, ovf);
                let b = self.operand(rhs, narrow, ctx, out, e, ovf);
                let x = bin64(*op, a, b, out, e);
                if narrow {
                    fits32(x, out, e, ovf);
                }
                x
            }
            Instruction::Cast { src, to_ty, .. } => self.operand(src, *to_ty == IrType::I32, ctx, out, e, ovf),
            Instruction::GetElementPtr { base, offset, .. } => {
                let b = match ctx.get(&base.0) {
                    Some(x) => val(*x),
                    None => val(res(self.smap, &Operand::Value(*base))),
                };
                let o = self.operand(offset, false, ctx, out, e, ovf);
                let nd = e.fresh();
                out.push(Instruction::GetElementPtr { dest: nd, base: b, offset: o, ty: IrType::I8 });
                Operand::Value(nd)
            }
            _ => unreachable!("only affine instructions depend on the counter"),
        };
        ctx.insert(d.0, x);
    }
}

/// The address `terms + k` of an inner load at the inner loop's first
/// iteration, with the values of `vars` for what depends on `i` (exact
/// 64-bit ones when `wide`, the loop's own otherwise).
#[allow(clippy::too_many_arguments)]
fn lin_at(plan: &Plan, terms: &[(u32, i64)], k: i64, vars: &FxHashMap<u32, Operand>, wide: bool,
          smap: &FxHashMap<u32, Operand>, out: &mut Vec<Instruction>, e: &mut Emit) -> Value {
    let mut base: Option<Value> = None;
    let mut off: Option<Operand> = None;
    let mut konst = k;
    for &(a, c) in terms {
        if a == plan.wcounter.0 {
            konst += c * plan.w0;
            continue;
        }
        // A stepped pointer starts at its first value.
        let src = plan.stepped.iter().find(|s| s.phi.0 == a).map_or(Value(a), |s| s.init);
        let (x, is_var) = match vars.get(&src.0) {
            Some(o) => (*o, true),
            None => (res(smap, &Operand::Value(src)), false),
        };
        if plan.types.get(&a) == Some(&IrType::Ptr) {
            base = Some(val(x));
            continue;
        }
        let mut x = x;
        if plan.types.get(&src.0) == Some(&IrType::I32) && !(wide && is_var) {
            x = cast(x, IrType::I32, IrType::I64, out, e);
        }
        if c != 1 {
            x = bin64(IrBinOp::Mul, x, k64(c), out, e);
        }
        off = Some(match off {
            None => x,
            Some(o) => bin64(IrBinOp::Add, o, x, out, e),
        });
    }
    let mut at = base.expect("a load address has one pointer atom");
    if let Some(o) = off {
        let d = e.fresh();
        out.push(Instruction::GetElementPtr { dest: d, base: at, offset: o, ty: IrType::I8 });
        at = d;
    }
    gep_k(at, konst, out, e)
}

/// Whether `terms` certainly does not step backwards with `i`.
fn static_nonneg(plan: &Plan, terms: &[(u32, i64)]) -> bool {
    let mut total: i64 = 0;
    for &(a, c) in terms {
        let Some(af) = plan.aff.get(&a) else { continue };
        match af.stride.and_then(|s| s.checked_mul(c)).and_then(|s| total.checked_add(s)) {
            Some(t) => total = t,
            None => return false,
        }
    }
    total >= 0
}

fn vec_op(out: &mut Vec<Instruction>, op: VecOpKind, dest: Value, args: Vec<Operand>, splat: u8) {
    out.push(Instruction::Intrinsic {
        dest: None, op: IntrinsicOp::VecOp { op, elem: VecElem::F32, bytes: 16, splat }, dest_ptr: Some(dest), args,
    });
}

/// A float operand in the vector loop: (vector alloca, false) or
/// (scalar, true).
fn farg(fv: &FxHashMap<u32, Value>, smap: &FxHashMap<u32, Operand>, op: &Operand) -> (Operand, bool) {
    match op {
        Operand::Value(v) => match fv.get(&v.0) {
            Some(t) => (Operand::Value(*t), false),
            None => (res(smap, op), true),
        },
        Operand::Const(_) => (*op, true),
    }
}

/// `arg` as a vector: a scalar is broadcast into a new one.
fn as_vec(arg: (Operand, bool), out: &mut Vec<Instruction>, e: &mut Emit) -> Operand {
    if !arg.1 {
        return arg.0;
    }
    let t = e.vec();
    vec_op(out, VecOpKind::Splat, t, vec![arg.0], 1);
    Operand::Value(t)
}

/// The lane form of the float instruction `inst` (one with a vector
/// operand), its result in `dest`.
fn emit_float(inst: &Instruction, dest: Value, fv: &FxHashMap<u32, Value>, smap: &FxHashMap<u32, Operand>,
              out: &mut Vec<Instruction>, e: &mut Emit) {
    match inst {
        Instruction::BinOp { op, lhs, rhs, .. } => {
            let kind = match op {
                IrBinOp::Add => VecOpKind::Add,
                IrBinOp::Sub => VecOpKind::Sub,
                IrBinOp::Mul => VecOpKind::Mul,
                _ => VecOpKind::Div,
            };
            let (a, b) = (farg(fv, smap, lhs), farg(fv, smap, rhs));
            vec_op(out, kind, dest, vec![a.0, b.0], u8::from(a.1) | u8::from(b.1) << 1);
        }
        Instruction::UnaryOp { src, .. } => {
            let a = as_vec(farg(fv, smap, src), out, e);
            vec_op(out, VecOpKind::Neg, dest, vec![a], 0);
        }
        Instruction::Intrinsic { op: IntrinsicOp::Fma { neg_product, neg_addend, .. }, args, .. } => {
            let mut a = farg(fv, smap, &args[0]);
            let b = farg(fv, smap, &args[1]);
            // At most one factor is a scalar; the addend is a vector.
            if a.1 && b.1 {
                a = (as_vec(a, out, e), false);
            }
            let c = as_vec(farg(fv, smap, &args[2]), out, e);
            let kind = VecOpKind::Fma { neg_product: *neg_product, neg_addend: *neg_addend };
            vec_op(out, kind, dest, vec![a.0, b.0, c], u8::from(a.1) | u8::from(b.1) << 1);
        }
        Instruction::Intrinsic { args, .. } => {
            let a = as_vec(farg(fv, smap, &args[0]), out, e);
            vec_op(out, VecOpKind::Sqrt, dest, vec![a], 0);
        }
        _ => unreachable!("only float instructions have a lane form"),
    }
}

/// The inner loads of one address form (`terms`), at offsets `ks`.
struct Group {
    terms: Vec<(u32, i64)>,
    ks: Vec<i64>,
    stride: i64,
    var: bool,
    /// What reads them in the vector loop: (lowest offset, whether a pair
    /// with the float 4 bytes on).
    slots: Vec<(i64, bool)>,
}

fn rewrite(func: &mut IrFunction, plan: &Plan, next_label: &mut u32) {
    let mut e = Emit { next_id: func.next_value_id, allocas: Vec::new() };
    let (pre_l, ho_l) = (func.blocks[plan.pre].label, func.blocks[plan.ho].label);
    let (p_l, bi_l) = (func.blocks[plan.p].label, func.blocks[plan.bi].label);
    let p_insts = func.blocks[plan.p].instructions.clone();
    let hi_insts = func.blocks[plan.hi].instructions.clone();
    let bi_insts = func.blocks[plan.bi].instructions.clone();
    let q_insts = func.blocks[plan.q].instructions.clone();
    let span = func.blocks[plan.bi].source_spans.first().copied();
    let cls_of = |v: Value| plan.cls.get(&v.0).copied();

    let g0 = new_label(next_label);
    let sph = new_label(next_label);
    let (vho, vp, vhi, vbi, vq) =
        (new_label(next_label), new_label(next_label), new_label(next_label), new_label(next_label), new_label(next_label));

    // The inner loads by address form, and how the vector loop reads the
    // ones that differ per lane.
    let mut groups: Vec<Group> = Vec::new();
    for l in &plan.loads {
        match groups.iter_mut().find(|g| g.terms == l.terms) {
            Some(g) => g.ks.push(l.k),
            None => groups.push(Group { terms: l.terms.clone(), ks: vec![l.k], stride: l.stride, var: l.var, slots: Vec::new() }),
        }
    }
    for g in &mut groups {
        g.ks.sort_unstable();
        g.ks.dedup();
        let mut i = 0;
        while i < g.ks.len() {
            let pair = i + 1 < g.ks.len() && g.ks[i + 1] == g.ks[i] + 4;
            g.slots.push((g.ks[i], pair));
            i += if pair { 2 } else { 1 };
        }
    }
    // The stores by address root (an address plus constants).
    let q_defs: FxHashMap<u32, usize> = q_insts.iter().enumerate().filter_map(|(k, i)| i.dest().map(|d| (d.0, k))).collect();
    let mut store_groups: Vec<(u32, i64, i64)> = Vec::new();
    for inst in &q_insts {
        let Instruction::Store { ptr, .. } = inst else { continue };
        let (mut root, mut k) = (ptr.0, 0i64);
        while let Some(&at) = q_defs.get(&root) {
            let Some((base, c)) = ptr_step(&q_insts[at], &plan.types) else { break };
            if cls_of(base) != Some(Cls::VarInt) || c.unsigned_abs() > (1 << 31) {
                break;
            }
            if (k + c).unsigned_abs() > (1 << 40) {
                break;
            }
            k += c;
            root = base.0;
        }
        match store_groups.iter_mut().find(|g| g.0 == root) {
            Some(g) => {
                g.1 = g.1.min(k);
                g.2 = g.2.max(k);
            }
            None => store_groups.push((root, k, k)),
        }
    }

    // ---- The guard. ----
    let mut g = Guard { blocks: Vec::new(), cur: Vec::new(), cur_label: g0, fail: sph, fail_preds: Vec::new() };
    let i0 = widen(plan.counter_init, &plan.types, &mut g.cur, &mut e);
    let n = widen(plan.bound, &plan.types, &mut g.cur, &mut e);
    // The counters are 32-bit values and at least four outer iterations remain.
    // Check i0 < n before subtracting so i32::MIN <= i0 < n <= i32::MAX and n - i0 cannot wrap.
    if matches!(i0, Operand::Value(_)) {
        g.check_cmp(IrCmpOp::Sge, i0, k64(i64::from(i32::MIN)), &mut e, next_label);
    }
    if matches!(n, Operand::Value(_)) {
        g.check_cmp(IrCmpOp::Sle, n, k64(i64::from(i32::MAX)), &mut e, next_label);
    }
    g.check_cmp(IrCmpOp::Slt, i0, n, &mut e, next_label);
    let rem = bin64(IrBinOp::Sub, n, i0, &mut g.cur, &mut e);
    g.check_cmp(IrCmpOp::Sge, rem, k64(LANES as i64), &mut e, next_label);

    // What does not depend on `i`, once (the loop runs: its first iteration
    // would do these loads, of the same memory). Each load's bytes are read.
    let mut smap: FxHashMap<u32, Operand> = FxHashMap::default();
    let mut reads: Vec<(Value, Value)> = Vec::new();
    for inst in p_insts.iter().chain(&q_insts) {
        let Some(d) = inst.dest() else { continue };
        if !plan.hoist.contains(&d.0) {
            continue;
        }
        let nd = e.fresh();
        let ni = clone_with(inst, nd, &|o: &Operand| res(&smap, o));
        if let Instruction::Load { ptr, ty, .. } = &ni {
            let end = gep_k(*ptr, ty.size() as i64, &mut g.cur, &mut e);
            reads.push((*ptr, end));
        }
        g.cur.push(ni);
        smap.insert(d.0, Operand::Value(nd));
    }

    // The inner loop runs (and not too long). Evaluated after hoisting so an
    // outer-invariant wbound defined in `p` (e.g. iv_widen's I32->I64 cast) is in smap.
    // Check `plan.types` on the original `plan.wbound` ID before remapping.
    let wbound_mapped = res(&smap, &plan.wbound);
    let wn = match plan.wbound {
        Operand::Value(v) if plan.types.get(&v.0) == Some(&IrType::I32) => {
            cast(wbound_mapped, IrType::I32, IrType::I64, &mut g.cur, &mut e)
        }
        _ => wbound_mapped,
    };
    g.check_cmp(IrCmpOp::Sgt, wn, k64(plan.w0), &mut e, next_label);
    g.check_cmp(IrCmpOp::Sle, wn, k64(MAX_INNER_BOUND), &mut e, next_label);

    // Every integer and address that depends on `i`, at i0 and at n - 1.
    let n1 = bin64(IrBinOp::Add, n, k64(-1), &mut g.cur, &mut e);
    let mut ends: Vec<FxHashMap<u32, Operand>> = vec![FxHashMap::default(), FxHashMap::default()];
    ends[0].insert(plan.counter.0, i0);
    ends[1].insert(plan.counter.0, n1);
    if !plan.outer_ptrs.is_empty() {
        // A stepped pointer starts at its first value and has taken
        // n - 1 - i0 steps (below 2^32) at the other end.
        let steps = bin64(IrBinOp::Sub, n1, i0, &mut g.cur, &mut e);
        for s in &plan.outer_ptrs {
            let off = bin64(IrBinOp::Mul, steps, k64(s.step), &mut g.cur, &mut e);
            let last = e.fresh();
            g.cur.push(Instruction::GetElementPtr { dest: last, base: s.init, offset: off, ty: IrType::I8 });
            ends[0].insert(s.phi.0, Operand::Value(s.init));
            ends[1].insert(s.phi.0, Operand::Value(last));
        }
    }
    let mut ovf: Option<Operand> = None;
    {
        let wide = Wide { smap: &smap, types: &plan.types };
        for inst in p_insts.iter().chain(&q_insts) {
            let Some(d) = inst.dest() else { continue };
            if cls_of(d) != Some(Cls::VarInt) {
                continue;
            }
            for ctx in ends.iter_mut() {
                wide.eval(inst, d, ctx, &mut g.cur, &mut e, &mut ovf);
            }
        }
    }
    if let Some(o) = ovf {
        g.check_cmp(IrCmpOp::Eq, o, k64(0), &mut e, next_label);
    }

    // The byte ranges read and stored. An address affine in `i` lies
    // between its values at i0 and n - 1, which must not step backwards.
    let known_forward = |v: u32| matches!(plan.aff.get(&v), Some(Aff { stride: Some(s), .. }) if *s >= 0);
    for inst in &p_insts {
        let Instruction::Load { dest, ptr, .. } = inst else { continue };
        if cls_of(*dest) != Some(Cls::VarF) {
            continue;
        }
        let (a0, a1) = (val(ends[0][&ptr.0]), val(ends[1][&ptr.0]));
        if !known_forward(ptr.0) {
            g.check_forward(a0, a1, &mut e, next_label);
        }
        let end = gep_k(a1, 4, &mut g.cur, &mut e);
        reads.push((a0, end));
    }
    // Inner iterations after the first.
    let mut more = bin64(IrBinOp::Sub, wn, k64(plan.w0 + 1), &mut g.cur, &mut e);
    if plan.wstep > 1 {
        // (Not negative: the inner loop runs.)
        more = bin64(IrBinOp::LShr, more, k64(i64::from(plan.wstep.trailing_zeros())), &mut g.cur, &mut e);
    }
    for grp in &groups {
        let (kmin, kmax) = (grp.ks[0], grp.ks[grp.ks.len() - 1]);
        let a0 = lin_at(plan, &grp.terms, kmin, &ends[0], true, &smap, &mut g.cur, &mut e);
        let mut a1 = a0;
        if grp.var {
            a1 = lin_at(plan, &grp.terms, kmin, &ends[1], true, &smap, &mut g.cur, &mut e);
            if !static_nonneg(plan, &grp.terms) {
                g.check_forward(a0, a1, &mut e, next_label);
            }
        }
        let mut end = gep_k(a1, kmax - kmin + 4, &mut g.cur, &mut e);
        if grp.stride > 0 {
            let ext = bin64(IrBinOp::Mul, more, k64(grp.stride), &mut g.cur, &mut e);
            let d = e.fresh();
            g.cur.push(Instruction::GetElementPtr { dest: d, base: end, offset: ext, ty: IrType::I8 });
            end = d;
        }
        reads.push((a0, end));
    }
    let mut stores: Vec<(Value, Value)> = Vec::new();
    for &(root, kmin, kmax) in &store_groups {
        let (r0, r1) = (val(ends[0][&root]), val(ends[1][&root]));
        if !known_forward(root) {
            g.check_forward(r0, r1, &mut e, next_label);
        }
        let lo = gep_k(r0, kmin, &mut g.cur, &mut e);
        let hi = gep_k(r1, kmax + 4, &mut g.cur, &mut e);
        stores.push((lo, hi));
    }
    // No range wraps around the address space.
    for &(lo, hi) in reads.iter().chain(&stores) {
        g.check_cmp(IrCmpOp::Ule, Operand::Value(lo), Operand::Value(hi), &mut e, next_label);
    }
    // No store range overlaps a read range: one ends before the other starts.
    for &(slo, shi) in &stores {
        for &(rlo, rhi) in &reads {
            let c1 = e.fresh();
            g.cur.push(Instruction::Cmp { dest: c1, op: IrCmpOp::Ule, lhs: Operand::Value(shi), rhs: Operand::Value(rlo), ty: IrType::I64 });
            let c2 = e.fresh();
            let second = vec![Instruction::Cmp { dest: c2, op: IrCmpOp::Ule, lhs: Operand::Value(rhi), rhs: Operand::Value(slo), ty: IrType::I64 }];
            g.check_either(c1, second, c2, next_label);
        }
    }
    // The last guard block is the vector loop's preheader.
    let vpre = g.cur_label;
    g.end(Terminator::Branch(vho), vho);

    // ---- vho: four more iterations, all below the bound. ----
    let (vi, vi4, go) = (e.fresh(), e.fresh(), e.fresh());
    let mut vho_insts = vec![
        Instruction::Phi { dest: vi, ty: IrType::I64, incoming: vec![(i0, vpre), (Operand::Value(vi4), vq)] },
    ];
    // The outer header's stepped pointers: (phi, its next value, four steps
    // on, made at the end of vq).
    let vptrs: Vec<(Value, Value)> = plan.outer_ptrs.iter().map(|_| (e.fresh(), e.fresh())).collect();
    for (s, &(ptr, next)) in plan.outer_ptrs.iter().zip(&vptrs) {
        vho_insts.push(Instruction::Phi {
            dest: ptr, ty: IrType::Ptr, incoming: vec![(Operand::Value(s.init), vpre), (Operand::Value(next), vq)],
        });
    }
    vho_insts.push(Instruction::BinOp { dest: vi4, op: IrBinOp::Add, lhs: Operand::Value(vi), rhs: k64(LANES as i64), ty: IrType::I64 });
    vho_insts.push(Instruction::Cmp { dest: go, op: IrCmpOp::Sle, lhs: Operand::Value(vi4), rhs: n, ty: IrType::I64 });

    // ---- vp: the pre block, per lane. ----
    let mut vp_insts: Vec<Instruction> = Vec::new();
    let mut lanes: Vec<FxHashMap<u32, Operand>> = (0..LANES).map(|_| FxHashMap::default()).collect();
    lanes[0].insert(plan.counter.0, Operand::Value(vi));
    for k in 1..LANES {
        let ik = bin64(IrBinOp::Add, Operand::Value(vi), k64(k as i64), &mut vp_insts, &mut e);
        lanes[k].insert(plan.counter.0, ik);
    }
    for (s, &(ptr, _)) in plan.outer_ptrs.iter().zip(&vptrs) {
        for (k, lane) in lanes.iter_mut().enumerate() {
            let at = gep_k(ptr, k as i64 * s.step, &mut vp_insts, &mut e);
            lane.insert(s.phi.0, Operand::Value(at));
        }
    }
    // Vector values: alloca of each float that differs per lane.
    let mut fv: FxHashMap<u32, Value> = FxHashMap::default();
    let acc_slots: Vec<Value> = plan.accs.iter().map(|_| e.vec()).collect();
    // A vector of the pre block used only to start a sum is made in the
    // sum's alloca.
    let mut direct: FxHashMap<u32, Value> = FxHashMap::default();
    for (acc, &slot) in plan.accs.iter().zip(&acc_slots) {
        if let Operand::Value(v) = acc.init {
            if cls_of(v) == Some(Cls::VarF) && plan.uses.get(&v.0) == Some(&1) {
                direct.entry(v.0).or_insert(slot);
            }
        }
    }
    for inst in &p_insts {
        let Some(d) = inst.dest() else { continue };
        match cls_of(d) {
            Some(Cls::VarInt) => {
                for lane in lanes.iter_mut() {
                    let nd = e.fresh();
                    let ni = clone_with(inst, nd, &|o: &Operand| res2(&*lane, &smap, o));
                    vp_insts.push(ni);
                    lane.insert(d.0, Operand::Value(nd));
                }
            }
            Some(Cls::VarF) => {
                let t = match direct.get(&d.0) {
                    Some(&slot) => slot,
                    None => e.vec(),
                };
                if let Instruction::Load { ptr, .. } = inst {
                    if matches!(plan.aff.get(&ptr.0), Some(Aff { stride: Some(4), .. })) {
                        // Four floats in a row.
                        vp_insts.push(Instruction::Memcpy { dest: t, src: val(lanes[0][&ptr.0]), size: 16 });
                    } else {
                        vp_insts.push(Instruction::Intrinsic {
                            dest: None, op: IntrinsicOp::VecGather4 { elem: VecElem::F32, bytes: 16 }, dest_ptr: Some(t),
                            args: lanes.iter().map(|lane| lane[&ptr.0]).collect(),
                        });
                    }
                } else {
                    emit_float(inst, t, &fv, &smap, &mut vp_insts, &mut e);
                }
                fv.insert(d.0, t);
            }
            _ => {}
        }
    }
    // The sums' first values.
    for (acc, &slot) in plan.accs.iter().zip(&acc_slots) {
        match farg(&fv, &smap, &acc.init) {
            (Operand::Value(t), false) => {
                if t != slot {
                    vp_insts.push(Instruction::Memcpy { dest: slot, src: t, size: 16 });
                }
            }
            (s, _) => vec_op(&mut vp_insts, VecOpKind::Splat, slot, vec![s], 1),
        }
        fv.insert(acc.phi.0, slot);
    }
    // The four lane pointers of each address form that differs per lane.
    let mut ginit: Vec<Vec<Value>> = Vec::new();
    let mut gphi: Vec<Vec<(Value, Value)>> = Vec::new();
    for grp in &groups {
        let mut init = Vec::new();
        let mut phi = Vec::new();
        if grp.var {
            for lane in &lanes {
                init.push(lin_at(plan, &grp.terms, grp.ks[0], lane, false, &smap, &mut vp_insts, &mut e));
                if grp.stride > 0 {
                    phi.push((e.fresh(), e.fresh()));
                }
            }
        }
        ginit.push(init);
        gphi.push(phi);
    }

    // ---- vhi: the inner header. Scalar phis as before; a sum that
    // differs per lane is its alloca. ----
    // (new phi, type, first value, the scalar loop's next value)
    let mut vhi_phis: Vec<(Value, IrType, Operand, Operand)> = Vec::new();
    for inst in &hi_insts {
        let Instruction::Phi { dest, ty, incoming } = inst else { continue };
        if cls_of(*dest) != Some(Cls::Inv) {
            continue;
        }
        let init = incoming.iter().find(|(_, l)| *l == p_l).map(|x| x.0).expect("checked by analyze");
        let next = incoming.iter().find(|(_, l)| *l == bi_l).map(|x| x.0).expect("checked by analyze");
        let init = res(&smap, &init);
        let nd = e.fresh();
        smap.insert(dest.0, Operand::Value(nd));
        vhi_phis.push((nd, *ty, init, next));
    }

    // ---- vbi: the inner body. ----
    let mut vbi_insts: Vec<Instruction> = Vec::new();
    // (group, slot) -> (vector, the pair's second vector)
    let mut gathered: FxHashMap<(usize, usize), (Value, Option<Value>)> = FxHashMap::default();
    let mut stepped_done: Vec<bool> = vec![false; groups.len()];
    for (k, inst) in bi_insts.iter().enumerate() {
        let Some(d) = inst.dest() else { continue };
        if let Some(&a) = plan.chain_at.get(&k) {
            // A sum's update, in place.
            let slot = acc_slots[a];
            let me = Operand::Value(slot);
            match inst {
                Instruction::BinOp { op, lhs, rhs, .. } => {
                    let lhs_is_sum = matches!(lhs, Operand::Value(v) if fv.get(&v.0) == Some(&slot));
                    let t = farg(&fv, &smap, if lhs_is_sum { rhs } else { lhs });
                    let kind = if *op == IrBinOp::Add { VecOpKind::Add } else { VecOpKind::Sub };
                    let (args, splat) = if lhs_is_sum {
                        (vec![me, t.0], u8::from(t.1) << 1)
                    } else {
                        (vec![t.0, me], u8::from(t.1))
                    };
                    vec_op(&mut vbi_insts, kind, slot, args, splat);
                }
                Instruction::Intrinsic { op: IntrinsicOp::Fma { neg_product, .. }, args, .. } => {
                    let mut x = farg(&fv, &smap, &args[0]);
                    let y = farg(&fv, &smap, &args[1]);
                    if x.1 && y.1 {
                        x = (as_vec(x, &mut vbi_insts, &mut e), false);
                    }
                    let kind = VecOpKind::Fma { neg_product: *neg_product, neg_addend: false };
                    vec_op(&mut vbi_insts, kind, slot, vec![x.0, y.0, me], u8::from(x.1) | u8::from(y.1) << 1);
                }
                _ => unreachable!("a sum's update is an add, sub or fma"),
            }
            fv.insert(d.0, slot);
            continue;
        }
        match cls_of(d) {
            Some(Cls::Inv) => {
                let nd = e.fresh();
                let ni = clone_with(inst, nd, &|o: &Operand| res(&smap, o));
                vbi_insts.push(ni);
                smap.insert(d.0, Operand::Value(nd));
            }
            Some(Cls::VarF) => {
                if !matches!(inst, Instruction::Load { .. }) {
                    let t = e.vec();
                    emit_float(inst, t, &fv, &smap, &mut vbi_insts, &mut e);
                    fv.insert(d.0, t);
                    continue;
                }
                let l = plan.loads.iter().find(|l| l.at == k).expect("every inner load is planned");
                let gi = groups.iter().position(|grp| grp.terms == l.terms).expect("every load has a group");
                let grp = &groups[gi];
                let si = grp.slots.iter().position(|&(sk, pair)| l.k == sk || (pair && l.k == sk + 4)).expect("every load has a slot");
                let (sk, pair) = grp.slots[si];
                if !gathered.contains_key(&(gi, si)) {
                    let mut ptrs: Vec<Operand> = Vec::new();
                    for lane in 0..LANES {
                        let base = if grp.stride > 0 { gphi[gi][lane].0 } else { ginit[gi][lane] };
                        ptrs.push(Operand::Value(gep_k(base, sk - grp.ks[0], &mut vbi_insts, &mut e)));
                    }
                    let even = e.vec();
                    if pair {
                        let odd = e.vec();
                        let mut args = vec![Operand::Value(odd)];
                        args.extend(ptrs);
                        vbi_insts.push(Instruction::Intrinsic {
                            dest: None, op: IntrinsicOp::VecGatherPair4 { elem: VecElem::F32, bytes: 16 }, dest_ptr: Some(even), args,
                        });
                        gathered.insert((gi, si), (even, Some(odd)));
                    } else {
                        vbi_insts.push(Instruction::Intrinsic {
                            dest: None, op: IntrinsicOp::VecGather4 { elem: VecElem::F32, bytes: 16 }, dest_ptr: Some(even), args: ptrs,
                        });
                        gathered.insert((gi, si), (even, None));
                    }
                    // The pointers step right after their first use.
                    if grp.stride > 0 && !stepped_done[gi] {
                        stepped_done[gi] = true;
                        for &(ptr, next) in &gphi[gi] {
                            vbi_insts.push(Instruction::GetElementPtr { dest: next, base: ptr, offset: k64(grp.stride), ty: IrType::I8 });
                        }
                    }
                }
                let (even, odd) = gathered[&(gi, si)];
                fv.insert(d.0, if l.k == sk { even } else { odd.expect("the second of a pair") });
            }
            _ => {}
        }
    }

    // vhi, now that the scalar phis' next values exist.
    let mut vhi_insts: Vec<Instruction> = Vec::new();
    for &(nd, ty, init, next) in &vhi_phis {
        vhi_insts.push(Instruction::Phi { dest: nd, ty, incoming: vec![(init, vp), (res(&smap, &next), vbi)] });
    }
    for (gi, phis) in gphi.iter().enumerate() {
        for (lane, &(ptr, next)) in phis.iter().enumerate() {
            vhi_insts.push(Instruction::Phi {
                dest: ptr, ty: IrType::Ptr, incoming: vec![(Operand::Value(ginit[gi][lane]), vp), (Operand::Value(next), vbi)],
            });
        }
    }
    let wgo = e.fresh();
    vhi_insts.push(Instruction::Cmp {
        dest: wgo, op: IrCmpOp::Slt, lhs: res(&smap, &Operand::Value(plan.wcounter)), rhs: wn, ty: IrType::I64,
    });

    // ---- vq: the post block. Its float math, then the stores lane by
    // lane, each lane's in the scalar loop's order. ----
    let mut vq_insts: Vec<Instruction> = Vec::new();
    for inst in &q_insts {
        let Some(d) = inst.dest() else { continue };
        match cls_of(d) {
            Some(Cls::Inv) if !plan.hoist.contains(&d.0) => {
                let nd = e.fresh();
                let ni = clone_with(inst, nd, &|o: &Operand| res(&smap, o));
                vq_insts.push(ni);
                smap.insert(d.0, Operand::Value(nd));
            }
            Some(Cls::VarF) => {
                let t = e.vec();
                emit_float(inst, t, &fv, &smap, &mut vq_insts, &mut e);
                fv.insert(d.0, t);
            }
            _ => {}
        }
    }
    let mut lane_vals: FxHashMap<(u32, usize), Value> = FxHashMap::default();
    for (k, lane) in lanes.iter_mut().enumerate() {
        for inst in &q_insts {
            if let Instruction::Store { val: stored, ptr, alias, .. } = inst {
                let x = match farg(&fv, &smap, stored) {
                    (Operand::Value(t), false) => {
                        let x = match lane_vals.get(&(t.0, k)) {
                            Some(&x) => x,
                            None => {
                                let at = gep_k(t, 4 * k as i64, &mut vq_insts, &mut e);
                                let x = e.fresh();
                                vq_insts.push(Instruction::Load {
                                    dest: x, ptr: at, ty: IrType::F32, seg_override: AddressSpace::Default, volatile: false, alias: AliasClass::ANY,
                                });
                                lane_vals.insert((t.0, k), x);
                                x
                            }
                        };
                        Operand::Value(x)
                    }
                    (s, _) => s,
                };
                vq_insts.push(Instruction::Store {
                    val: x, ptr: val(lane[&ptr.0]), ty: IrType::F32, seg_override: AddressSpace::Default, volatile: false, alias: *alias,
                });
                continue;
            }
            let Some(d) = inst.dest() else { continue };
            if cls_of(d) == Some(Cls::VarInt) {
                let nd = e.fresh();
                let ni = clone_with(inst, nd, &|o: &Operand| res2(&*lane, &smap, o));
                vq_insts.push(ni);
                lane.insert(d.0, Operand::Value(nd));
            }
        }
    }

    for (s, &(ptr, next)) in plan.outer_ptrs.iter().zip(&vptrs) {
        vq_insts.push(Instruction::GetElementPtr { dest: next, base: ptr, offset: k64(LANES as i64 * s.step), ty: IrType::I8 });
    }

    // ---- The scalar loop: entered from the guard (from the start) or
    // from the vector loop (the iterations it left). ----
    // (its phi, type, value from the guard, value from the vector loop)
    let mut starts: Vec<(Value, IrType, Operand, Value)> = vec![(plan.counter, IrType::I64, plan.counter_init, vi)];
    for (s, &(ptr, _)) in plan.outer_ptrs.iter().zip(&vptrs) {
        starts.push((s.phi, IrType::Ptr, Operand::Value(s.init), ptr));
    }
    let mut sph_insts: Vec<Instruction> = Vec::new();
    for (phi, ty, init, left) in starts {
        let start = e.fresh();
        let mut from: Vec<(Operand, BlockId)> = g.fail_preds.iter().map(|&l| (init, l)).collect();
        from.push((Operand::Value(left), vho));
        sph_insts.push(Instruction::Phi { dest: start, ty, incoming: from });
        for inst in &mut func.blocks[plan.ho].instructions {
            let Instruction::Phi { dest, incoming, .. } = inst else { continue };
            if *dest != phi {
                continue;
            }
            for (op, l) in incoming.iter_mut() {
                if *l == pre_l {
                    *l = sph;
                    *op = Operand::Value(start);
                }
            }
        }
    }
    match &mut func.blocks[plan.pre].terminator {
        Terminator::Branch(t) => *t = g0,
        Terminator::CondBranch { true_label, false_label, .. } => {
            for t in [true_label, false_label] {
                if *t == ho_l {
                    *t = g0;
                }
            }
        }
        _ => unreachable!("a preheader branches to its loop"),
    }

    func.next_value_id = e.next_id;
    // After the entry block's own allocas: the backend takes the n-th one
    // as parameter n's (find_param_alloca).
    let allocas = e.allocas;
    let nalloc = allocas.len();
    let entry = &mut func.blocks[0];
    let at = entry.instructions.iter().take_while(|i| matches!(i, Instruction::Alloca { .. })).count();
    entry.instructions.splice(at..at, allocas);
    if !entry.source_spans.is_empty() {
        let s = entry.source_spans[at.min(entry.source_spans.len() - 1)];
        entry.source_spans.splice(at..at, std::iter::repeat_n(s, nalloc));
    }

    let mut new_blocks = g.blocks;
    let block = |label: BlockId, instructions: Vec<Instruction>, terminator: Terminator| BasicBlock {
        label, instructions, terminator, source_spans: Vec::new(),
    };
    new_blocks.push(block(vho, vho_insts, Terminator::CondBranch { cond: Operand::Value(go), true_label: vp, false_label: sph }));
    new_blocks.push(block(vp, vp_insts, Terminator::Branch(vhi)));
    new_blocks.push(block(vhi, vhi_insts, Terminator::CondBranch { cond: Operand::Value(wgo), true_label: vbi, false_label: vq }));
    new_blocks.push(block(vbi, vbi_insts, Terminator::Branch(vhi)));
    new_blocks.push(block(vq, vq_insts, Terminator::Branch(vho)));
    new_blocks.push(block(sph, sph_insts, Terminator::Branch(ho_l)));
    for b in &mut new_blocks {
        b.source_spans = span.map(|s| vec![s; b.instructions.len()]).unwrap_or_default();
    }
    func.blocks.extend(new_blocks);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(n: u32) -> Operand {
        Operand::Value(Value(n))
    }

    fn load(dest: u32, ptr: u32) -> Instruction {
        Instruction::Load { dest: Value(dest), ptr: Value(ptr), ty: IrType::F32, seg_override: AddressSpace::Default, volatile: false, alias: AliasClass::ANY }
    }

    fn store(val: u32, ptr: u32) -> Instruction {
        Instruction::Store { val: v(val), ptr: Value(ptr), ty: IrType::F32, seg_override: AddressSpace::Default, volatile: false, alias: AliasClass::ANY }
    }

    fn gep(dest: u32, base: u32, offset: Operand) -> Instruction {
        Instruction::GetElementPtr { dest: Value(dest), base: Value(base), offset, ty: IrType::I8 }
    }

    fn bin(dest: u32, op: IrBinOp, lhs: Operand, rhs: Operand, ty: IrType) -> Instruction {
        Instruction::BinOp { dest: Value(dest), op, lhs, rhs, ty }
    }

    fn fma(dest: u32, neg_product: bool, a: u32, b: u32, c: u32) -> Instruction {
        Instruction::Intrinsic {
            dest: Some(Value(dest)), op: IntrinsicOp::Fma { f64: false, neg_product, neg_addend: false }, dest_ptr: None,
            args: vec![v(a), v(b), v(c)],
        }
    }

    /// The ocean loop in small:
    ///
    ///   for (i = 0; i < n; i++) {
    ///       const float *c = &col[i * nw * 2];
    ///       float px = coord[i], py = 0;
    ///       for (w = 0; w < nw; w++) {
    ///           px += amp[w] * c[2 * w];
    ///           py -= amp[w] * c[2 * w + 1];
    ///       }
    ///       out[2 * i] = px;
    ///       out[2 * i + 1] = py * (1 / sqrtf(px * px + py * py));
    ///   }
    ///
    /// Values 0-3: amp, col, coord, out; 4, 5: n, nw (int); 6, 7: widened.
    /// Blocks: 0 entry, 1 outer header, 2 pre, 3 inner header, 4 inner
    /// body, 5 post, 6 exit.
    fn ocean() -> IrFunction {
        let mut func = IrFunction::new("t".to_string(), IrType::Void, vec![], false);
        let c = |n: i64| Operand::Const(IrConst::I64(n));
        let f = |x: f32| Operand::Const(IrConst::F32(x));
        let block = |l, instructions: Vec<Instruction>, terminator| BasicBlock { label: BlockId(l), instructions, terminator, source_spans: Vec::new() };
        let param = |n: u32, ty| Instruction::ParamRef { dest: Value(n), param_idx: n as usize, ty };
        func.blocks = vec![
            block(0, vec![
                param(0, IrType::Ptr), param(1, IrType::Ptr), param(2, IrType::Ptr), param(3, IrType::Ptr),
                param(4, IrType::I32), param(5, IrType::I32),
                Instruction::Cast { dest: Value(6), src: v(4), from_ty: IrType::I32, to_ty: IrType::I64 },
                Instruction::Cast { dest: Value(7), src: v(5), from_ty: IrType::I32, to_ty: IrType::I64 },
            ], Terminator::Branch(BlockId(1))),
            block(1, vec![
                Instruction::Phi { dest: Value(10), ty: IrType::I64, incoming: vec![(c(0), BlockId(0)), (v(61), BlockId(5))] },
                Instruction::Cmp { dest: Value(11), op: IrCmpOp::Slt, lhs: v(10), rhs: v(6), ty: IrType::I64 },
            ], Terminator::CondBranch { cond: v(11), true_label: BlockId(2), false_label: BlockId(6) }),
            block(2, vec![
                Instruction::Cast { dest: Value(20), src: v(10), from_ty: IrType::I64, to_ty: IrType::I32 },
                bin(21, IrBinOp::Mul, v(20), v(5), IrType::I32),
                bin(22, IrBinOp::Shl, v(21), c(3), IrType::I64),
                gep(23, 1, v(22)),
                bin(24, IrBinOp::Shl, v(10), c(2), IrType::I64),
                gep(25, 2, v(24)),
                load(26, 25),
            ], Terminator::Branch(BlockId(3))),
            block(3, vec![
                Instruction::Phi { dest: Value(30), ty: IrType::I64, incoming: vec![(c(0), BlockId(2)), (v(47), BlockId(4))] },
                Instruction::Phi { dest: Value(31), ty: IrType::F32, incoming: vec![(v(26), BlockId(2)), (v(45), BlockId(4))] },
                Instruction::Phi { dest: Value(32), ty: IrType::F32, incoming: vec![(f(0.0), BlockId(2)), (v(46), BlockId(4))] },
                Instruction::Cmp { dest: Value(33), op: IrCmpOp::Slt, lhs: v(30), rhs: v(7), ty: IrType::I64 },
            ], Terminator::CondBranch { cond: v(33), true_label: BlockId(4), false_label: BlockId(5) }),
            block(4, vec![
                bin(40, IrBinOp::Shl, v(30), c(3), IrType::I64),
                gep(41, 23, v(40)),
                load(42, 41),
                gep(43, 41, c(4)),
                load(44, 43),
                bin(48, IrBinOp::Shl, v(30), c(2), IrType::I64),
                gep(49, 0, v(48)),
                load(50, 49),
                fma(45, false, 50, 42, 31),
                fma(46, true, 50, 44, 32),
                bin(47, IrBinOp::Add, v(30), c(1), IrType::I64),
            ], Terminator::Branch(BlockId(3))),
            block(5, vec![
                bin(51, IrBinOp::Mul, v(32), v(32), IrType::F32),
                fma(52, false, 31, 31, 51),
                Instruction::Intrinsic { dest: Some(Value(53)), op: IntrinsicOp::SqrtF32, dest_ptr: None, args: vec![v(52)] },
                bin(54, IrBinOp::SDiv, f(1.0), v(53), IrType::F32),
                bin(55, IrBinOp::Mul, v(32), v(54), IrType::F32),
                bin(56, IrBinOp::Mul, v(10), c(8), IrType::I64),
                gep(57, 3, v(56)),
                store(31, 57),
                gep(58, 57, c(4)),
                store(55, 58),
                bin(61, IrBinOp::Add, v(10), c(1), IrType::I64),
            ], Terminator::Branch(BlockId(1))),
            block(6, vec![], Terminator::Return(None)),
        ];
        func.next_value_id = 70;
        func
    }

    fn all(func: &IrFunction) -> impl Iterator<Item = &Instruction> {
        func.blocks.iter().flat_map(|b| &b.instructions)
    }

    fn vec_ops(func: &IrFunction, want: VecOpKind) -> Vec<&Instruction> {
        all(func).filter(|i| matches!(i, Instruction::Intrinsic { op: IntrinsicOp::VecOp { op, .. }, .. } if *op == want)).collect()
    }

    fn block_of(func: &IrFunction, label: BlockId) -> &BasicBlock {
        func.blocks.iter().find(|b| b.label == label).unwrap()
    }

    #[test]
    fn ocean_loop_is_vectorized_once() {
        let mut func = ocean();
        let mut next_label = 7;
        assert_eq!(vectorize_function(&mut func, &mut next_label), 1);
        assert!(func.blocks.len() > 13);
        assert_eq!(next_label as usize, func.blocks.len());
        // Labels stay unique.
        let labels: FxHashSet<u32> = func.blocks.iter().map(|b| b.label.0).collect();
        assert_eq!(labels.len(), func.blocks.len());
        // Every value has one definition.
        let mut defs: FxHashSet<u32> = FxHashSet::default();
        for d in all(&func).filter_map(|i| i.dest()) {
            assert!(defs.insert(d.0), "v{} defined twice", d.0);
            assert!(d.0 < func.next_value_id);
        }
    }

    #[test]
    fn sums_live_in_entry_allocas_updated_in_place() {
        let mut func = ocean();
        vectorize_function(&mut func, &mut 7);
        let entry_allocas: FxHashSet<u32> = func.blocks[0].instructions.iter()
            .filter_map(|i| match i {
                Instruction::Alloca { dest, size: 16, align: 16, .. } => Some(dest.0),
                _ => None,
            })
            .collect();
        // Both updates are fused multiply-adds into their own addend, one
        // of them subtracting the product, the scalar amp[w] broadcast.
        let fmas: Vec<&Instruction> = all(&func).filter(|i| matches!(i,
            Instruction::Intrinsic { op: IntrinsicOp::VecOp { op: VecOpKind::Fma { .. }, .. }, .. })).collect();
        let in_place: Vec<&&Instruction> = fmas.iter().filter(|i| match i {
            Instruction::Intrinsic { dest_ptr: Some(d), args, .. } =>
                matches!(args[2], Operand::Value(a) if a == *d) && entry_allocas.contains(&d.0),
            _ => false,
        }).collect();
        assert_eq!(in_place.len(), 2, "{fmas:?}");
        assert!(in_place.iter().any(|i| matches!(i, Instruction::Intrinsic {
            op: IntrinsicOp::VecOp { op: VecOpKind::Fma { neg_product: true, neg_addend: false }, splat: 1, .. }, .. })));
        assert!(in_place.iter().any(|i| matches!(i, Instruction::Intrinsic {
            op: IntrinsicOp::VecOp { op: VecOpKind::Fma { neg_product: false, neg_addend: false }, splat: 1, .. }, .. })));
        // px starts as coord[i..i + 4], copied straight into its alloca;
        // py as 0.0 broadcast.
        let copies: Vec<&Instruction> = all(&func).filter(|i| matches!(i, Instruction::Memcpy { size: 16, .. })).collect();
        assert_eq!(copies.len(), 1);
        let Instruction::Memcpy { dest, .. } = copies[0] else { panic!() };
        assert!(entry_allocas.contains(&dest.0));
        let splats = vec_ops(&func, VecOpKind::Splat);
        assert_eq!(splats.len(), 1);
        assert!(matches!(splats[0], Instruction::Intrinsic { args, .. }
            if matches!(args[..], [Operand::Const(IrConst::F32(x))] if x == 0.0)));
    }

    #[test]
    fn column_pair_is_gathered_through_stepped_pointers() {
        let mut func = ocean();
        vectorize_function(&mut func, &mut 7);
        let pairs: Vec<&Instruction> = all(&func).filter(|i| matches!(i,
            Instruction::Intrinsic { op: IntrinsicOp::VecGatherPair4 { elem: VecElem::F32, bytes: 16 }, .. })).collect();
        assert_eq!(pairs.len(), 1);
        let Instruction::Intrinsic { args, dest_ptr: Some(even), .. } = pairs[0] else { panic!() };
        assert_eq!(args.len(), 5);
        assert!(!matches!(args[0], Operand::Value(odd) if odd == *even));
        // The four pointers are phis, each stepped 8 bytes per wave.
        let ptr_phis: FxHashSet<u32> = all(&func).filter_map(|i| match i {
            Instruction::Phi { dest, ty: IrType::Ptr, .. } => Some(dest.0),
            _ => None,
        }).collect();
        assert_eq!(ptr_phis.len(), 4);
        for a in &args[1..] {
            let Operand::Value(p) = a else { panic!() };
            assert!(ptr_phis.contains(&p.0));
            assert!(all(&func).any(|i| matches!(i,
                Instruction::GetElementPtr { base, offset: Operand::Const(IrConst::I64(8)), .. } if base == p)));
        }
        // amp[w] does not depend on i: still one scalar load per wave in
        // the vector loop (and the scalar loop's own).
        assert_eq!(all(&func).filter(|i| matches!(i, Instruction::Load { ptr, .. }
            if all(&func).any(|g| matches!(g, Instruction::GetElementPtr { dest, base: Value(0), .. } if dest == ptr)))).count(), 2);
    }

    #[test]
    fn post_block_math_is_lanewise_and_stores_go_lane_by_lane() {
        let mut func = ocean();
        vectorize_function(&mut func, &mut 7);
        assert_eq!(vec_ops(&func, VecOpKind::Sqrt).len(), 1);
        assert_eq!(vec_ops(&func, VecOpKind::Mul).len(), 2);
        let divs = vec_ops(&func, VecOpKind::Div);
        assert_eq!(divs.len(), 1);
        assert!(matches!(divs[0], Instruction::Intrinsic { op: IntrinsicOp::VecOp { splat: 1, .. }, args, .. }
            if matches!(args[0], Operand::Const(IrConst::F32(x)) if x == 1.0)));
        // The scalar loop's two stores, and two per lane.
        assert_eq!(all(&func).filter(|i| matches!(i, Instruction::Store { .. })).count(), 2 + 8);
        let vq = func.blocks.iter().find(|b| b.label.0 >= 7 && b.instructions.iter().any(|i| matches!(i, Instruction::Store { .. }))).unwrap();
        let stores: Vec<&Instruction> = vq.instructions.iter().filter(|i| matches!(i, Instruction::Store { .. })).collect();
        assert_eq!(stores.len(), 8);
        // Each stored value is a lane read from a vector alloca; lane k is
        // at byte 4 k.
        let lane_loads = vq.instructions.iter().filter(|i| matches!(i, Instruction::Load { ty: IrType::F32, .. })).count();
        assert_eq!(lane_loads, 8);
        for off in [8, 12] {
            assert_eq!(vq.instructions.iter().filter(|i| matches!(i,
                Instruction::GetElementPtr { offset: Operand::Const(IrConst::I64(o)), ty: IrType::I8, .. } if *o == off)).count(), 2);
        }
    }

    #[test]
    fn guard_falls_back_to_the_untouched_scalar_loop() {
        let before = ocean();
        let mut func = ocean();
        vectorize_function(&mut func, &mut 7);
        // The scalar loop's blocks are as they were, but for the counter
        // phi's entry.
        for b in 2..=6 {
            assert_eq!(format!("{:?}", func.blocks[b].instructions), format!("{:?}", before.blocks[b].instructions));
            assert_eq!(format!("{:?}", func.blocks[b].terminator), format!("{:?}", before.blocks[b].terminator));
        }
        let Instruction::Phi { incoming, .. } = &func.blocks[1].instructions[0] else { panic!() };
        let (Operand::Value(from_guard), sph) = incoming.iter().find(|(_, l)| *l != BlockId(5)).copied().unwrap() else { panic!() };
        assert!(sph.0 >= 7);
        // Its new preheader takes the start from every failed check and
        // the vector loop's counter from the vector loop.
        let pre = block_of(&func, sph);
        assert!(matches!(pre.terminator, Terminator::Branch(BlockId(1))));
        let [Instruction::Phi { dest, incoming, .. }] = &pre.instructions[..] else { panic!() };
        assert_eq!(*dest, from_guard);
        let fails = func.blocks.iter().filter(|b| b.label.0 >= 7
            && matches!(b.terminator, Terminator::CondBranch { false_label, .. } if false_label == sph)).count();
        assert_eq!(incoming.len(), fails);
        assert_eq!(incoming.iter().filter(|(o, _)| matches!(o, Operand::Const(_))).count(), fails - 1);
        // The entry block now enters the guard, which tests the trip
        // counts first.
        let Terminator::Branch(g0) = func.blocks[0].terminator else { panic!() };
        assert!(g0.0 >= 7);
        let guard: Vec<&Instruction> = func.blocks.iter().filter(|b| b.label.0 >= 7).flat_map(|b| &b.instructions).collect();
        assert!(guard.iter().any(|i| matches!(i, Instruction::Cmp { op: IrCmpOp::Sge, rhs: Operand::Const(IrConst::I64(4)), .. })));
        assert!(guard.iter().any(|i| matches!(i, Instruction::Cmp { op: IrCmpOp::Sgt, rhs: Operand::Const(IrConst::I64(0)), .. })));
        assert!(guard.iter().any(|i| matches!(i, Instruction::Cmp { op: IrCmpOp::Sle, rhs: Operand::Const(IrConst::I64(MAX_INNER_BOUND)), .. })));
        // 32-bit steps of the addresses are checked to fit.
        assert!(guard.iter().any(|i| matches!(i, Instruction::Cmp { op: IrCmpOp::Eq, rhs: Operand::Const(IrConst::I64(0)), .. })));
        // Three read ranges (coord, the columns, amp) against one store
        // range: each range must not wrap, and each pair must not overlap.
        let ule = guard.iter().filter(|i| matches!(i, Instruction::Cmp { op: IrCmpOp::Ule, .. })).count();
        assert_eq!(ule, 4 + 2 * 3);
        // The column address steps by a multiple of nw: checked forward.
        assert_eq!(guard.iter().filter(|i| matches!(i, Instruction::Cmp { op: IrCmpOp::Sge, rhs: Operand::Const(IrConst::I64(0)), .. })).count(), 1);
    }

    fn rejected(change: impl FnOnce(&mut IrFunction)) {
        let mut func = ocean();
        change(&mut func);
        assert_eq!(vectorize_function(&mut func, &mut 7), 0);
        assert_eq!(func.blocks.len(), 7);
    }

    #[test]
    fn store_in_the_inner_loop_is_kept() {
        rejected(|f| f.blocks[4].instructions.insert(3, store(42, 41)));
    }

    #[test]
    fn load_in_the_post_block_is_kept() {
        rejected(|f| f.blocks[5].instructions.insert(0, load(62, 3)));
    }

    #[test]
    fn volatile_load_is_kept() {
        rejected(|f| {
            let Instruction::Load { volatile, .. } = &mut f.blocks[4].instructions[2] else { panic!() };
            *volatile = true;
        });
    }

    #[test]
    fn sum_read_inside_the_inner_loop_is_kept() {
        // py's update also multiplies by px: px is no longer only a sum.
        rejected(|f| f.blocks[4].instructions[9] = fma(46, true, 31, 44, 32));
    }

    #[test]
    fn outer_step_other_than_one_is_kept() {
        rejected(|f| {
            let n = f.blocks[5].instructions.len();
            f.blocks[5].instructions[n - 1] = bin(61, IrBinOp::Add, v(10), Operand::Const(IrConst::I64(2)), IrType::I64);
        });
    }

    #[test]
    fn address_not_affine_in_the_counter_is_kept() {
        // col + (i * nw) * i
        rejected(|f| f.blocks[2].instructions[2] = bin(22, IrBinOp::Mul, v(21), v(10), IrType::I64));
    }

    #[test]
    fn store_to_an_address_that_does_not_move_is_kept() {
        rejected(|f| f.blocks[5].instructions[6] = gep(57, 3, Operand::Const(IrConst::I64(16))));
    }

    #[test]
    fn sum_that_does_not_differ_per_lane_stays_scalar() {
        // px starts at 0.0 and adds amp[w] * amp[w]: the same in every
        // lane, so a scalar phi in the vector loop; py is still a vector.
        let mut func = ocean();
        let Instruction::Phi { incoming, .. } = &mut func.blocks[3].instructions[1] else { panic!() };
        incoming[0].0 = Operand::Const(IrConst::F32(0.0));
        func.blocks[4].instructions[8] = fma(45, false, 50, 50, 31);
        assert_eq!(vectorize_function(&mut func, &mut 7), 1);
        let scalar_fma = func.blocks.iter().filter(|b| b.label.0 >= 7).flat_map(|b| &b.instructions)
            .filter(|i| matches!(i, Instruction::Intrinsic { dest: Some(_), op: IntrinsicOp::Fma { .. }, .. })).count();
        assert_eq!(scalar_fma, 1);
        // Stored through the four lanes as the same scalar.
        let f32_phis = func.blocks.iter().filter(|b| b.label.0 >= 7).flat_map(|b| &b.instructions)
            .filter(|i| matches!(i, Instruction::Phi { ty: IrType::F32, .. })).count();
        assert_eq!(f32_phis, 1);
        // py still starts as a broadcast.
        assert!(!vec_ops(&func, VecOpKind::Splat).is_empty());
    }

    #[test]
    fn shared_sum_update_is_kept() {
        // Two VarF accumulators sharing one update instruction (t = px + py; px = t; py = t)
        // must not collide in chain_at.
        rejected(|f| {
            f.blocks[4].instructions[8] = bin(45, IrBinOp::Add, v(31), v(32), IrType::F32);
            f.blocks[4].instructions.remove(9);
            let Instruction::Phi { incoming, .. } = &mut f.blocks[3].instructions[2] else { panic!() };
            incoming[1].0 = v(45);
        });
    }

    /// A matrix-vector product as strength reduction and lftr leave it:
    ///
    ///   for (i = i0; i < n; i++) {
    ///       const float *row = &mat[i * m];
    ///       float s0 = bias[i], s1 = 1;
    ///       for (w = 0; w < m; w++) {
    ///           s0 += row[w] * vec[w];
    ///           s1 += row[w] * row[w];
    ///       }
    ///       out[i] = s0 / sqrtf(s1);
    ///   }
    ///
    /// `bias + i` is a pointer phi (21) of the outer header, and `w` counts
    /// bytes, by 4 up to `m << 2`. Values 0-3: mat, vec, bias, out; 4-6:
    /// i0, n, m (int); 7-9: widened. Blocks as in `ocean`.
    fn matvec() -> IrFunction {
        let mut func = IrFunction::new("m".to_string(), IrType::Void, vec![], false);
        let c = |n: i64| Operand::Const(IrConst::I64(n));
        let block = |l, instructions: Vec<Instruction>, terminator| BasicBlock { label: BlockId(l), instructions, terminator, source_spans: Vec::new() };
        let param = |n: u32, ty| Instruction::ParamRef { dest: Value(n), param_idx: n as usize, ty };
        let sext = |dest: u32, src: u32| Instruction::Cast { dest: Value(dest), src: v(src), from_ty: IrType::I32, to_ty: IrType::I64 };
        func.blocks = vec![
            block(0, vec![
                param(0, IrType::Ptr), param(1, IrType::Ptr), param(2, IrType::Ptr), param(3, IrType::Ptr),
                param(4, IrType::I32), param(5, IrType::I32), param(6, IrType::I32),
                sext(7, 4), sext(8, 5), sext(9, 6),
                bin(10, IrBinOp::Shl, v(7), c(2), IrType::I64),
                gep(12, 2, v(10)),
            ], Terminator::Branch(BlockId(1))),
            block(1, vec![
                Instruction::Phi { dest: Value(20), ty: IrType::I64, incoming: vec![(v(7), BlockId(0)), (v(61), BlockId(5))] },
                Instruction::Phi { dest: Value(21), ty: IrType::Ptr, incoming: vec![(v(12), BlockId(0)), (v(62), BlockId(5))] },
                Instruction::Cmp { dest: Value(22), op: IrCmpOp::Slt, lhs: v(20), rhs: v(8), ty: IrType::I64 },
            ], Terminator::CondBranch { cond: v(22), true_label: BlockId(2), false_label: BlockId(6) }),
            block(2, vec![
                Instruction::Cast { dest: Value(23), src: v(20), from_ty: IrType::I64, to_ty: IrType::I32 },
                bin(24, IrBinOp::Mul, v(23), v(6), IrType::I32),
                sext(25, 24),
                bin(26, IrBinOp::Shl, v(25), c(2), IrType::I64),
                gep(27, 0, v(26)),
                bin(28, IrBinOp::Shl, v(20), c(2), IrType::I64),
                load(29, 21),
                bin(30, IrBinOp::Shl, v(9), c(2), IrType::I64),
            ], Terminator::Branch(BlockId(3))),
            block(3, vec![
                Instruction::Phi { dest: Value(31), ty: IrType::I64, incoming: vec![(c(0), BlockId(2)), (v(47), BlockId(4))] },
                Instruction::Phi { dest: Value(32), ty: IrType::F32, incoming: vec![(v(29), BlockId(2)), (v(45), BlockId(4))] },
                Instruction::Phi { dest: Value(33), ty: IrType::F32, incoming: vec![(Operand::Const(IrConst::F32(1.0)), BlockId(2)), (v(46), BlockId(4))] },
                Instruction::Cmp { dest: Value(34), op: IrCmpOp::Slt, lhs: v(31), rhs: v(30), ty: IrType::I64 },
            ], Terminator::CondBranch { cond: v(34), true_label: BlockId(4), false_label: BlockId(5) }),
            block(4, vec![
                gep(40, 27, v(31)),
                load(41, 40),
                gep(42, 1, v(31)),
                load(43, 42),
                fma(45, false, 41, 43, 32),
                fma(46, false, 41, 41, 33),
                bin(47, IrBinOp::Add, v(31), c(4), IrType::I64),
            ], Terminator::Branch(BlockId(3))),
            block(5, vec![
                Instruction::Intrinsic { dest: Some(Value(50)), op: IntrinsicOp::SqrtF32, dest_ptr: None, args: vec![v(33)] },
                bin(51, IrBinOp::SDiv, v(32), v(50), IrType::F32),
                gep(52, 3, v(28)),
                store(51, 52),
                bin(61, IrBinOp::Add, v(20), c(1), IrType::I64),
                gep(62, 21, c(4)),
            ], Terminator::Branch(BlockId(1))),
            block(6, vec![], Terminator::Return(None)),
        ];
        func.next_value_id = 70;
        func
    }

    /// `matvec` with 64-bit counters: `mat + i * M` is an I64 `add` of the
    /// pointer (27), as is `row + w * 4` (40), and `w` counts by 1 to `m`.
    fn matvec_long(m: u32) -> IrFunction {
        let mut func = matvec();
        let c = |n: i64| Operand::Const(IrConst::I64(n));
        let p = &mut func.blocks[2].instructions;
        p.splice(0..5, [
            bin(24, IrBinOp::Mul, v(20), v(m), IrType::I64),
            bin(26, IrBinOp::Shl, v(24), c(2), IrType::I64),
            bin(27, IrBinOp::Add, v(0), v(26), IrType::I64),
        ]);
        p.pop();
        let Instruction::Cmp { rhs, .. } = &mut func.blocks[3].instructions[3] else { panic!() };
        *rhs = v(9);
        let b = &mut func.blocks[4].instructions;
        b[6] = bin(47, IrBinOp::Add, v(31), c(1), IrType::I64);
        b[2] = gep(42, 1, v(48));
        b[0] = bin(40, IrBinOp::Add, v(48), v(27), IrType::I64);
        b.insert(0, bin(48, IrBinOp::Shl, v(31), c(2), IrType::I64));
        func
    }

    fn new_insts(func: &IrFunction) -> Vec<&Instruction> {
        func.blocks.iter().filter(|b| b.label.0 >= 7).flat_map(|b| &b.instructions).collect()
    }

    fn step_from(func: &IrFunction, base: Value) -> Vec<i64> {
        new_insts(func).into_iter().filter_map(|i| match i {
            Instruction::GetElementPtr { base: b, offset: Operand::Const(IrConst::I64(k)), .. } if *b == base => Some(*k),
            _ => None,
        }).collect()
    }

    #[test]
    fn stepped_outer_pointer_becomes_a_pointer_phi_of_the_vector_loop() {
        let mut func = matvec();
        assert_eq!(vectorize_function(&mut func, &mut 7), 1);
        let mut defs: FxHashSet<u32> = FxHashSet::default();
        for d in all(&func).filter_map(|i| i.dest()) {
            assert!(defs.insert(d.0), "v{} defined twice", d.0);
            assert!(d.0 < func.next_value_id);
        }
        // bias[i..i + 4] is copied through lane 0's pointer: a phi of the
        // vector header from bias + i0, stepped by four floats.
        let copies: Vec<&Instruction> = all(&func).filter(|i| matches!(i, Instruction::Memcpy { .. })).collect();
        let [Instruction::Memcpy { src, size: 16, .. }] = copies[..] else { panic!("{copies:?}") };
        let (from, ptr_next) = new_insts(&func).into_iter().find_map(|i| match i {
            Instruction::Phi { dest, ty: IrType::Ptr, incoming } if dest == src => Some((incoming[0].0, incoming[1].0)),
            _ => None,
        }).expect("a pointer phi");
        assert!(matches!(from, Operand::Value(Value(12))));
        assert!(new_insts(&func).into_iter().any(|i| matches!(i,
            Instruction::GetElementPtr { dest, base, offset: Operand::Const(IrConst::I64(16)), .. }
                if base == src && matches!(ptr_next, Operand::Value(n) if n == *dest))));
        // Lanes 1-3 read it 4, 8 and 12 bytes on.
        for k in [4, 8, 12] {
            assert!(step_from(&func, *src).contains(&k), "{k}");
        }
        // The row's column is a gather through four pointers stepped 4
        // bytes per `w`.
        let gathers: Vec<&Instruction> = all(&func).filter(|i| matches!(i, Instruction::Intrinsic { op: IntrinsicOp::VecGather4 { .. }, .. })).collect();
        let [Instruction::Intrinsic { args, .. }] = gathers[..] else { panic!("{gathers:?}") };
        assert_eq!(args.len(), 4);
        for a in args {
            let Operand::Value(p) = a else { panic!() };
            assert_eq!(step_from(&func, *p), [4]);
        }
        assert_eq!(vec_ops(&func, VecOpKind::Sqrt).len(), 1);
    }

    #[test]
    fn scalar_loop_resumes_its_stepped_pointer() {
        let mut func = matvec();
        vectorize_function(&mut func, &mut 7);
        // Both phis of the scalar header take their values from the new
        // preheader, which has one for each: the start from every failed
        // check, the vector loop's from the vector loop.
        let entries: Vec<(Operand, BlockId)> = func.blocks[1].instructions[..2].iter().map(|i| {
            let Instruction::Phi { incoming, .. } = i else { panic!() };
            assert_eq!(incoming.len(), 2);
            *incoming.iter().find(|(_, l)| *l != BlockId(5)).unwrap()
        }).collect();
        assert_eq!(entries[0].1, entries[1].1);
        let pre = block_of(&func, entries[0].1);
        assert_eq!(pre.instructions.len(), 2);
        for (k, start) in [(0, 7), (1, 12)] {
            let Instruction::Phi { dest, ty, incoming } = &pre.instructions[k] else { panic!() };
            assert!(matches!(entries[k].0, Operand::Value(x) if x == *dest));
            assert_eq!(*ty, if k == 0 { IrType::I64 } else { IrType::Ptr });
            let (last, fails) = incoming.split_last().unwrap();
            assert!(fails.iter().all(|(o, _)| matches!(o, Operand::Value(x) if x.0 == start)));
            // From the vector loop: a phi of its header.
            let Operand::Value(left) = last.0 else { panic!() };
            assert!(block_of(&func, last.1).instructions.iter().any(|i| matches!(i, Instruction::Phi { dest, .. } if *dest == left)));
        }
    }

    #[test]
    fn scaled_inner_counter_reads_whole_iterations() {
        let mut func = matvec();
        vectorize_function(&mut func, &mut 7);
        // The inner iterations after the first are (bound - 1) >> 2, not
        // bound - 1 steps of 4 bytes; the counter still steps by 4 (as does
        // the vector loop's own, by four iterations).
        assert!(new_insts(&func).into_iter().any(|i| matches!(i,
            Instruction::BinOp { op: IrBinOp::LShr, rhs: Operand::Const(IrConst::I64(2)), ty: IrType::I64, .. })));
        assert_eq!(new_insts(&func).into_iter().filter(|i| matches!(i,
            Instruction::BinOp { op: IrBinOp::Add, rhs: Operand::Const(IrConst::I64(4)), ty: IrType::I64, .. })).count(), 2);
        // One read range each for bias, the rows and vec, one store range.
        let ule = new_insts(&func).into_iter().filter(|i| matches!(i, Instruction::Cmp { op: IrCmpOp::Ule, .. })).count();
        assert_eq!(ule, 4 + 2 * 3);
    }

    #[test]
    fn address_made_by_an_integer_add_is_an_address() {
        // The multiplier is the inner bound (value 9), checked to be small.
        let mut func = matvec_long(9);
        assert_eq!(vectorize_function(&mut func, &mut 7), 1);
        assert_eq!(all(&func).filter(|i| matches!(i, Instruction::Intrinsic { op: IntrinsicOp::VecGather4 { .. }, .. })).count(), 1);
        // Any other 64-bit multiplier may wrap the address.
        let mut func = matvec_long(8);
        assert_eq!(vectorize_function(&mut func, &mut 7), 0);
    }

    #[test]
    fn integer_add_types() {
        let func = matvec_long(9);
        let types = value_types(&func);
        // (Of the pointer: 27 and 40; of integers: 61.)
        assert_eq!([27, 40, 61].map(|n| types[&n]), [IrType::Ptr, IrType::Ptr, IrType::I64]);
        let c = Operand::Const(IrConst::I64(8));
        assert_eq!(ptr_step(&bin(90, IrBinOp::Add, v(27), c, IrType::I64), &types), Some((Value(27), 8)));
        assert_eq!(ptr_step(&bin(90, IrBinOp::Add, c, v(27), IrType::I64), &types), Some((Value(27), 8)));
        assert_eq!(ptr_step(&bin(90, IrBinOp::Add, v(20), c, IrType::I64), &types), None);
        assert_eq!(ptr_step(&bin(90, IrBinOp::Sub, v(27), c, IrType::I64), &types), None);
    }

    #[test]
    fn address_types_follow_long_chains_and_settle() {
        // Blocks listed last to first, so each round types one more copy:
        // v1 = copy v0, .., v20 = copy v19, and v30 = v20 + v21 (integer).
        // v31 = v0 + v20 looks like pointer + integer until v20 is typed.
        let mut func = ocean();
        let copy = |d: u32| Instruction::Copy { dest: Value(d), src: v(d - 1) };
        let block = |l, instructions: Vec<Instruction>| BasicBlock {
            label: BlockId(l), instructions, terminator: Terminator::Return(None), source_spans: Vec::new(),
        };
        let add = bin(30, IrBinOp::Add, v(20), v(21), IrType::I64);
        func.blocks = vec![block(0, vec![add.clone(), bin(31, IrBinOp::Add, v(0), v(20), IrType::I64)])];
        func.blocks.extend((1..=20).rev().map(|d| block(d, vec![copy(d)])));
        func.blocks.push(block(21, vec![
            Instruction::ParamRef { dest: Value(0), param_idx: 0, ty: IrType::Ptr },
            Instruction::ParamRef { dest: Value(21), param_idx: 1, ty: IrType::I64 },
        ]));
        let mut types = value_types(&func);
        assert_eq!([1, 20, 30, 31].map(|n| types[&n]), [IrType::Ptr, IrType::Ptr, IrType::Ptr, IrType::I64]);
        // An address sum not known as an address is not affine.
        let cls: FxHashMap<u32, Cls> = [(21, Cls::VarInt)].into_iter().collect();
        let aff: FxHashMap<u32, Aff> = [(21, Aff { stride: Some(4), bits: 34 })].into_iter().collect();
        assert_eq!(affine(&add, &cls, &aff, &types).and_then(|a| a.stride), Some(4));
        types.insert(30, IrType::I64);
        assert!(affine(&add, &cls, &aff, &types).is_none());
    }

    #[test]
    fn pointer_stepped_by_an_integer_add_is_taken() {
        let mut func = matvec();
        func.blocks[5].instructions[5] = bin(62, IrBinOp::Add, v(21), Operand::Const(IrConst::I64(4)), IrType::I64);
        assert_eq!(vectorize_function(&mut func, &mut 7), 1);
    }

    #[test]
    fn other_header_phis_are_kept() {
        let c = |n: i64| Operand::Const(IrConst::I64(n));
        let kept = |change: &dyn Fn(&mut IrFunction)| {
            let mut func = matvec();
            change(&mut func);
            assert_eq!(vectorize_function(&mut func, &mut 7), 0);
            assert_eq!(func.blocks.len(), 7);
        };
        // A pointer stepping backwards, by a variable, or from elsewhere.
        kept(&|f| f.blocks[5].instructions[5] = gep(62, 21, c(-4)));
        kept(&|f| f.blocks[5].instructions[5] = gep(62, 21, v(9)));
        kept(&|f| f.blocks[5].instructions[5] = gep(62, 2, c(4)));
        // A second integer.
        kept(&|f| {
            let Instruction::Phi { ty, .. } = &mut f.blocks[1].instructions[1] else { panic!() };
            *ty = IrType::I64;
        });
        // An inner step that is not a power of two.
        kept(&|f| f.blocks[4].instructions[6] = bin(47, IrBinOp::Add, v(31), c(12), IrType::I64));
    }

    #[test]
    fn switch_preheader_is_kept() {
        rejected(|f| {
            f.blocks[0].terminator = Terminator::Switch {
                val: v(1),
                cases: vec![(0, BlockId(1))],
                default: BlockId(6),
                ty: IrType::I32,
            };
        });
    }
}
