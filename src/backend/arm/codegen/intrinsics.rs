//! AArch64 NEON/SIMD intrinsic emission and F128 (quad-precision) soft-float helpers.
//!
//! NEON intrinsics: SSE-equivalent operations via 128-bit NEON instructions.
//! F128: IEEE 754 binary128 via compiler-rt/libgcc soft-float libcalls.

use crate::ir::reexports::{BlockId, CallInfo, Instruction, IntrinsicOp, IrBinOp, IrConst, IrFunction, Operand, Value, VecElem, VecOpKind};
use crate::backend::state::SlotAddr;
use crate::common::fx_hash::{FxHashMap, FxHashSet};
use crate::common::types::{IrType, RiscvFloatClass};
use super::emit::{ARM_VEC_TEMP_EXTRA_REGS, ARM_VEC_TEMP_REGS, ARM_VEC_VAR_REGS};
use super::emit::ArmCodegen;
use crate::backend::call_abi::{CallAbiConfig, CallArgClass, classify_call_args_with_sret};

/// Where vector variables in registers are stored to their save slots and
/// reloaded (vec_vars_live_across), as masks of `1 << reg`: around each
/// instruction that may clobber them, (store, reload), keyed by
/// Instruction address; stores after some writes to them; stores once the
/// prologue has loaded the parameters; and reloads at the start of some
/// blocks, keyed by label.
#[derive(Default)]
pub(super) struct VecSpillPlan {
    pub(super) at_clobber: FxHashMap<usize, (u32, u32)>,
    pub(super) after_write: FxHashMap<usize, u32>,
    pub(super) on_entry: u32,
    pub(super) at_block_start: FxHashMap<u32, u32>,
}

/// Operands of a `VecGatherPair4` or `VecGather4`: (vector size in bytes,
/// destination vector allocas written whole, pointer operands).
type VecGatherParts<'a> = (u8, [Option<u32>; 2], &'a [Operand]);

impl ArmCodegen {
    pub(super) fn emit_neon_binary_128(&mut self, dest_ptr: &Value, args: &[Operand], neon_inst: &str) {
        // Load first 128-bit operand pointer into x0, then load q0
        self.operand_to_x0(&args[0]);
        self.state.emit("    ldr q0, [x0]");
        // Load second 128-bit operand pointer into x1, then load q1
        match &args[1] {
            Operand::Value(v) => {
                if let Some(slot) = self.state.get_slot(v.0) {
                    if self.state.is_alloca(v.0) {
                        self.emit_alloca_addr("x1", v.0, slot.0);
                    } else {
                        self.emit_load_from_sp("x1", slot.0, "ldr");
                    }
                }
            }
            Operand::Const(_) => {
                self.operand_to_x0(&args[1]);
                self.state.emit("    mov x1, x0");
            }
        }
        self.state.emit("    ldr q1, [x1]");
        // Apply the binary NEON operation
        self.state.emit_fmt(format_args!("    {} v0.16b, v0.16b, v1.16b", neon_inst));
        // Store result to dest_ptr
        self.load_ptr_to_reg(dest_ptr, "x0");
        self.state.emit("    str q0, [x0]");
    }

    /// Store a scalar result from x0 (or w0) into the dest stack slot.
    fn store_scalar_dest(&mut self, dest: &Option<Value>, reg: &str) {
        if let Some(d) = dest {
            if let Some(slot) = self.state.get_slot(d.0) {
                self.emit_store_to_sp(reg, slot.0, "str");
            }
        }
    }

    /// A unary float operation, on FP registers: a value's own if it has one.
    fn emit_fp_unary(&mut self, dest: &Option<Value>, args: &[Operand], op_inst: &str, ty: IrType) {
        let Some(dest) = dest else { return };
        let scratch = if ty == IrType::F64 { "d0" } else { "s0" };
        let a = self.float_operand_to_fp_reg(&args[0], ty, scratch);
        let d = self.dest_fp_reg(dest).unwrap_or_else(|| scratch.to_string());
        self.state.emit_fmt(format_args!("    {op_inst} {d}, {a}"));
        self.finish_float_result(dest, &d, ty);
    }

    /// Emit a non-temporal store: load value from args[0], store to dest_ptr.
    fn emit_nontemporal_store(&mut self, dest_ptr: &Option<Value>, args: &[Operand], save_reg: &str, val_reg: &str) {
        if let Some(ptr) = dest_ptr {
            self.operand_to_x0(&args[0]);
            self.state.emit_fmt(format_args!("    mov {}, {}", save_reg, val_reg));
            self.load_ptr_to_reg(ptr, "x0");
            self.state.emit_fmt(format_args!("    str {}, [x0]", save_reg));
        }
    }

    /// Pick the vector variables that can live in a NEON register
    /// (ARM_VEC_VAR_REGS) for the whole function: an 8- or 16-byte local or
    /// parameter (not volatile or over-aligned) that some VecOp uses, or
    /// that is built lane by lane and then read whole (an initializer that
    /// is copied, returned or passed), and whose address never escapes.
    /// Every use of the alloca, or of a constant GEP from it, must be a
    /// whole read or write by a VecOp or Memcpy, a load or store of one
    /// aligned lane of up to 8 bytes, or a call argument passed in a SIMD
    /// register. Calls and other instructions that may clobber v16-v31
    /// spill and reload the register around themselves (spill_vec_vars). A
    /// parameter is loaded into its register once the prologue has stored
    /// it (emit_vec_param_loads).
    ///
    /// Temporaries (`temps`) are not candidates. Returns (alloca ->
    /// register, each variable's (register, size), lane pointer ->
    /// (register, offset), fresh_lane_stores, vec_vars_live_across).
    #[allow(clippy::type_complexity)]
    pub(super) fn assign_vec_var_regs(func: &IrFunction, temps: &FxHashMap<u32, u8>, config: &CallAbiConfig,
                                    const_count: usize)
        -> (FxHashMap<u32, u8>, Vec<(u8, u8)>, FxHashMap<u32, (u8, i64)>, FxHashSet<usize>, VecSpillPlan)
    {
        let none = || (FxHashMap::default(), Vec::new(), FxHashMap::default(), FxHashSet::default(), VecSpillPlan::default());
        let insts = || func.blocks.iter().flat_map(|b| &b.instructions);
        if insts().any(|i| matches!(i, Instruction::InlineAsm { .. })) {
            return none();
        }
        let mut size_of: FxHashMap<u32, i64> = insts()
            .filter_map(|inst| match inst {
                Instruction::Alloca { dest, size: size @ (8 | 16), align, volatile: false, .. }
                    if *align <= 16 && !temps.contains_key(&dest.0) =>
                    Some((dest.0, *size as i64)),
                _ => None,
            })
            .collect();
        if size_of.is_empty() {
            return none();
        }
        // Pointers into a candidate: value -> (alloca, byte offset). GEPs may
        // chain and appear in any block order, so iterate to a fixed point.
        let mut lanes: FxHashMap<u32, (u32, i64)> = size_of.keys().map(|&id| (id, (id, 0))).collect();
        loop {
            let mut changed = false;
            for inst in insts() {
                if let Instruction::GetElementPtr { dest, base, offset: Operand::Const(c), .. } = inst {
                    if let (Some(&(var, off)), Some(k), false) = (lanes.get(&base.0), c.to_i64(), lanes.contains_key(&dest.0)) {
                        lanes.insert(dest.0, (var, off + k));
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        let mut bad: FxHashSet<u32> = FxHashSet::default();
        let mut vec_used: FxHashSet<u32> = FxHashSet::default();
        let mut lane_built: FxHashSet<u32> = FxHashSet::default();
        let mut read_whole: FxHashSet<u32> = FxHashSet::default();
        let lane_ok = |lanes: &FxHashMap<u32, (u32, i64)>, size_of: &FxHashMap<u32, i64>, ptr: u32, ty: IrType| {
            let (var, off) = lanes[&ptr];
            let n = ty.size() as i64;
            matches!(n, 1 | 2 | 4 | 8) && !matches!(ty, IrType::F128 | IrType::I128 | IrType::U128)
                && off >= 0 && off % n == 0 && off + n <= size_of[&var]
        };
        let whole = |lanes: &FxHashMap<u32, (u32, i64)>, size_of: &FxHashMap<u32, i64>, ptr: u32, n: i64| {
            let (var, off) = lanes[&ptr];
            off == 0 && size_of[&var] == n
        };
        for inst in insts() {
            let mut reject = |id: u32| {
                if let Some(&(var, _)) = lanes.get(&id) {
                    bad.insert(var);
                }
            };
            match inst {
                Instruction::Load { ptr, ty, .. } if lanes.contains_key(&ptr.0) => {
                    if !lane_ok(&lanes, &size_of, ptr.0, *ty) {
                        reject(ptr.0);
                    }
                }
                Instruction::Store { val, ptr, ty, .. } => {
                    if let Operand::Value(v) = val {
                        reject(v.0);
                    }
                    if lanes.contains_key(&ptr.0) {
                        if lane_ok(&lanes, &size_of, ptr.0, *ty) {
                            lane_built.insert(lanes[&ptr.0].0);
                        } else {
                            reject(ptr.0);
                        }
                    }
                }
                Instruction::GetElementPtr { base, offset, .. } => {
                    if !matches!(offset, Operand::Const(_)) {
                        reject(base.0);
                    }
                    if let Operand::Value(v) = offset {
                        reject(v.0);
                    }
                }
                Instruction::Intrinsic { op: IntrinsicOp::VecOp { bytes, splat, .. }, dest_ptr, args, .. } => {
                    for (i, arg) in args.iter().enumerate() {
                        if let Operand::Value(v) = arg {
                            if lanes.contains_key(&v.0) {
                                if splat & (1 << i) == 0 && whole(&lanes, &size_of, v.0, *bytes as i64) {
                                    vec_used.insert(lanes[&v.0].0);
                                } else {
                                    reject(v.0);
                                }
                            }
                        }
                    }
                    if let Some(d) = dest_ptr {
                        if lanes.contains_key(&d.0) {
                            if whole(&lanes, &size_of, d.0, *bytes as i64) {
                                vec_used.insert(lanes[&d.0].0);
                            } else {
                                reject(d.0);
                            }
                        }
                    }
                }
                // A gather writes its destinations whole; its pointer
                // operands are addresses to load from (a candidate there
                // escapes).
                _ if Self::vec_gather_parts(inst).is_some() => {
                    let Some((bytes, dests, ptrs)) = Self::vec_gather_parts(inst) else { continue };
                    for d in dests.into_iter().flatten() {
                        if lanes.contains_key(&d) {
                            if whole(&lanes, &size_of, d, bytes as i64) {
                                vec_used.insert(lanes[&d].0);
                            } else {
                                reject(d);
                            }
                        }
                    }
                    for p in ptrs {
                        if let Operand::Value(v) = p {
                            reject(v.0);
                        }
                    }
                }
                Instruction::Memcpy { dest, src, size } => {
                    for p in [dest.0, src.0] {
                        if lanes.contains_key(&p) && !whole(&lanes, &size_of, p, *size as i64) {
                            reject(p);
                        }
                    }
                    if lanes.contains_key(&src.0) {
                        read_whole.insert(lanes[&src.0].0);
                    }
                }
                // A variable passed whole in a SIMD register (see
                // emit_call_struct_byval_reg_args); anything else escapes.
                // Not with F128 arguments: converting those calls out after
                // the variables are spilled, which may clobber them.
                Instruction::Call { info, .. } | Instruction::CallIndirect { info, .. } => {
                    if let Instruction::CallIndirect { func_ptr: Operand::Value(v), .. } = inst {
                        reject(v.0);
                    }
                    let classes = classify_call_args_with_sret(&info.args, &info.arg_types, &info.struct_arg_sizes,
                        &info.struct_arg_aligns, &info.struct_arg_classes, &info.struct_arg_riscv_float_classes,
                        info.is_variadic, config, info.is_sret && config.sret_uses_dedicated_reg);
                    let has_f128 = info.arg_types.contains(&IrType::F128);
                    for (i, arg) in info.args.iter().enumerate() {
                        let Operand::Value(v) = arg else { continue };
                        if !lanes.contains_key(&v.0) {
                            continue;
                        }
                        // On Darwin a variadic argument goes on the stack whatever its
                        // class (emit_call): a one-double HFA kept in a register was
                        // passed from memory never written.
                        let unnamed = info.is_variadic && config.variadic_args_on_stack && i >= info.num_fixed_args;
                        let one_reg_hfa = !unnamed
                            && matches!(classes.get(i), Some(CallArgClass::StructHfaReg { count: 1, .. }));
                        let in_reg = one_reg_hfa
                            && !(info.is_sret && i == 0) && !has_f128
                            && size_of.contains_key(&v.0)
                            && info.struct_arg_sizes.get(i) == Some(&Some(size_of[&v.0] as usize));
                        if in_reg {
                            read_whole.insert(v.0);
                        } else {
                            reject(v.0);
                        }
                    }
                }
                Instruction::Alloca { .. } => {}
                other => other.for_each_used_value(|id| reject(id)),
            }
        }
        for block in &func.blocks {
            block.terminator.for_each_used_value(|id| {
                if let Some(&(var, _)) = lanes.get(&id) {
                    bad.insert(var);
                }
            });
        }
        size_of.retain(|id, _| {
            (vec_used.contains(id) || lane_built.contains(id) && read_whole.contains(id)) && !bad.contains(id)
        });
        // Variables a VecOp uses come first, the most used of them first; the
        // initializer-only ones get what is left after `const_count` hoisted
        // constant broadcasts.
        let mut use_count: FxHashMap<u32, u32> = FxHashMap::default();
        for inst in insts() {
            if !matches!(inst, Instruction::Alloca { .. } | Instruction::GetElementPtr { .. }) {
                inst.for_each_used_value(|v| {
                    if let Some(&(var, _)) = lanes.get(&v) {
                        *use_count.entry(var).or_insert(0) += 1;
                    }
                });
            }
        }
        let mut vars: Vec<(bool, std::cmp::Reverse<u32>, u32, i64)> = size_of.iter()
            .map(|(&id, &size)| (!vec_used.contains(&id), std::cmp::Reverse(use_count.get(&id).copied().unwrap_or(0)), id, size))
            .collect();
        vars.sort_unstable();
        let primary = vars.iter().filter(|v| !v.0).count();
        // Not the registers temporaries took (ARM_VEC_TEMP_EXTRA_REGS).
        let free: Vec<u8> = ARM_VEC_VAR_REGS.iter().copied().filter(|r| !temps.values().any(|t| t == r)).collect();
        let limit = primary.max(free.len().saturating_sub(const_count));
        let mut regs = FxHashMap::default();
        let mut var_list = Vec::new();
        for ((_, _, id, size), &reg) in vars.into_iter().zip(free.iter()).take(limit) {
            regs.insert(id, reg);
            var_list.push((reg, size as u8));
        }
        let fresh = Self::fresh_lane_stores(func, &lanes, &size_of, &regs);
        let spills = Self::vec_vars_live_across(func, &lanes, &regs, &fresh);
        let lane_regs = lanes.into_iter()
            .filter_map(|(ptr, (var, off))| regs.get(&var).map(|&r| (ptr, (r, off))))
            .collect();
        (regs, var_list, lane_regs, fresh, spills)
    }

    /// Where to store register variables to their save slots and reload
    /// them, as masks of `1 << reg` (VecSpillPlan). Around an instruction
    /// that may clobber them, a variable live after it is stored only if
    /// it may have changed since its slot was last written, and reloaded
    /// only if a use follows before the next clobber (a store there counts
    /// as one); otherwise that clobber reloads it, or a loop exit whose
    /// slot for it is current. To keep stores out of loops, a variable is
    /// also stored after the last write to it in each block outside any
    /// loop, and a parameter once loaded, where a clobber that finds it
    /// live may follow before it is written again. A whole
    /// write, or a fresh lane store, starts a new value; other lane stores
    /// keep the remaining lanes, so they count as uses.
    fn vec_vars_live_across(func: &IrFunction, lanes: &FxHashMap<u32, (u32, i64)>,
                            regs: &FxHashMap<u32, u8>, fresh: &FxHashSet<usize>) -> VecSpillPlan {
        let bit = |id: u32| lanes.get(&id).and_then(|l| regs.get(&l.0)).map_or(0u32, |&r| 1 << r);
        let key = |inst: &Instruction| inst as *const Instruction as usize;
        // The variables a gather writes (whole, reading none).
        let gathered = |inst: &Instruction| -> u32 {
            Self::vec_gather_parts(inst)
                .map_or(0, |(_, dests, _)| dests.into_iter().flatten().fold(0, |m, d| m | bit(d)))
        };
        // The variables an instruction writes, in whole or in part.
        let writes = |inst: &Instruction| -> u32 {
            match inst {
                Instruction::Store { ptr, .. } => bit(ptr.0),
                Instruction::Intrinsic { op: IntrinsicOp::VecOp { .. }, dest_ptr, .. } => dest_ptr.map_or(0, |d| bit(d.0)),
                Instruction::Memcpy { dest, .. } => bit(dest.0),
                _ => gathered(inst),
            }
        };
        // (uses, defs) of one instruction.
        let effect = |inst: &Instruction| -> (u32, u32) {
            match inst {
                Instruction::Load { ptr, .. } => (bit(ptr.0), 0),
                Instruction::Store { ptr, .. } if fresh.contains(&(inst as *const Instruction as usize)) => (0, bit(ptr.0)),
                Instruction::Store { ptr, .. } => (bit(ptr.0), 0),
                Instruction::Intrinsic { op: IntrinsicOp::VecOp { .. }, dest_ptr, args, .. } => {
                    let uses = args.iter().fold(0, |m, a| m | if let Operand::Value(v) = a { bit(v.0) } else { 0 });
                    (uses, dest_ptr.map_or(0, |d| bit(d.0)))
                }
                Instruction::Memcpy { dest, src, .. } => (bit(src.0), bit(dest.0)),
                Instruction::Call { info, .. } | Instruction::CallIndirect { info, .. } => {
                    (info.args.iter().fold(0, |m, a| m | if let Operand::Value(v) = a { bit(v.0) } else { 0 }), 0)
                }
                _ => (0, gathered(inst)),
            }
        };
        let live = Self::live_after_clobbers(func, effect, &[]).1;
        let spilled = live.values().fold(0u32, |m, &l| m | l);
        let mut plan = VecSpillPlan::default();
        if spilled == 0 {
            // Nothing to store or reload around any clobber. (A clobber
            // missing from at_clobber would store and reload everything.)
            plan.at_clobber = live.keys().map(|&k| (k, (0, 0))).collect();
            return plan;
        }
        let index: FxHashMap<u32, usize> = func.blocks.iter().enumerate().map(|(i, b)| (b.label.0, i)).collect();
        let succs: Vec<Vec<usize>> = func.blocks.iter()
            .map(|b| crate::backend::liveness::terminator_targets(&b.terminator).iter()
                .filter_map(|t| index.get(t).copied()).collect())
            .collect();
        // Variables some clobber that finds them live may be reached by
        // before they are written again, at each block's start, backward:
        // only then is storing one early of any use.
        let wanted_before = |wanted: u32, inst: &Instruction| {
            (wanted & !writes(inst)) | live.get(&key(inst)).copied().unwrap_or(0)
        };
        let mut wanted_in = vec![0u32; func.blocks.len()];
        loop {
            let mut changed = false;
            for (b, block) in func.blocks.iter().enumerate().rev() {
                let out = succs[b].iter().fold(0, |m, &s| m | wanted_in[s]);
                let inn = block.instructions.iter().rev().fold(out, wanted_before);
                if inn != wanted_in[b] {
                    wanted_in[b] = inn;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        plan.on_entry = func.param_alloca_values.iter().fold(0, |m, p| m | bit(p.0))
            & spilled & wanted_in.first().copied().unwrap_or(0);
        let (in_loop, exits) = Self::loop_blocks(func);
        for (b, block) in func.blocks.iter().enumerate().filter(|&(b, _)| !in_loop[b]) {
            // After the last write to each variable in the block, if a
            // clobber that finds it live may follow.
            let mut later = 0u32;
            let mut wanted = succs[b].iter().fold(0, |m, &s| m | wanted_in[s]);
            for inst in block.instructions.iter().rev() {
                let w = writes(inst) & spilled & !later & wanted;
                later |= writes(inst);
                if w != 0 {
                    plan.after_write.insert(key(inst), w);
                }
                wanted = wanted_before(wanted, inst);
            }
        }
        // Variables that may differ from their save slot, forward.
        let mut stores: FxHashMap<usize, u32> = FxHashMap::default();
        let mut dirty_in = vec![0u32; func.blocks.len()];
        if let Some(d) = dirty_in.first_mut() {
            *d = !plan.on_entry;
        }
        loop {
            let mut changed = false;
            for (b, block) in func.blocks.iter().enumerate() {
                let mut dirty = dirty_in[b];
                for inst in &block.instructions {
                    if let Some(&l) = live.get(&key(inst)) {
                        stores.insert(key(inst), dirty & l);
                        dirty &= !l;
                    }
                    dirty |= writes(inst);
                    dirty &= !plan.after_write.get(&key(inst)).copied().unwrap_or(0);
                }
                for &s in &succs[b] {
                    if dirty_in[s] | dirty != dirty_in[s] {
                        dirty_in[s] |= dirty;
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        // Registers read before the next clobber (or stored by it), backward:
        // a clobber leaves nothing live in a register before it but its
        // arguments and the variables it stores. Loop exits reload the
        // variables whose slots are current there, so a clobber in the loop
        // need not reload them for uses after it.
        let reg_effect = |inst: &Instruction| -> (u32, u32) {
            match stores.get(&key(inst)) {
                Some(&s) => (effect(inst).0 | s, u32::MAX),
                None => effect(inst),
            }
        };
        let loaded: Vec<u32> = exits.iter().zip(&dirty_in).map(|(&e, &d)| if e { spilled & !d } else { 0 }).collect();
        let (_, reloads, at_block) = Self::live_after_clobbers(func, reg_effect, &loaded);
        let invalid = Self::invalid_at_starts(func, spilled, 0, &reloads, |i| effect(i).1, &at_block);
        plan.at_block_start = Self::keep_needed_loads(at_block, &invalid);
        plan.at_clobber = stores.into_iter().map(|(k, s)| (k, (s, reloads.get(&k).copied().unwrap_or(0)))).collect();
        plan
    }

    /// Block-start loads of registers that may not hold their value there
    /// (invalid_at_starts). Dropping the others changes nothing else: on
    /// every path to the block, the register already holds the value.
    fn keep_needed_loads(loads: FxHashMap<u32, u32>, invalid: &FxHashMap<u32, u32>) -> FxHashMap<u32, u32> {
        loads.into_iter()
            .map(|(label, m)| (label, m & invalid.get(&label).copied().unwrap_or(u32::MAX)))
            .filter(|&(_, m)| m != 0)
            .collect()
    }

    /// Whether each block may be in a loop (a block some later block
    /// branches back to, or that branches back itself, and those between),
    /// and whether it is the exit of a loop that may clobber v16-v31 (an
    /// instruction in it does): a block branched to from inside such a
    /// loop, not in it and not a loop header itself. Loads at a loop exit
    /// run once per pass through the loop rather than once per iteration.
    fn loop_blocks(func: &IrFunction) -> (Vec<bool>, Vec<bool>) {
        let n = func.blocks.len();
        let index: FxHashMap<u32, usize> = func.blocks.iter().enumerate().map(|(i, b)| (b.label.0, i)).collect();
        let succs: Vec<Vec<usize>> = func.blocks.iter()
            .map(|b| crate::backend::liveness::terminator_targets(&b.terminator).iter()
                .filter_map(|t| index.get(t).copied()).collect())
            .collect();
        // Clobbering blocks before each index.
        let mut clobbers = vec![0usize; n + 1];
        for (b, block) in func.blocks.iter().enumerate() {
            clobbers[b + 1] = clobbers[b] + block.instructions.iter().any(Self::clobbers_vec_regs) as usize;
        }
        let mut in_loop = vec![false; n];
        let mut header = vec![false; n];
        let mut loops = Vec::new();
        for (j, ss) in succs.iter().enumerate() {
            for &k in ss.iter().filter(|&&k| k <= j) {
                header[k] = true;
                in_loop[k..=j].iter_mut().for_each(|b| *b = true);
                if clobbers[j + 1] > clobbers[k] {
                    loops.push((k, j));
                }
            }
        }
        let mut exit = vec![false; n];
        for (p, ss) in succs.iter().enumerate() {
            for &b in ss.iter().filter(|&&b| b != 0 && !header[b]) {
                if loops.iter().any(|&(k, j)| (k..=j).contains(&p) && !(k..=j).contains(&b)) {
                    exit[b] = true;
                }
            }
        }
        (in_loop, exit)
    }

    /// The registers among `tracked` that may not hold their value at
    /// each block's start (by label), before its loads (`loads`, by label):
    /// those not built on entry (`entry_invalid`), and those a clobbering
    /// instruction does not reload (`reloads`, by Instruction address),
    /// until written (`defs`) or loaded.
    fn invalid_at_starts(func: &IrFunction, tracked: u32, entry_invalid: u32, reloads: &FxHashMap<usize, u32>,
                         defs: impl Fn(&Instruction) -> u32, loads: &FxHashMap<u32, u32>) -> FxHashMap<u32, u32> {
        let index: FxHashMap<u32, usize> = func.blocks.iter().enumerate().map(|(i, b)| (b.label.0, i)).collect();
        let mut start = vec![0u32; func.blocks.len()];
        if let Some(s) = start.first_mut() {
            *s = entry_invalid;
        }
        loop {
            let mut changed = false;
            for (b, block) in func.blocks.iter().enumerate() {
                let mut invalid = start[b] & !loads.get(&block.label.0).copied().unwrap_or(0);
                for inst in &block.instructions {
                    if let Some(&r) = reloads.get(&(inst as *const Instruction as usize)) {
                        invalid |= tracked & !r;
                    }
                    invalid &= !defs(inst);
                }
                for t in crate::backend::liveness::terminator_targets(&block.terminator) {
                    if let Some(&s) = index.get(&t) {
                        if start[s] | invalid != start[s] {
                            start[s] |= invalid;
                            changed = true;
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
        func.blocks.iter().zip(start).map(|(b, s)| (b.label.0, s)).collect()
    }

    /// Backward liveness of register masks, given each instruction's (uses,
    /// defs) and the registers loaded at each block's start (`loaded`, by
    /// block index), which nothing before needs to keep: the mask live on
    /// entry to the function, the mask live after each instruction that
    /// may clobber v16-v31 (keyed by Instruction address), and of those
    /// loaded at each block's start the ones read (by block label).
    fn live_after_clobbers(func: &IrFunction, effect: impl Fn(&Instruction) -> (u32, u32), loaded: &[u32])
        -> (u32, FxHashMap<usize, u32>, FxHashMap<u32, u32>)
    {
        let index: FxHashMap<u32, usize> = func.blocks.iter().enumerate().map(|(i, b)| (b.label.0, i)).collect();
        let succs: Vec<Vec<usize>> = func.blocks.iter()
            .map(|b| crate::backend::liveness::terminator_targets(&b.terminator).iter()
                .filter_map(|t| index.get(t).copied()).collect())
            .collect();
        let step = |live: u32, inst: &Instruction| {
            let (uses, defs) = effect(inst);
            (live & !defs) | uses
        };
        let loaded_at = |b: usize| loaded.get(b).copied().unwrap_or(0);
        // Live at each block's start, before its loads.
        let mut start = vec![0u32; func.blocks.len()];
        loop {
            let mut changed = false;
            for (b, block) in func.blocks.iter().enumerate().rev() {
                let out = succs[b].iter().fold(0, |m, &s| m | start[s] & !loaded_at(s));
                let inn = block.instructions.iter().rev().fold(out, step);
                if inn != start[b] {
                    start[b] = inn;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        let mut spills = FxHashMap::default();
        for (b, block) in func.blocks.iter().enumerate() {
            let mut live = succs[b].iter().fold(0, |m, &s| m | start[s] & !loaded_at(s));
            for inst in block.instructions.iter().rev() {
                if Self::clobbers_vec_regs(inst) {
                    spills.insert(inst as *const Instruction as usize, live);
                }
                live = step(live, inst);
            }
        }
        let at_block = func.blocks.iter().enumerate()
            .map(|(b, block)| (block.label.0, start[b] & loaded_at(b)))
            .filter(|&(_, m)| m != 0)
            .collect();
        (start.first().copied().unwrap_or(0), spills, at_block)
    }

    /// Which hoisted constant broadcasts (vec_consts) to build on entry,
    /// after each instruction that may clobber them (by Instruction
    /// address) and at the start of each loop exit (by block label), as
    /// masks of `1 << reg`: those some vector op reads before the next
    /// clobber or loop exit, which rebuild the others if needed again. (A
    /// loop that calls a function then rebuilds only the constants it uses
    /// itself, not those of other loops in the function.)
    pub(super) fn vec_const_rebuilds(func: &IrFunction, consts: &[(IrConst, VecElem, u8, u8)])
        -> (u32, FxHashMap<usize, u32>, FxHashMap<u32, u32>)
    {
        let all = consts.iter().fold(0u32, |m, c| m | 1 << c.3);
        let effect = |inst: &Instruction| -> (u32, u32) {
            match inst {
                Instruction::Intrinsic { op: IntrinsicOp::VecOp { elem, bytes, .. }, args, .. } => {
                    let uses = args.iter().fold(0, |m, a| {
                        let Operand::Const(c) = a else { return m };
                        let Some(bits) = Self::splat_bits(c, *elem) else { return m };
                        consts.iter()
                            .filter(|(k, e, b, _)| e == elem && b == bytes && Self::splat_bits(k, *e) == Some(bits))
                            .fold(m, |m, c| m | 1 << c.3)
                    });
                    (uses, 0)
                }
                _ if Self::clobbers_vec_regs(inst) => (0, all),
                _ => (0, 0),
            }
        };
        let loaded: Vec<u32> = Self::loop_blocks(func).1.iter().map(|&e| if e { all } else { 0 }).collect();
        let (entry, rebuilds, at_block) = Self::live_after_clobbers(func, effect, &loaded);
        let invalid = Self::invalid_at_starts(func, all, all & !entry, &rebuilds, |_| 0, &at_block);
        (entry, rebuilds, Self::keep_needed_loads(at_block, &invalid))
    }

    /// The lane stores that start initializing a register variable: every
    /// other byte of it is stored, in the same block, before anything reads
    /// it, so the store may write the whole register, which breaks the
    /// dependency on its old contents. Keyed by Instruction address (see
    /// vec_before_instruction).
    fn fresh_lane_stores(func: &IrFunction, lanes: &FxHashMap<u32, (u32, i64)>,
                         size_of: &FxHashMap<u32, i64>, regs: &FxHashMap<u32, u8>) -> FxHashSet<usize> {
        let var_of = |id: u32| lanes.get(&id).map(|l| l.0).filter(|v| regs.contains_key(v));
        let mut fresh = FxHashSet::default();
        for block in &func.blocks {
            let insts = &block.instructions;
            for (i, inst) in insts.iter().enumerate() {
                let Instruction::Store { ptr, .. } = inst else { continue };
                let Some(var) = var_of(ptr.0) else { continue };
                let full = (1u32 << size_of[&var]) - 1;
                let mut covered = 0u32;
                for later in &insts[i..] {
                    let mut reads = false;
                    match later {
                        Instruction::Store { ptr, ty, val, .. } if var_of(ptr.0) == Some(var) => {
                            if let Operand::Value(v) = val {
                                reads = var_of(v.0) == Some(var);
                            }
                            covered |= ((1u32 << ty.size()) - 1) << lanes[&ptr.0].1;
                        }
                        Instruction::GetElementPtr { .. } => {}
                        other => other.for_each_used_value(|id| reads |= var_of(id) == Some(var)),
                    }
                    if reads || covered == full {
                        break;
                    }
                }
                if covered == full {
                    fresh.insert(inst as *const Instruction as usize);
                }
            }
        }
        fresh
    }

    /// Float loads of lane 0 of a vector in a register (vec_lanes) whose only
    /// use is a float add, sub, mul or div right after: that op can read the
    /// register's low lane as a scalar (s28 of v28), so the load needs no dup.
    pub(super) fn lane0_aliases(&self, func: &IrFunction) -> FxHashMap<u32, String> {
        let mut aliases = FxHashMap::default();
        if self.vec_lanes.is_empty() {
            return aliases;
        }
        let mut uses: FxHashMap<u32, usize> = FxHashMap::default();
        for block in &func.blocks {
            for inst in &block.instructions {
                inst.for_each_used_value(|v| *uses.entry(v).or_default() += 1);
            }
            block.terminator.for_each_used_value(|v| *uses.entry(v).or_default() += 2);
        }
        for block in &func.blocks {
            for pair in block.instructions.windows(2) {
                let Instruction::Load { dest, ptr, ty: ty @ (IrType::F32 | IrType::F64), volatile: false, .. } = &pair[0] else { continue };
                let Some(&(reg, 0)) = self.vec_lanes.get(&ptr.0) else { continue };
                let reads = matches!(&pair[1], Instruction::BinOp {
                    op: IrBinOp::Add | IrBinOp::Sub | IrBinOp::Mul | IrBinOp::SDiv, lhs, rhs, ty: t, ..
                } if t == ty && [lhs, rhs].iter().any(|o| matches!(o, Operand::Value(v) if v == dest)));
                if reads && uses.get(&dest.0) == Some(&1) {
                    aliases.insert(dest.0, format!("{}{}", if *ty == IrType::F32 { 's' } else { 'd' }, reg));
                }
            }
        }
        aliases
    }

    /// Before an instruction: emit the lane loads and stores, GEPs and
    /// copies that involve a vector variable (returns true when the
    /// instruction is fully handled), and spill vector variables ahead of
    /// anything that may clobber their registers.
    pub(super) fn vec_before_instruction(&mut self, inst: &Instruction) -> bool {
        if self.vec_vars.is_empty() && self.vec_consts.is_empty() && self.vec_lanes.is_empty() {
            return false;
        }
        match inst {
            Instruction::GetElementPtr { dest, .. } if self.vec_lanes.contains_key(&dest.0) => true,
            // Read by the next op straight from the vector register.
            Instruction::Load { dest, .. } if self.vec_lane0_alias.contains_key(&dest.0) => true,
            Instruction::Load { dest, ptr, ty, .. } if self.vec_lanes.contains_key(&ptr.0) => {
                let (reg, off) = self.vec_lanes[&ptr.0];
                let n = ty.size() as i64;
                let (lane, idx) = (Self::lane_suffix(n), off / n);
                if matches!(ty, IrType::F32 | IrType::F64) {
                    // Straight into the float's register (dup is mov's
                    // scalar form), not through x0.
                    let f32 = *ty == IrType::F32;
                    let fp = self.dest_fp_reg(dest).unwrap_or_else(|| (if f32 { "s0" } else { "d0" }).to_string());
                    self.state.emit_fmt(format_args!("    dup {}, v{}.{}[{}]", fp, reg, lane, idx));
                    self.finish_float_result(dest, &fp, *ty);
                    return true;
                }
                match ty {
                    IrType::I8 | IrType::I16 => {
                        self.state.emit_fmt(format_args!("    umov w0, v{}.{}[{}]", reg, lane, idx));
                        let ext = if n == 1 { "sxtb" } else { "sxth" };
                        self.state.emit_fmt(format_args!("    {} x0, w0", ext));
                    }
                    IrType::I32 => {
                        self.state.emit_fmt(format_args!("    umov w0, v{}.s[{}]", reg, idx));
                        self.state.emit("    sxtw x0, w0");
                    }
                    _ if n == 8 => self.state.emit_fmt(format_args!("    umov x0, v{}.d[{}]", reg, idx)),
                    _ => self.state.emit_fmt(format_args!("    umov w0, v{}.{}[{}]", reg, lane, idx)),
                }
                self.store_x0_to(dest);
                true
            }
            Instruction::Store { val, ptr, ty, .. } if self.vec_lanes.contains_key(&ptr.0) => {
                let (reg, off) = self.vec_lanes[&ptr.0];
                let n = ty.size() as i64;
                self.operand_to_x0(val);
                let gpr = if n == 8 { "x0" } else { "w0" };
                if self.vec_fresh_stores.contains(&(inst as *const Instruction as usize)) {
                    // The rest is stored before it is read: broadcast.
                    let arr = match n { 1 => "16b", 2 => "8h", 4 => "4s", _ => "2d" };
                    self.state.emit_fmt(format_args!("    dup v{reg}.{arr}, {gpr}"));
                } else {
                    self.state.emit_fmt(format_args!("    ins v{}.{}[{}], {}", reg, Self::lane_suffix(n), off / n, gpr));
                }
                self.store_written_vec_vars(inst);
                true
            }
            _ => {
                if Self::clobbers_vec_regs(inst) {
                    let (store, _) = self.vec_spill_masks(inst);
                    self.spill_vec_vars(store, "str");
                }
                false
            }
        }
    }

    /// After an instruction: reload the vector variables spilled before it,
    /// or store those it wrote (VecSpillPlan).
    pub(super) fn vec_after_instruction(&mut self, inst: &Instruction) {
        if Self::clobbers_vec_regs(inst) {
            let (_, reload) = self.vec_spill_masks(inst);
            self.spill_vec_vars(reload, "ldr");
            let rebuild = self.vec_const_rebuilds.get(&(inst as *const Instruction as usize)).copied().unwrap_or(u32::MAX);
            self.emit_vec_consts(rebuild);
        }
        self.store_written_vec_vars(inst);
    }

    /// At a block's start: the reloads and constant rebuilds of a loop exit.
    pub(super) fn vec_block_start(&mut self, label: BlockId) {
        if let Some(&mask) = self.vec_spills.at_block_start.get(&label.0) {
            self.spill_vec_vars(mask, "ldr");
        }
        if let Some(&mask) = self.vec_const_block_rebuilds.get(&label.0) {
            self.emit_vec_consts(mask);
        }
    }

    /// The (store, reload) masks around a clobbering instruction.
    fn vec_spill_masks(&self, inst: &Instruction) -> (u32, u32) {
        self.vec_spills.at_clobber.get(&(inst as *const Instruction as usize)).copied().unwrap_or((u32::MAX, u32::MAX))
    }

    fn store_written_vec_vars(&mut self, inst: &Instruction) {
        if let Some(&mask) = self.vec_spills.after_write.get(&(inst as *const Instruction as usize)) {
            self.spill_vec_vars(mask, "str");
        }
    }

    /// Store (`str`) or reload (`ldr`) the register of every vector
    /// variable in `mask` (`1 << reg`) to or from its save slot.
    fn spill_vec_vars(&mut self, mask: u32, instr: &str) {
        for (reg, size, offset) in self.vec_vars.clone() {
            if mask & (1 << reg) == 0 {
                continue;
            }
            let width = if size == 16 { "q" } else { "d" };
            if instr == "str" {
                self.emit_store_to_sp(&format!("{width}{reg}"), offset, instr);
            } else {
                self.emit_load_from_sp(&format!("{width}{reg}"), offset, instr);
            }
        }
    }

    fn lane_suffix(n: i64) -> &'static str {
        match n { 1 => "b", 2 => "h", 4 => "s", _ => "d" }
    }

    /// Pick the vector temporaries that can live in a NEON register
    /// (ARM_VEC_TEMP_REGS) instead of their stack slot: an 8- or 16-byte
    /// alloca written by exactly one VecOp and afterwards only read, whole,
    /// by VecOps or a Memcpy in the same block, with nothing in between that
    /// could call out or use v28-v31 (clobbers_vec_regs). Its slot is then never written or read. Registers are assigned
    /// greedily by live range within each block.
    /// A temporary whose only use is a whole copy into a register variable
    /// (`v = a & b`: VecOp into T, then Memcpy V <- T) can live in the
    /// variable's register when nothing between the two reads or writes the
    /// variable: the VecOp then writes the variable directly and the copy
    /// becomes a move of the register to itself, which emits nothing. (The
    /// VecOp may read the variable too: each op reads its operands before
    /// writing its result.)
    pub(super) fn fold_vec_temp_copies(func: &IrFunction, temps: &mut FxHashMap<u32, u8>,
                                       vars: &FxHashMap<u32, u8>, lanes: &FxHashMap<u32, (u8, i64)>) {
        let reg_of = |id: u32| vars.get(&id).copied().or_else(|| lanes.get(&id).map(|l| l.0));
        let mut use_count: FxHashMap<u32, usize> = FxHashMap::default();
        for block in &func.blocks {
            for inst in &block.instructions {
                inst.for_each_used_value(|id| {
                    if temps.contains_key(&id) {
                        *use_count.entry(id).or_default() += 1;
                    }
                });
            }
            block.terminator.for_each_used_value(|id| {
                if temps.contains_key(&id) {
                    *use_count.entry(id).or_default() += 2;
                }
            });
        }
        for block in &func.blocks {
            let insts = &block.instructions;
            for (p, inst) in insts.iter().enumerate() {
                // What it produces: a VecOp's result, or a gather's one or
                // two (which need no particular registers, unlike ld2's).
                let produced = match inst {
                    Instruction::Intrinsic { op: IntrinsicOp::VecOp { .. }, dest_ptr: Some(t), .. } => [Some(t.0), None],
                    _ => match Self::vec_gather_parts(inst) {
                        Some((_, dests, _)) if dests[0] != dests[1] => dests,
                        _ => continue,
                    },
                };
                for t in produced.into_iter().flatten() {
                    // Producer and copy are its only two uses.
                    if !temps.contains_key(&t) || use_count.get(&t) != Some(&2) {
                        continue;
                    }
                    let Some(q) = (p + 1..insts.len()).find(|&q| insts[q].used_values().contains(&t)) else { continue };
                    let Instruction::Memcpy { dest: v, src, .. } = &insts[q] else { continue };
                    let Some(reg) = vars.get(&v.0).copied() else { continue };
                    if src.0 != t {
                        continue;
                    }
                    let touches = |i: &Instruction| {
                        let mut hit = false;
                        i.for_each_used_value(|id| hit |= reg_of(id) == Some(reg));
                        hit || i.dest().is_some_and(|d| reg_of(d.0) == Some(reg))
                    };
                    if insts[p + 1..q].iter().any(touches) {
                        continue;
                    }
                    temps.insert(t, reg);
                }
            }
        }
    }

    /// Vector Not results that one And reads and nothing else: the And can
    /// compute `a & ~s` as `bic` from the Not's source `s` directly, if `s`
    /// is in a register that no instruction between the two writes (only
    /// vector ops writing other registers may come between). Returns
    /// Not result -> its source.
    pub(super) fn fold_vec_nots(func: &IrFunction, regs: &FxHashMap<u32, u8>,
                                lanes: &FxHashMap<u32, (u8, i64)>) -> FxHashMap<u32, u32> {
        let mut folds = FxHashMap::default();
        let mut use_count: FxHashMap<u32, usize> = FxHashMap::default();
        for block in &func.blocks {
            for inst in &block.instructions {
                inst.for_each_used_value(|id| *use_count.entry(id).or_default() += 1);
            }
            block.terminator.for_each_used_value(|id| *use_count.entry(id).or_default() += 2);
        }
        let reg_of = |id: u32| regs.get(&id).copied().or_else(|| lanes.get(&id).filter(|l| l.1 == 0).map(|l| l.0));
        for block in &func.blocks {
            let insts = &block.instructions;
            for (p, inst) in insts.iter().enumerate() {
                let Instruction::Intrinsic { op: IntrinsicOp::VecOp { op: VecOpKind::Not, .. }, dest_ptr: Some(t), args, .. } = inst
                    else { continue };
                let [Operand::Value(src)] = args[..] else { continue };
                let Some(src_reg) = regs.get(&src.0).copied() else { continue };
                if !regs.contains_key(&t.0) || use_count.get(&t.0) != Some(&2) {
                    continue;
                }
                let Some(q) = (p + 1..insts.len()).find(|&q| insts[q].used_values().contains(&t.0)) else { continue };
                let reads_t = matches!(&insts[q], Instruction::Intrinsic {
                    op: IntrinsicOp::VecOp { op: VecOpKind::And, splat: 0, .. }, args, ..
                } if args.iter().filter(|a| matches!(a, Operand::Value(v) if *v == *t)).count() == 1);
                let untouched = insts[p + 1..q].iter().all(|i| matches!(i,
                    Instruction::Intrinsic { op: IntrinsicOp::VecOp { .. }, dest_ptr: Some(d), .. }
                        if reg_of(d.0).is_some_and(|r| r != src_reg)));
                if reads_t && untouched {
                    folds.insert(t.0, src.0);
                }
            }
        }
        folds
    }

    /// Bitwise selects `(x & m) | (y & ~m)`: an Or of two Ands, read only by
    /// it, one with m and one folded with ~m (fold_vec_nots), in either
    /// order. The Or then selects in one instruction (bsl/bit/bif) and the
    /// Ands emit nothing. x, y and m must be unchanged from the first And to
    /// the Or: in registers only vector ops writing other registers may come
    /// between, in memory only vector ops with register results. Returns Or
    /// result -> (x, y, m), and the Ands' results.
    pub(super) fn fold_vec_selects(func: &IrFunction, regs: &FxHashMap<u32, u8>, lanes: &FxHashMap<u32, (u8, i64)>,
                                   not_folds: &FxHashMap<u32, u32>) -> (FxHashMap<u32, (u32, u32, u32)>, FxHashSet<u32>) {
        let mut selects = FxHashMap::default();
        let mut parts = FxHashSet::default();
        let mut use_count: FxHashMap<u32, usize> = FxHashMap::default();
        for block in &func.blocks {
            for inst in &block.instructions {
                inst.for_each_used_value(|id| *use_count.entry(id).or_default() += 1);
            }
            block.terminator.for_each_used_value(|id| *use_count.entry(id).or_default() += 2);
        }
        let reg_of = |id: u32| regs.get(&id).copied().or_else(|| lanes.get(&id).filter(|l| l.1 == 0).map(|l| l.0));
        let vec_op = |i: &Instruction| match i {
            Instruction::Intrinsic { op: IntrinsicOp::VecOp { op, bytes, splat: 0, .. }, dest_ptr: Some(d), args, .. } =>
                Some((*op, *bytes, d.0, args.clone())),
            _ => None,
        };
        for block in &func.blocks {
            let insts = &block.instructions;
            let def_at = |v: u32, before: usize| (0..before).rev().find(|&k| matches!(&insts[k],
                Instruction::Intrinsic { dest_ptr: Some(d), .. } if d.0 == v));
            for (q, inst) in insts.iter().enumerate() {
                let Some((VecOpKind::Or, bytes, dest, args)) = vec_op(inst) else { continue };
                let [Operand::Value(t1), Operand::Value(t2)] = args[..] else { continue };
                if reg_of(dest).is_none() || t1 == t2 {
                    continue;
                }
                // Each And: (position, operand, mask) with the mask under ~ or not.
                let and_parts = |t: Value| -> Option<(usize, u32, u32, bool)> {
                    if use_count.get(&t.0) != Some(&2) || !regs.contains_key(&t.0) {
                        return None;
                    }
                    let p = def_at(t.0, q)?;
                    let (VecOpKind::And, b, _, a) = vec_op(&insts[p])? else { return None };
                    let [Operand::Value(u), Operand::Value(w)] = a[..] else { return None };
                    if b != bytes {
                        return None;
                    }
                    match (not_folds.get(&u.0), not_folds.get(&w.0)) {
                        (Some(&m), None) => Some((p, w.0, m, true)),
                        (None, Some(&m)) => Some((p, u.0, m, true)),
                        (None, None) => Some((p, u.0, w.0, false)),
                        _ => None,
                    }
                };
                let (Some(a1), Some(a2)) = (and_parts(t1), and_parts(t2)) else { continue };
                // One And is x & m (either order), the other y & ~m.
                let (plain, negated) = match (a1.3, a2.3) {
                    (false, true) => (a1, a2),
                    (true, false) => (a2, a1),
                    _ => continue,
                };
                let m = negated.2;
                let x = if plain.2 == m { plain.1 } else if plain.1 == m { plain.2 } else { continue };
                let y = negated.1;
                let first = plain.0.min(negated.0);
                let watched: Vec<Option<u8>> = [x, y, m].iter().map(|&v| reg_of(v)).collect();
                let untouched = (first + 1..q).filter(|&k| k != plain.0 && k != negated.0).all(|k| match &insts[k] {
                    Instruction::Intrinsic { op: IntrinsicOp::VecOp { op: VecOpKind::Not, .. }, dest_ptr: Some(d), .. }
                        if not_folds.contains_key(&d.0) => true,
                    Instruction::Intrinsic { op: IntrinsicOp::VecOp { .. }, dest_ptr: Some(w), .. } =>
                        reg_of(w.0).is_some_and(|r| !watched.contains(&Some(r))),
                    _ => false,
                });
                if untouched {
                    selects.insert(t1.0, (x, y, m));
                    parts.insert(t1.0);
                    parts.insert(t2.0);
                }
            }
        }
        (selects, parts)
    }

    /// Integer right shifts by a constant whose result one Add reads and
    /// nothing else, where the Add's result goes to the register holding its
    /// other operand: the Add becomes a shift-and-accumulate (usra/ssra) of
    /// the shift's source. The source must be unchanged in between: in a
    /// register only vector ops writing other registers may come between, in
    /// memory only vector ops with register results. Returns shift result ->
    /// (source, count).
    pub(super) fn fold_vec_shift_adds(func: &IrFunction, regs: &FxHashMap<u32, u8>,
                                      lanes: &FxHashMap<u32, (u8, i64)>) -> FxHashMap<u32, (u32, u32)> {
        let mut folds = FxHashMap::default();
        let mut use_count: FxHashMap<u32, usize> = FxHashMap::default();
        for block in &func.blocks {
            for inst in &block.instructions {
                inst.for_each_used_value(|id| *use_count.entry(id).or_default() += 1);
            }
            block.terminator.for_each_used_value(|id| *use_count.entry(id).or_default() += 2);
        }
        let reg_of = |id: u32| regs.get(&id).copied().or_else(|| lanes.get(&id).filter(|l| l.1 == 0).map(|l| l.0));
        for block in &func.blocks {
            let insts = &block.instructions;
            for (p, inst) in insts.iter().enumerate() {
                let Instruction::Intrinsic { op: IntrinsicOp::VecOp { op: op @ VecOpKind::Shr, elem, splat, .. }, dest_ptr: Some(t), args, .. } = inst
                    else { continue };
                let Some(n) = Self::vec_shift_imm(*op, *elem, *splat, args).filter(|&n| n >= 1) else { continue };
                let Some(Operand::Value(src)) = args.first() else { continue };
                if elem.is_float() || splat & 1 != 0 || !regs.contains_key(&t.0) || use_count.get(&t.0) != Some(&2) {
                    continue;
                }
                let Some(q) = (p + 1..insts.len()).find(|&q| insts[q].used_values().contains(&t.0)) else { continue };
                let Instruction::Intrinsic { op: IntrinsicOp::VecOp { op: VecOpKind::Add, elem: add_elem, splat: 0, .. },
                                             dest_ptr: Some(d), args: add_args, .. } = &insts[q] else { continue };
                let others: Vec<&Operand> = add_args.iter().filter(|a| !matches!(a, Operand::Value(v) if v == t)).collect();
                let [Operand::Value(other)] = others[..] else { continue };
                let src_reg = reg_of(src.0);
                let dest_reg = reg_of(d.0);
                let untouched = insts[p + 1..q].iter().all(|i| matches!(i,
                    Instruction::Intrinsic { op: IntrinsicOp::VecOp { .. }, dest_ptr: Some(w), .. }
                        if reg_of(w.0).is_some_and(|r| Some(r) != src_reg)));
                if add_elem == elem && dest_reg.is_some() && reg_of(other.0) == dest_reg && untouched {
                    folds.insert(t.0, (src.0, n));
                }
            }
        }
        folds
    }

    /// 16-byte Xors whose result one other Xor reads and nothing else, on
    /// Apple targets (every Apple silicon Mac has the SHA3 extension): the
    /// reader computes `x ^ y ^ z` in one eor3 and the first Xor emits
    /// nothing. x and y must be unchanged in between: only vector ops with
    /// register results (none writing x's or y's register) and integer
    /// address arithmetic may come between, so memory is not written. A Xor
    /// that takes in one this way is not itself folded into a later one.
    /// Returns first Xor result -> (x, y).
    pub(super) fn fold_vec_xor3(func: &IrFunction, regs: &FxHashMap<u32, u8>,
                                lanes: &FxHashMap<u32, (u8, i64)>) -> FxHashMap<u32, (u32, u32)> {
        let mut folds = FxHashMap::default();
        if !crate::common::types::target_is_darwin() {
            return folds;
        }
        let mut use_count: FxHashMap<u32, usize> = FxHashMap::default();
        for block in &func.blocks {
            for inst in &block.instructions {
                inst.for_each_used_value(|id| *use_count.entry(id).or_default() += 1);
            }
            block.terminator.for_each_used_value(|id| *use_count.entry(id).or_default() += 2);
        }
        let reg_of = |id: u32| regs.get(&id).copied().or_else(|| lanes.get(&id).filter(|l| l.1 == 0).map(|l| l.0));
        let mut absorbing: FxHashSet<u32> = FxHashSet::default();
        for block in &func.blocks {
            let insts = &block.instructions;
            for (p, inst) in insts.iter().enumerate() {
                let Instruction::Intrinsic { op: IntrinsicOp::VecOp { op: VecOpKind::Xor, bytes: 16, splat: 0, .. },
                                             dest_ptr: Some(t), args, .. } = inst else { continue };
                let [Operand::Value(x), Operand::Value(y)] = args[..] else { continue };
                let (x_reg, y_reg) = (reg_of(x.0), reg_of(y.0));
                if absorbing.contains(&t.0) || !regs.contains_key(&t.0) || use_count.get(&t.0) != Some(&2) {
                    continue;
                }
                let Some(q) = (p + 1..insts.len()).find(|&q| insts[q].used_values().contains(&t.0)) else { continue };
                let Instruction::Intrinsic { op: IntrinsicOp::VecOp { op: VecOpKind::Xor, bytes: 16, .. },
                                             dest_ptr: Some(d), args: outer, .. } = &insts[q] else { continue };
                let reads_t_once = outer.iter().filter(|a| matches!(a, Operand::Value(v) if v == t)).count() == 1;
                let int = |ty: &IrType| ty.is_integer() && ty.size() <= 8 || *ty == IrType::Ptr;
                let untouched = insts[p + 1..q].iter().all(|i| match i {
                    Instruction::Intrinsic { op: IntrinsicOp::VecOp { .. }, dest_ptr: Some(w), .. } =>
                        reg_of(w.0).is_some_and(|r| Some(r) != x_reg && Some(r) != y_reg),
                    Instruction::GetElementPtr { .. } => true,
                    Instruction::BinOp { ty, .. } => int(ty),
                    Instruction::Cast { from_ty, to_ty, .. } => int(from_ty) && int(to_ty),
                    _ => false,
                });
                if reads_t_once && untouched {
                    folds.insert(t.0, (x.0, y.0));
                    absorbing.insert(d.0);
                }
            }
        }
        folds
    }

    /// A temporary in a temp register whose producer (a vector op, or a call
    /// returning it in v0) is followed only by its one whole copy, with no
    /// more than GPR loads between, can stay in v0, the scratch register its
    /// result is computed in or returned in: the copy then stores v0 (or
    /// returns it) directly, with no move.
    pub(super) fn fold_vec_temps_into_v0(func: &IrFunction, temps: &mut FxHashMap<u32, u8>) {
        for block in &func.blocks {
            let insts = &block.instructions;
            for (p, inst) in insts.iter().enumerate() {
                let t = match inst {
                    Instruction::Intrinsic { op: IntrinsicOp::VecOp { .. }, dest_ptr: Some(t), .. } => t.0,
                    Instruction::Call { info, .. } | Instruction::CallIndirect { info, .. } => match Self::vec_ret_buffer(info) {
                        Some((t, _)) => t,
                        None => continue,
                    },
                    _ => continue,
                };
                if !temps.get(&t).is_some_and(|r| ARM_VEC_TEMP_REGS.contains(r)) {
                    continue;
                }
                let gpr_load = |i: &Instruction| matches!(i, Instruction::Load { ty, .. } if !ty.is_float() && !ty.is_128bit());
                let Some(q) = (p + 1..insts.len()).find(|&q| !gpr_load(&insts[q])) else { continue };
                let copy_of_t = matches!(&insts[q], Instruction::Memcpy { src, dest, .. } if src.0 == t && dest.0 != t);
                let only_use = func.blocks.iter().flat_map(|b| &b.instructions).filter(|i| i.used_values().contains(&t)).count() == 2
                    && func.blocks.iter().all(|b| !b.terminator.used_values().contains(&t));
                if copy_of_t && only_use {
                    temps.insert(t, 0);
                }
            }
        }
    }

    /// A temporary may also be written by a whole Memcpy (a vector load)
    /// and read one lane at a time by Loads, through the alloca or a
    /// constant GEP from it (a float sum of a vector's lanes). Also returns
    /// those lane pointers: value -> (temporary, byte offset).
    pub(super) fn assign_vec_temp_regs(func: &IrFunction) -> (FxHashMap<u32, u8>, FxHashMap<u32, (u32, i64)>) {
        let mut regs = FxHashMap::default();
        let alloca_sizes: FxHashMap<u32, usize> = func.blocks.iter()
            .flat_map(|b| &b.instructions)
            .filter_map(|inst| match inst {
                Instruction::Alloca { dest, size: size @ (8 | 16), align, volatile: false, .. } if *align <= 16 =>
                    Some((dest.0, *size)),
                _ => None,
            })
            .collect();
        if alloca_sizes.is_empty() {
            return (regs, FxHashMap::default());
        }
        // Constant GEPs into a candidate: value -> (alloca, byte offset). A
        // GEP is only an address; its loads are the uses that count.
        let lane_geps: FxHashMap<u32, (u32, i64)> = func.blocks.iter()
            .flat_map(|b| &b.instructions)
            .filter_map(|inst| match inst {
                Instruction::GetElementPtr { dest, base, offset: Operand::Const(c), .. } if alloca_sizes.contains_key(&base.0) =>
                    Some((dest.0, (base.0, c.to_i64()?))),
                _ => None,
            })
            .collect();
        // A load of one aligned lane (up to 8 bytes) of a candidate.
        let lane_load = |ptr: u32, ty: &IrType| -> Option<u32> {
            let (var, off) = lane_geps.get(&ptr).copied().or_else(|| alloca_sizes.contains_key(&ptr).then_some((ptr, 0)))?;
            let n = ty.size() as i64;
            (matches!(n, 1 | 2 | 4 | 8) && !ty.is_128bit() && *ty != IrType::F128
                && off >= 0 && off % n == 0 && off + n <= alloca_sizes[&var] as i64).then_some(var)
        };
        // Each candidate's uses: (block, index, kind). Kind: 0 = written
        // whole by a VecOp or Memcpy, 1 = read whole by a VecOp or Memcpy,
        // or one lane by a Load, 2 = anything else.
        let mut uses: FxHashMap<u32, Vec<(usize, usize, u8)>> = FxHashMap::default();
        for (bi, block) in func.blocks.iter().enumerate() {
            for (ii, inst) in block.instructions.iter().enumerate() {
                let mut kinds: Vec<(u32, u8)> = Vec::new();
                match inst {
                    Instruction::GetElementPtr { dest, .. } if lane_geps.contains_key(&dest.0) => {}
                    Instruction::Load { ptr, ty, .. } if lane_geps.contains_key(&ptr.0) || alloca_sizes.contains_key(&ptr.0) => {
                        match lane_load(ptr.0, ty) {
                            Some(var) => kinds.push((var, 1)),
                            None => kinds.push((lane_geps.get(&ptr.0).map_or(ptr.0, |l| l.0), 2)),
                        }
                    }
                    Instruction::Intrinsic { op: IntrinsicOp::VecLoad2 { bytes, .. }, dest_ptr, args, .. } => {
                        if let Some(even) = dest_ptr {
                            let whole = alloca_sizes.get(&even.0) == Some(&(*bytes as usize));
                            kinds.push((even.0, if whole { 0 } else { 2 }));
                        }
                        if let Some(Operand::Value(odd)) = args.first() {
                            let whole = alloca_sizes.get(&odd.0) == Some(&(*bytes as usize));
                            kinds.push((odd.0, if whole { 0 } else { 2 }));
                        }
                        if let Some(Operand::Value(ptr)) = args.get(1) {
                            kinds.push((ptr.0, 2));
                        }
                    }
                    Instruction::Intrinsic { op: IntrinsicOp::VecOp { bytes, splat, .. }, dest_ptr, args, .. } => {
                        if let Some(d) = dest_ptr {
                            let whole = alloca_sizes.get(&d.0) == Some(&(*bytes as usize));
                            kinds.push((d.0, if whole { 0 } else { 2 }));
                        }
                        for (i, arg) in args.iter().enumerate() {
                            if let Operand::Value(v) = arg {
                                let whole = splat & (1 << i) == 0
                                    && alloca_sizes.get(&v.0) == Some(&(*bytes as usize));
                                kinds.push((v.0, if whole { 1 } else { 2 }));
                            }
                        }
                    }
                    // A whole copy into a candidate (from memory: a vector
                    // load) starts a new value, like a VecOp.
                    Instruction::Memcpy { dest, src, size } => {
                        kinds.push((dest.0, if alloca_sizes.get(&dest.0) == Some(size) && dest != src { 0 } else { 2 }));
                        kinds.push((src.0, if alloca_sizes.get(&src.0) == Some(size) { 1 } else { 2 }));
                    }
                    // A call returning a short vector in v0 writes its result
                    // buffer (emit_call_store_hfa_return), like a VecOp.
                    Instruction::Call { info, .. } | Instruction::CallIndirect { info, .. }
                        if Self::vec_ret_buffer(info).is_some() =>
                    {
                        let buf = Self::vec_ret_buffer(info);
                        if let Instruction::CallIndirect { func_ptr: Operand::Value(v), .. } = inst {
                            kinds.push((v.0, 2));
                        }
                        for arg in &info.args {
                            if let Operand::Value(v) = arg {
                                let whole = buf.is_some_and(|(b, n)| b == v.0 && alloca_sizes.get(&b) == Some(&n));
                                kinds.push((v.0, if whole { 0 } else { 2 }));
                            }
                        }
                    }
                    Instruction::InlineAsm { .. } => return (FxHashMap::default(), FxHashMap::default()),
                    // A gather writes its destinations whole, like a VecOp
                    // (into any registers: uzp1/uzp2 and lane loads need no
                    // consecutive pair); its pointer operands are addresses.
                    _ if Self::vec_gather_parts(inst).is_some() => {
                        if let Some((bytes, dests, ptrs)) = Self::vec_gather_parts(inst) {
                            for d in dests.into_iter().flatten() {
                                let whole = alloca_sizes.get(&d) == Some(&(bytes as usize));
                                kinds.push((d, if whole { 0 } else { 2 }));
                            }
                            for p in ptrs {
                                if let Operand::Value(v) = p {
                                    kinds.push((v.0, 2));
                                }
                            }
                        }
                    }
                    other => other.for_each_used_value(|id| kinds.push((id, 2))),
                }
                for (id, kind) in kinds {
                    // Any other use of a lane GEP is one of its alloca.
                    let id = lane_geps.get(&id).map_or(id, |l| l.0);
                    if alloca_sizes.contains_key(&id) {
                        uses.entry(id).or_default().push((bi, ii, kind));
                    }
                }
            }
            block.terminator.for_each_used_value(|id| {
                let id = lane_geps.get(&id).map_or(id, |l| l.0);
                if alloca_sizes.contains_key(&id) {
                    uses.entry(id).or_default().push((bi, usize::MAX, 2));
                }
            });
        }
        // Live range (block, producer index, last read index) of each temp.
        let mut ranges: Vec<(usize, usize, usize, u32)> = Vec::new();
        for (&id, list) in &uses {
            let Some(&(bi, prod, _)) = list.iter().find(|u| u.2 == 0) else { continue };
            let ok = list.iter().all(|&(b, i, k)| b == bi && (k == 1 && i > prod || k == 0 && i == prod))
                && list.iter().filter(|u| u.2 == 0).count() == 1
                && list.len() > 1;
            if !ok {
                continue;
            }
            let last = list.iter().map(|u| u.1).max().unwrap_or(prod);
            let insts = &func.blocks[bi].instructions;
            if !insts[prod + 1..last].iter().any(Self::clobbers_vec_regs) {
                ranges.push((bi, prod, last, id));
            }
        }
        ranges.sort_unstable();
        let range_end: FxHashMap<u32, (usize, usize, usize)> = ranges.iter().map(|&(bi, prod, last, id)| (id, (bi, prod, last))).collect();
        // Greedy assignment per block: a register is free again at the
        // instruction that last reads it (NEON ops read before they write).
        // v28-v31 first, then up from v16 (variables take theirs down from
        // v27, avoiding these): every register a temporary takes is lost to
        // scalar floats for the whole function, so few are reused.
        let pool_vec: Vec<u8> = ARM_VEC_TEMP_REGS.iter().chain(&ARM_VEC_TEMP_EXTRA_REGS).copied().collect();
        let mut busy: Vec<(usize, usize, u8)> = Vec::new(); // (block, last read, reg)
        for &(bi, prod, last, id) in &ranges {
            if regs.contains_key(&id) {
                continue;
            }
            busy.retain(|&(b, end, _)| b == bi && end > prod);
            let free = |r: u8| busy.iter().all(|b| b.2 != r);
            // A VecLoad2 (`ld2 {vR, vR+1}, [base]`) writes a consecutive pair
            // of registers; allocate both together when both are eligible temps.
            if let Instruction::Intrinsic {
                op: IntrinsicOp::VecLoad2 { .. },
                dest_ptr: Some(even),
                args,
                ..
            } = &func.blocks[bi].instructions[prod] {
                if let Some(Operand::Value(odd)) = args.first() {
                    if let (Some(&(_, _, even_last)), Some(&(_, _, odd_last))) = (range_end.get(&even.0), range_end.get(&odd.0)) {
                        if let Some(r) = pool_vec.iter().copied().find(|&r| free(r) && free(r + 1) && pool_vec.contains(&(r + 1))) {
                            busy.push((bi, even_last, r));
                            busy.push((bi, odd_last, r + 1));
                            regs.insert(even.0, r);
                            regs.insert(odd.0, r + 1);
                            continue;
                        }
                    }
                }
            }
            // An Fma accumulates in its result register: best the addend's
            // (free here if this was its last read), and not a factor's,
            // which would cost two moves.
            let (pref, factors) = match &func.blocks[bi].instructions[prod] {
                Instruction::Intrinsic { op: IntrinsicOp::VecOp { op: VecOpKind::Fma { .. }, splat, .. }, args, .. } if args.len() == 3 => {
                    let reg = |i: usize| match args[i] {
                        Operand::Value(v) if splat & (1 << i) == 0 => regs.get(&v.0).copied(),
                        _ => None,
                    };
                    (reg(2).filter(|&r| free(r)), [reg(0), reg(1)])
                }
                _ => (None, [None, None]),
            };
            let pick = pref
                .or_else(|| pool_vec.iter().copied().find(|&r| free(r) && !factors.contains(&Some(r))))
                .or_else(|| pool_vec.iter().copied().find(|&r| free(r)));
            if let Some(reg) = pick {
                busy.push((bi, last, reg));
                regs.insert(id, reg);
            }
        }
        let lanes = lane_geps.iter().map(|(&p, &l)| (p, l))
            .chain(regs.keys().map(|&id| (id, (id, 0))))
            .filter(|(_, (var, _))| regs.contains_key(var))
            .collect();
        (regs, lanes)
    }

    /// The result buffer of a call returning a one-member HFA (a short
    /// vector) in v0: (buffer value, size).
    fn vec_ret_buffer(info: &CallInfo) -> Option<(u32, usize)> {
        match (info.is_sret, info.struct_arg_riscv_float_classes.first(), info.args.first()) {
            (true, Some(Some(RiscvFloatClass::Hfa { count: 1, elem_size })), Some(Operand::Value(v))) =>
                Some((v.0, *elem_size)),
            _ => None,
        }
    }

    /// The operands of a VecGatherPair4 or VecGather4: (vector size, the
    /// vector destinations it writes whole, its pointer operands).
    fn vec_gather_parts(inst: &Instruction) -> Option<VecGatherParts<'_>> {
        let Instruction::Intrinsic { op, dest_ptr, args, .. } = inst else { return None };
        match op {
            IntrinsicOp::VecGatherPair4 { bytes, .. } => {
                let odd = match args.first() {
                    Some(Operand::Value(v)) => Some(v.0),
                    _ => None,
                };
                Some((*bytes, [dest_ptr.map(|d| d.0), odd], args.get(1..).unwrap_or(&[])))
            }
            IntrinsicOp::VecGather4 { bytes, .. } => Some((*bytes, [dest_ptr.map(|d| d.0), None], &args[..])),
            _ => None,
        }
    }

    /// Whether an instruction may clobber v16-v31, which hold vector
    /// temporaries and variables: calls, inline asm, other intrinsics,
    /// va_* and atomics, and F128/I128 arithmetic (soft-float and 128-bit
    /// division call out). Not the vector ops and gathers, nor the scalar
    /// float intrinsics, which use only v0-v3 and their operands' own
    /// registers: a vector accumulator stays in its register across them.
    pub(super) fn clobbers_vec_regs(inst: &Instruction) -> bool {
        let wide = |ty: &IrType| matches!(ty, IrType::F128 | IrType::I128 | IrType::U128);
        match inst {
            Instruction::Intrinsic { op, .. } => !matches!(op, IntrinsicOp::VecOp { .. } | IntrinsicOp::VecLoad2 { .. }
                | IntrinsicOp::VecGatherPair4 { .. } | IntrinsicOp::VecGather4 { .. }
                | IntrinsicOp::SqrtF32 | IntrinsicOp::SqrtF64 | IntrinsicOp::FabsF32 | IntrinsicOp::FabsF64
                | IntrinsicOp::Fma { .. }),
            Instruction::Load { ty, .. } | Instruction::Store { ty, .. }
            | Instruction::BinOp { ty, .. } | Instruction::UnaryOp { ty, .. }
            | Instruction::Cmp { ty, .. } | Instruction::Select { ty, .. } => wide(ty),
            Instruction::Cast { from_ty, to_ty, .. } => wide(from_ty) || wide(to_ty),
            Instruction::Call { .. } | Instruction::CallIndirect { .. } | Instruction::InlineAsm { .. }
            | Instruction::VaArg { .. } | Instruction::VaStart { .. } | Instruction::VaEnd { .. }
            | Instruction::VaCopy { .. } | Instruction::VaArgStruct { .. }
            | Instruction::AtomicRmw { .. } | Instruction::AtomicCmpxchg { .. }
            | Instruction::AtomicLoad { .. } | Instruction::AtomicStore { .. } => true,
            _ => false,
        }
    }

    fn vec_arrangement(elem: VecElem, bytes: u8) -> &'static str {
        match (elem.size(), bytes == 16) {
            (1, true) => "16b", (1, false) => "8b",
            (2, true) => "8h", (2, false) => "4h",
            (4, true) => "4s", (4, false) => "2s",
            (_, true) => "2d", (_, false) => "1d",
        }
    }

    /// The lane bits a constant broadcast puts in each lane: the low bits of
    /// the constant as operand_to_x0 loads it.
    fn splat_bits(c: &IrConst, elem: VecElem) -> Option<u64> {
        let bits = match c {
            IrConst::I8(v) => *v as u64,
            IrConst::I16(v) => *v as u64,
            IrConst::I32(v) => *v as u64,
            IrConst::I64(v) => *v as u64,
            IrConst::F32(v) => v.to_bits() as u64,
            IrConst::F64(v) => v.to_bits(),
            IrConst::Zero => 0,
            _ => return None,
        };
        Some(if elem.size() == 8 { bits } else { bits & ((1u64 << (8 * elem.size())) - 1) })
    }

    /// The count of a shift by a broadcast constant that fits the immediate
    /// forms (shl #n, ushr/sshr #n), if `op` is such a shift.
    fn vec_shift_imm(op: VecOpKind, elem: VecElem, splat: u8, args: &[Operand]) -> Option<u32> {
        if !matches!(op, VecOpKind::Shl | VecOpKind::Shr) || splat & 2 == 0 {
            return None;
        }
        let Some(Operand::Const(c)) = args.get(1) else { return None };
        let n = c.to_i64()?;
        (0..8 * elem.size() as i64).contains(&n).then_some(n as u32)
    }

    /// The register holding a hoisted constant broadcast of `arg`, if any.
    fn vec_const_reg(&self, arg: &Operand, elem: VecElem, bytes: u8) -> Option<u8> {
        let Operand::Const(c) = arg else { return None };
        let bits = Self::splat_bits(c, elem)?;
        self.vec_consts.iter()
            .find(|(k, e, b, _)| *e == elem && *b == bytes && Self::splat_bits(k, *e) == Some(bits))
            .map(|&(_, _, _, reg)| reg)
    }

    /// Pick the constant broadcasts worth keeping in a register: those that
    /// vector ops use in a loop (a block some later block branches back
    /// to, or that branches back itself), most used first, one per free
    /// register.
    pub(super) fn assign_vec_const_regs(func: &IrFunction, free_regs: &[u8]) -> Vec<(IrConst, VecElem, u8, u8)> {
        let in_loop = Self::loop_blocks(func).0;
        let mut counts: Vec<(IrConst, VecElem, u8, usize)> = Vec::new();
        for (_, block) in func.blocks.iter().enumerate().filter(|(i, _)| in_loop[*i]) {
            for inst in &block.instructions {
                let Instruction::Intrinsic { op: IntrinsicOp::VecOp { op, elem, bytes, splat }, args, .. } = inst else { continue };
                for (i, arg) in args.iter().enumerate() {
                    let Operand::Const(c) = arg else { continue };
                    // (A shift count that fits an immediate needs no register.)
                    if splat & (1 << i) == 0 || (i == 1 && Self::vec_shift_imm(*op, *elem, *splat, args).is_some()) {
                        continue;
                    }
                    let Some(bits) = Self::splat_bits(c, *elem) else { continue };
                    // (Nor a Splat that builds its constant in one instruction.)
                    if matches!(op, VecOpKind::Splat) && Self::splat_is_one_insn(bits, *elem) {
                        continue;
                    }
                    match counts.iter_mut().find(|(k, e, b, _)| e == elem && b == bytes && Self::splat_bits(k, *e) == Some(bits)) {
                        Some(entry) => entry.3 += 1,
                        None => counts.push((*c, *elem, *bytes, 1)),
                    }
                }
            }
        }
        counts.sort_by(|a, b| b.3.cmp(&a.3));
        counts.into_iter().zip(free_regs.iter())
            .map(|((c, e, b, _), &reg)| (c, e, b, reg))
            .collect()
    }

    /// Load vector parameters kept in registers from the slots the
    /// parameter stores just wrote.
    pub(super) fn emit_vec_param_loads(&mut self) {
        for (param, reg, size) in self.vec_param_loads.clone() {
            let width = if size == 16 { "q" } else { "d" };
            self.vec_mem_access("ldr", &format!("{width}{reg}"), &param);
        }
        self.spill_vec_vars(self.vec_spills.on_entry, "str");
    }

    /// Materialize the hoisted constant broadcasts whose registers are in
    /// `mask` (`1 << reg`).
    pub(super) fn emit_vec_consts(&mut self, mask: u32) {
        let consts: Vec<_> = self.vec_consts.iter().filter(|c| mask & (1 << c.3) != 0).cloned().collect();
        let any = !consts.is_empty();
        for (c, elem, bytes, reg) in consts {
            self.emit_vec_splat(&Operand::Const(c), elem, bytes, reg);
        }
        if any {
            self.state.reg_cache.invalidate_acc();
        }
    }

    /// The `#imm` of `fmov vN.<T>, #imm` for the bits of a float lane, if
    /// they fit its 8-bit form: ±(16..=31)/16 × 2^(-3..=4), which covers
    /// 0.5, 1.0, 2.0 and the like.
    fn vec_fmov_imm(bits: u64, elem: VecElem) -> Option<String> {
        // The built-in ARM64 assembler (used on Linux) does not yet encode
        // `fmov vN.<T>, #imm`; host clang on Darwin handles it.
        if !crate::common::types::target_is_darwin() {
            return None;
        }
        match elem {
            VecElem::F32 => {
                let exp = ((bits >> 23) & 0xff) as i64 - 127;
                ((-3..=4).contains(&exp) && bits & 0x7_ffff == 0).then(|| format!("{:?}", f32::from_bits(bits as u32)))
            }
            VecElem::F64 => {
                let exp = ((bits >> 52) & 0x7ff) as i64 - 1023;
                ((-3..=4).contains(&exp) && bits & 0xffff_ffff_ffff == 0).then(|| format!("{:?}", f64::from_bits(bits)))
            }
            _ => None,
        }
    }

    /// Whether emit_vec_splat broadcasts constant lane bits with a single
    /// movi or fmov.
    fn splat_is_one_insn(bits: u64, elem: VecElem) -> bool {
        bits == 0 || (!elem.is_float() && elem.size() <= 4 && bits <= 0xff) || Self::vec_fmov_imm(bits, elem).is_some()
    }

    /// Get a float scalar of lane type `elem` into the low lane of an FP
    /// register without leaving the FP domain: the register it is allocated
    /// (any of v0-v31), or `v{scratch}` loaded from its stack slot. None for
    /// a constant, or a value held nowhere but x0.
    fn float_scalar_in_fp(&mut self, op: &Operand, elem: VecElem, scratch: u8) -> Option<u8> {
        let Operand::Value(v) = op else { return None };
        if !elem.is_float() {
            return None;
        }
        let prefix = if elem.size() == 8 { 'd' } else { 's' };
        if let Some(name) = self.operand_fp_reg(op) {
            // (None if it is not of the lane's width.)
            return name.strip_prefix(prefix).and_then(|n| n.parse().ok());
        }
        if self.reg_assignments.contains_key(&v.0) || self.state.is_alloca(v.0) {
            return None;
        }
        let slot = self.state.get_slot(v.0)?;
        self.emit_load_from_sp(&format!("{prefix}{scratch}"), slot.0, "ldr");
        Some(scratch)
    }

    /// Broadcast a scalar into every lane of vN: one movi for zero or a
    /// small integer lane value, one fmov for a float constant that fits
    /// its immediate; a float value straight from its FP register or stack
    /// slot (dup from lane 0, never through a GPR); else through x0 and dup.
    fn emit_vec_splat(&mut self, op: &Operand, elem: VecElem, bytes: u8, reg: u8) {
        let arr = Self::vec_arrangement(elem, bytes);
        if let Some(bits) = match op { Operand::Const(c) => Self::splat_bits(c, elem), _ => None } {
            if bits == 0 {
                let all = if bytes == 16 { "16b" } else { "8b" };
                self.state.emit_fmt(format_args!("    movi v{reg}.{all}, #0"));
                return;
            }
            if !elem.is_float() && elem.size() <= 4 && bits <= 0xff {
                self.state.emit_fmt(format_args!("    movi v{reg}.{arr}, #{bits}"));
                return;
            }
            if let Some(imm) = Self::vec_fmov_imm(bits, elem) {
                // (A single 64-bit lane is the scalar d register.)
                if arr == "1d" {
                    self.state.emit_fmt(format_args!("    fmov d{reg}, #{imm}"));
                } else {
                    self.state.emit_fmt(format_args!("    fmov v{reg}.{arr}, #{imm}"));
                }
                return;
            }
        }
        if let Some(src) = self.float_scalar_in_fp(op, elem, reg) {
            let lane = if elem.size() == 8 { 'd' } else { 's' };
            if arr != "1d" {
                self.state.emit_fmt(format_args!("    dup v{reg}.{arr}, v{src}.{lane}[0]"));
            } else if src != reg {
                self.state.emit_fmt(format_args!("    fmov d{reg}, d{src}"));
            }
            return;
        }
        self.operand_to_x0(op);
        let gpr = if elem.size() == 8 { "x0" } else { "w0" };
        self.state.emit_fmt(format_args!("    dup v{reg}.{arr}, {gpr}"));
    }

    /// GPR holding the address in pointer operand `p` of a gather: its own
    /// register, else x0 (so pointers are read one at a time and no other
    /// scratch GPR is needed, wherever they live).
    fn gather_base(&mut self, p: &Operand) -> String {
        if let Operand::Value(v) = p {
            if let Some(base) = self.ptr_in_reg(v) {
                return base.to_string();
            }
        }
        self.operand_to_x0(p);
        "x0".to_string()
    }

    /// Emit an IntrinsicOp::VecGatherPair4: the two-lane pairs at p0, p1 go
    /// to the halves of v0 and those at p2, p3 to the halves of v2 (a load
    /// and a lane load each), then uzp1/uzp2 split even and odd lanes into
    /// the destinations' registers (any two), or v1/v3 to store.
    fn emit_vec_gather_pair4(&mut self, elem: VecElem, bytes: u8, even: &Value, odd: &Value, ptrs: &[Operand]) {
        assert!(elem.size() == 4 && bytes == 16 && ptrs.len() == 4, "VecGatherPair4: 4 pointers to pairs of 32-bit lanes");
        debug_assert_ne!(even, odd, "VecGatherPair4 destinations must be distinct");
        for (i, p) in ptrs.iter().enumerate() {
            let base = self.gather_base(p);
            if i % 2 == 0 {
                self.state.emit_fmt(format_args!("    ldr d{i}, [{base}]"));
            } else {
                self.state.emit_fmt(format_args!("    ld1 {{v{}.d}}[1], [{base}]", i - 1));
            }
        }
        let (even_reg, odd_reg) = (self.vec_reg_of(even.0), self.vec_reg_of(odd.0));
        let (e, o) = (even_reg.unwrap_or(1), odd_reg.unwrap_or(3));
        // uzp2 still reads v0 and v2: the even lanes go there only after.
        let first = if matches!(e, 0 | 2) { 1 } else { e };
        self.state.emit_fmt(format_args!("    uzp1 v{first}.4s, v0.4s, v2.4s"));
        self.state.emit_fmt(format_args!("    uzp2 v{o}.4s, v0.4s, v2.4s"));
        if first != e && e != o {
            self.state.emit_fmt(format_args!("    orr v{e}.16b, v{first}.16b, v{first}.16b"));
        }
        if even_reg.is_none() {
            self.vec_mem_access("str", "q1", even);
        }
        if odd_reg.is_none() {
            self.vec_mem_access("str", "q3", odd);
        }
        self.state.reg_cache.invalidate_acc();
    }

    /// Emit an IntrinsicOp::VecGather4: one load and three lane loads, into
    /// the destination's register if it has one (else v0, stored).
    fn emit_vec_gather4(&mut self, elem: VecElem, bytes: u8, dest: &Value, ptrs: &[Operand]) {
        assert!(elem.size() == 4 && bytes == 16 && ptrs.len() == 4, "VecGather4: 4 pointers to 32-bit lanes");
        let dest_reg = self.vec_reg_of(dest.0);
        let r = dest_reg.unwrap_or(0);
        for (i, p) in ptrs.iter().enumerate() {
            let base = self.gather_base(p);
            if i == 0 {
                self.state.emit_fmt(format_args!("    ldr s{r}, [{base}]"));
            } else {
                self.state.emit_fmt(format_args!("    ld1 {{v{r}.s}}[{i}], [{base}]"));
            }
        }
        if dest_reg.is_none() {
            self.vec_mem_access("str", "q0", dest);
        }
        self.state.reg_cache.invalidate_acc();
    }

    /// Emit an IntrinsicOp::VecOp: operands go to v0 (and v1), loaded through
    /// their pointers or broadcast from a scalar, and the result is computed in
    /// v0 and stored through `dest_ptr`. v0-v7 are codegen scratch.
    fn emit_vec_op(&mut self, op: VecOpKind, elem: VecElem, bytes: u8, splat: u8, dest_ptr: &Value, args: &[Operand]) {
        // A Not folded into the And that reads it: nothing here, and the And
        // becomes bic with the Not's source (fold_vec_nots).
        // Likewise a shift folded into the Add after it (usra/ssra,
        // fold_vec_shift_adds).
        // And the Ands of a bitwise select, done by the Or (fold_vec_selects),
        // and a Xor done by the eor3 of the Xor reading it (fold_vec_xor3).
        if matches!(op, VecOpKind::Not) && self.vec_not_folds.contains_key(&dest_ptr.0)
            || matches!(op, VecOpKind::Shr) && self.vec_shift_adds.contains_key(&dest_ptr.0)
            || matches!(op, VecOpKind::And) && self.vec_select_parts.contains(&dest_ptr.0)
            || matches!(op, VecOpKind::Xor) && self.vec_xor3.contains_key(&dest_ptr.0) {
            return;
        }
        // A broadcast is built in the destination's own register (a copy of
        // a hoisted constant's, if it has one).
        if matches!(op, VecOpKind::Splat) {
            let dest_reg = self.vec_regs.get(&dest_ptr.0).copied();
            let reg = dest_reg.unwrap_or(0);
            match self.vec_const_reg(&args[0], elem, bytes) {
                Some(k) => {
                    let all = if bytes == 16 { "16b" } else { "8b" };
                    self.state.emit_fmt(format_args!("    orr v{reg}.{all}, v{k}.{all}, v{k}.{all}"));
                }
                None => self.emit_vec_splat(&args[0], elem, bytes, reg),
            }
            if dest_reg.is_none() {
                self.vec_mem_access("str", &format!("{}0", if bytes == 16 { "q" } else { "d" }), dest_ptr);
            }
            self.state.reg_cache.invalidate_acc();
            return;
        }
        // By its first And, which nothing else reads: the Or's destination may
        // be a variable some other Or also writes.
        let select = match (op, args.first()) {
            (VecOpKind::Or, Some(Operand::Value(t))) => self.vec_selects.get(&t.0).copied(),
            _ => None,
        };
        // x ^ y ^ z: the folded Xor's operands, then the other one.
        let xor3 = match op {
            VecOpKind::Xor => args.iter().position(|a| matches!(a, Operand::Value(v) if self.vec_xor3.contains_key(&v.0))),
            _ => None,
        };
        let three_args;
        let (splat, args) = match (select, xor3) {
            (Some((x, y, m)), _) => {
                three_args = [Operand::Value(Value(x)), Operand::Value(Value(y)), Operand::Value(Value(m))];
                (splat, &three_args[..])
            }
            (None, Some(i)) => {
                let Operand::Value(t) = args[i] else { unreachable!() };
                let (x, y) = self.vec_xor3[&t.0];
                three_args = [Operand::Value(Value(x)), Operand::Value(Value(y)), args[1 - i]];
                (((splat >> (1 - i)) & 1) << 2, &three_args[..])
            }
            (None, None) => (splat, args),
        };
        let folded_from = |folds: &FxHashMap<u32, u32>| args.iter().position(|a| matches!(a, Operand::Value(v) if folds.contains_key(&v.0)));
        let folded = match op {
            VecOpKind::And => folded_from(&self.vec_not_folds),
            _ => None,
        };
        let accumulate = match op {
            VecOpKind::Add => args.iter().position(|a| matches!(a, Operand::Value(v) if self.vec_shift_adds.contains_key(&v.0))),
            _ => None,
        };
        let new_args;
        let mut shift_count = 0;
        let (splat, args) = match (folded, accumulate) {
            (Some(i), _) => {
                let Operand::Value(t) = args[i] else { unreachable!() };
                new_args = [args[1 - i], Operand::Value(Value(self.vec_not_folds[&t.0]))];
                ((splat >> (1 - i)) & 1, &new_args[..])
            }
            (None, Some(i)) => {
                let Operand::Value(t) = args[i] else { unreachable!() };
                let (src, n) = self.vec_shift_adds[&t.0];
                shift_count = n;
                new_args = [args[1 - i], Operand::Value(Value(src))];
                ((splat >> (1 - i)) & 1, &new_args[..])
            }
            (None, None) => (splat, args),
        };
        let q = bytes == 16;
        let mem = if q { "q" } else { "d" };
        let arr = Self::vec_arrangement(elem, bytes);
        let bits = if q { "16b" } else { "8b" };
        let imm_shift = Self::vec_shift_imm(op, elem, splat, args);
        // A float product (or fused product) of a vector and one scalar
        // value multiplies by element: `fmul/fmla/fmls ..., vK.s[0]` reads
        // the scalar from lane 0 of whatever FP register holds it (any of
        // v0-v31 for 32- and 64-bit lanes), with no broadcast.
        let by_elem = match op {
            VecOpKind::Mul | VecOpKind::Fma { .. } if elem.is_float() && arr != "1d" && args.len() >= 2 => match splat & 3 {
                1 => Some(0usize),
                2 => Some(1usize),
                _ => None,
            },
            _ => None,
        }
        .filter(|&i| matches!(args[i], Operand::Value(_)));
        let lane = if elem.size() == 8 { 'd' } else { 's' };
        // What v0/v1 still hold from the previous vector op, if nothing has
        // been emitted since.
        let mut held = if self.vec_scratch.0 == self.state.out.buf.len() { self.vec_scratch.1 } else { [None; 3] };
        // Operand registers: a temporary's own register, else v0-v2.
        let mut src = [String::new(), String::new(), String::new()];
        for (i, arg) in args.iter().enumerate() {
            src[i] = format!("v{i}");
            if i == 1 && imm_shift.is_some() {
                continue;
            }
            if let Some(reg) = self.vec_const_reg(arg, elem, bytes).filter(|_| splat & (1 << i) != 0) {
                src[i] = format!("v{reg}");
            } else if by_elem == Some(i) {
                // Its own FP register, or v{i} from its stack slot; one
                // only x0 holds takes a single fmov, still with no dup.
                match self.float_scalar_in_fp(arg, elem, i as u8) {
                    Some(r) => src[i] = format!("v{r}"),
                    None => {
                        self.operand_to_x0(arg);
                        let gpr = if elem.size() == 8 { "x0" } else { "w0" };
                        self.state.emit_fmt(format_args!("    fmov {lane}{i}, {gpr}"));
                    }
                }
                if src[i] == format!("v{i}") {
                    held[i] = None;
                }
            } else if splat & (1 << i) != 0 {
                self.emit_vec_splat(arg, elem, bytes, i as u8);
                held[i] = None;
            } else if let Operand::Value(v) = arg {
                if let Some(&reg) = self.vec_regs.get(&v.0) {
                    src[i] = format!("v{reg}");
                } else if held[i] == Some((v.0, bytes)) {
                    // Already loaded.
                } else if let Some(j) = (0..i).find(|&j| held[j] == Some((v.0, bytes))) {
                    // An earlier operand's register, already final for this op.
                    src[i] = format!("v{j}");
                } else {
                    self.vec_mem_access("ldr", &format!("{mem}{i}"), v);
                    held[i] = Some((v.0, bytes));
                }
            } else {
                self.operand_to_x0(arg);
                self.state.emit_fmt(format_args!("    ldr {}{}, [x0]", mem, i));
                held[i] = None;
            }
        }
        let dest_reg = self.vec_regs.get(&dest_ptr.0).copied();
        let d = format!("v{}", dest_reg.unwrap_or(0));
        let [a, b, c] = &src;
        let (f, u) = (elem.is_float(), elem.is_unsigned());
        let bin = |name: &str| format!("    {name} {d}.{arr}, {a}.{arr}, {b}.{arr}");
        let swapped = |name: &str| format!("    {name} {d}.{arr}, {b}.{arr}, {a}.{arr}");
        let bitwise = |name: &str| format!("    {name} {d}.{bits}, {a}.{bits}, {b}.{bits}");
        let gt = if f { "fcmgt" } else if u { "cmhi" } else { "cmgt" };
        let ge = if f { "fcmge" } else if u { "cmhs" } else { "cmge" };
        let shl = if u { "ushl" } else { "sshl" };
        let lines = match op {
            // acc = ±c, then acc ±= a * b in place (fmla/fmls, or mla/mls on
            // integer lanes), in the result register unless a factor is
            // there (then v3, moved after).
            VecOpKind::Fma { neg_product, neg_addend } => {
                let acc = if d != *a && d != *b { d.clone() } else { "v3".to_string() };
                let mut lines = Vec::new();
                if *c != acc {
                    lines.push(format!("    orr {acc}.{bits}, {c}.{bits}, {c}.{bits}"));
                }
                if neg_addend {
                    lines.push(format!("    {} {acc}.{arr}, {acc}.{arr}", if f { "fneg" } else { "neg" }));
                }
                let fused = match (f, neg_product) {
                    (true, false) => "fmla",
                    (true, true) => "fmls",
                    (false, false) => "mla",
                    (false, true) => "mls",
                };
                lines.push(match by_elem {
                    Some(i) => format!("    {fused} {acc}.{arr}, {}.{arr}, {}.{lane}[0]", src[1 - i], src[i]),
                    None => format!("    {fused} {acc}.{arr}, {a}.{arr}, {b}.{arr}"),
                });
                if acc != d {
                    lines.push(format!("    orr {d}.{bits}, {acc}.{bits}, {acc}.{bits}"));
                }
                lines
            }
            // d += b >> n, with d already holding the other operand (a).
            VecOpKind::Add if accumulate.is_some() => {
                let mut lines = Vec::new();
                if *a != d {
                    lines.push(format!("    orr {d}.{bits}, {a}.{bits}, {a}.{bits}"));
                }
                lines.push(format!("    {} {d}.{arr}, {b}.{arr}, #{shift_count}", if u { "usra" } else { "ssra" }));
                lines
            }
            VecOpKind::Tbl if args.len() == 2 => vec![format!("    tbl {d}.16b, {{{a}.16b}}, {b}.16b")],
            // Two tables have to be in consecutive registers.
            VecOpKind::Tbl => {
                let mut lines = Vec::new();
                if a != "v0" {
                    lines.push(format!("    orr v0.16b, {a}.16b, {a}.16b"));
                }
                if b != "v1" {
                    lines.push(format!("    orr v1.16b, {b}.16b, {b}.16b"));
                }
                lines.push(format!("    tbl {d}.16b, {{v0.16b, v1.16b}}, {c}.16b"));
                lines
            }
            VecOpKind::Permute(p) => vec![bin(p.mnemonic())],
            VecOpKind::Add => vec![bin(if f { "fadd" } else { "add" })],
            VecOpKind::Sub => vec![bin(if f { "fsub" } else { "sub" })],
            VecOpKind::SatSub => vec![bin(if u { "uqsub" } else { "sqsub" })],
            VecOpKind::Mul if by_elem.is_some() => {
                let i = by_elem.unwrap_or(0);
                vec![format!("    fmul {d}.{arr}, {}.{arr}, {}.{lane}[0]", src[1 - i], src[i])]
            }
            VecOpKind::Mul => vec![bin(if f { "fmul" } else { "mul" })],
            VecOpKind::Div => vec![bin("fdiv")],
            VecOpKind::And => vec![bitwise(if folded.is_some() { "bic" } else { "and" })],
            // (a & c) | (b & ~c), into the register already holding one of them.
            VecOpKind::Or if select.is_some() => {
                if d == *a {
                    vec![format!("    bif {d}.{bits}, {b}.{bits}, {c}.{bits}")]
                } else if d == *b {
                    vec![format!("    bit {d}.{bits}, {a}.{bits}, {c}.{bits}")]
                } else if d == *c {
                    vec![format!("    bsl {d}.{bits}, {a}.{bits}, {b}.{bits}")]
                } else {
                    vec![format!("    orr {d}.{bits}, {c}.{bits}, {c}.{bits}"),
                         format!("    bsl {d}.{bits}, {a}.{bits}, {b}.{bits}")]
                }
            }
            VecOpKind::Or => vec![bitwise("orr")],
            VecOpKind::Xor if xor3.is_some() => vec![format!("    eor3 {d}.16b, {a}.16b, {b}.16b, {c}.16b")],
            VecOpKind::Xor => vec![bitwise("eor")],
            // ushl/sshl shift left by a signed per-lane amount; right shifts
            // shift left by the negated amount (logical for ushl, arithmetic
            // for sshl), negated into v1 so a temporary count survives.
            // A constant count uses the immediate forms (ushr/sshr take
            // 1..=lane bits, so a shift by 0 is a move).
            VecOpKind::Shl | VecOpKind::Shr if imm_shift == Some(0) =>
                vec![format!("    orr {d}.{bits}, {a}.{bits}, {a}.{bits}")],
            VecOpKind::Shl | VecOpKind::Shr if imm_shift.is_some() => {
                let name = match op { VecOpKind::Shl => "shl", _ if u => "ushr", _ => "sshr" };
                vec![format!("    {name} {d}.{arr}, {a}.{arr}, #{}", imm_shift.unwrap())]
            }
            VecOpKind::Shl => vec![bin(shl)],
            VecOpKind::Shr => vec![
                format!("    neg v1.{arr}, {b}.{arr}"),
                format!("    {shl} {d}.{arr}, {a}.{arr}, v1.{arr}"),
            ],
            VecOpKind::Eq => vec![bin(if f { "fcmeq" } else { "cmeq" })],
            VecOpKind::Ne => vec![bin(if f { "fcmeq" } else { "cmeq" }),
                                  format!("    mvn {d}.{bits}, {d}.{bits}")],
            VecOpKind::Gt => vec![bin(gt)],
            VecOpKind::Ge => vec![bin(ge)],
            VecOpKind::Lt => vec![swapped(gt)],
            VecOpKind::Le => vec![swapped(ge)],
            VecOpKind::Neg => vec![format!("    {} {d}.{arr}, {a}.{arr}", if f { "fneg" } else { "neg" })],
            VecOpKind::Not => vec![format!("    mvn {d}.{bits}, {a}.{bits}")],
            VecOpKind::Sqrt => vec![format!("    fsqrt {d}.{arr}, {a}.{arr}")],
            VecOpKind::Splat => unreachable!("Splat is emitted above"),
        };
        for line in &lines {
            self.state.emit(line);
        }
        if dest_reg.is_none() {
            self.vec_mem_access("str", &format!("{mem}0"), dest_ptr);
        }
        self.state.reg_cache.invalidate_acc();
        // The result went to v0 and memory, or to a scratch register (a
        // temporary kept in v0), or a register right shift negated its count
        // into v1.
        if dest_reg.is_none() {
            held = [None; 3];
        } else if let Some(r @ 0..=2) = dest_reg {
            held[r as usize] = None;
        }
        if matches!(op, VecOpKind::Shr) && imm_shift.is_none() {
            held[1] = None;
        }
        if matches!(op, VecOpKind::Tbl) {
            held = [None; 3];
        }
        self.vec_scratch = (self.state.out.buf.len(), held);
    }

    /// The register holding the whole vector at pointer value `id`: a
    /// temporary, a variable, or a constant GEP of offset 0 from one.
    pub(super) fn vec_reg_of(&self, id: u32) -> Option<u8> {
        self.vec_regs.get(&id).copied()
            .or_else(|| self.vec_lanes.get(&id).filter(|l| l.1 == 0).map(|l| l.0))
    }

    /// Memcpy to or from a vector value held in a register: a register
    /// move, or one whole-vector load or store. Returns false when neither
    /// side is in a register.
    pub(super) fn try_emit_vec_copy(&mut self, dest: &Value, src: &Value, size: usize) -> bool {
        let width = if size == 16 { "q" } else { "d" };
        let bits = if size == 16 { "16b" } else { "8b" };
        match (self.vec_reg_of(dest.0), self.vec_reg_of(src.0)) {
            (Some(d), Some(s)) => {
                if d != s {
                    self.state.emit_fmt(format_args!("    orr v{d}.{bits}, v{s}.{bits}, v{s}.{bits}"));
                }
            }
            (Some(d), None) => self.vec_mem_access("ldr", &format!("{width}{d}"), src),
            (None, Some(s)) => self.vec_mem_access("str", &format!("{width}{s}"), dest),
            (None, None) => return false,
        }
        self.state.reg_cache.invalidate_acc();
        true
    }

    /// Load or store a whole vector register (`q`/`d`) through pointer value
    /// `ptr`, addressing a plain stack alloca directly off the frame.
    fn vec_mem_access(&mut self, instr: &str, reg: &str, ptr: &Value) {
        if let Some(SlotAddr::Direct(slot)) = self.state.resolve_slot_addr(ptr.0) {
            if instr == "str" {
                self.emit_store_to_sp(reg, slot.0, instr);
            } else {
                self.emit_load_from_sp(reg, slot.0, instr);
            }
        } else if let Some(base) = self.ptr_in_reg(ptr) {
            self.state.emit_fmt(format_args!("    {} {}, [{}]", instr, reg, base));
        } else {
            self.operand_to_x0(&Operand::Value(*ptr));
            self.state.emit_fmt(format_args!("    {} {}, [x0]", instr, reg));
        }
    }

    pub(super) fn emit_intrinsic_arm(&mut self, dest: &Option<Value>, op: &IntrinsicOp, dest_ptr: &Option<Value>, args: &[Operand]) {
        match op {
            IntrinsicOp::VecOp { op: vop, elem, bytes, splat } => {
                if let Some(dptr) = dest_ptr {
                    self.emit_vec_op(*vop, *elem, *bytes, *splat, dptr, args);
                }
            }
            IntrinsicOp::VecLoad2 { elem, bytes } => {
                if let (Some(even), [Operand::Value(odd), Operand::Value(ptr)]) = (dest_ptr, args) {
                    let arr = Self::vec_arrangement(*elem, *bytes);
                    let bits = if *bytes == 16 { "16b" } else { "8b" };
                    let width = if *bytes == 16 { "q" } else { "d" };
                    let base = if let Some(b) = self.ptr_in_reg(ptr) {
                        b.to_string()
                    } else {
                        self.operand_to_x0(&Operand::Value(*ptr));
                        "x0".to_string()
                    };
                    match (self.vec_reg_of(even.0), self.vec_reg_of(odd.0)) {
                        (Some(r1), Some(r2)) if r2 == r1 + 1 => {
                            self.state.emit_fmt(format_args!("    ld2 {{v{r1}.{arr}, v{r2}.{arr}}}, [{base}]"));
                        }
                        (r_even, r_odd) => {
                            self.state.emit_fmt(format_args!("    ld2 {{v0.{arr}, v1.{arr}}}, [{base}]"));
                            for (dst, reg, src) in [(even, r_even, 0u8), (odd, r_odd, 1u8)] {
                                match reg {
                                    Some(r) => self.state.emit_fmt(format_args!("    orr v{r}.{bits}, v{src}.{bits}, v{src}.{bits}")),
                                    None => self.vec_mem_access("str", &format!("{width}{src}"), dst),
                                }
                            }
                        }
                    }
                    self.state.reg_cache.invalidate_acc();
                }
            }
            IntrinsicOp::VecGatherPair4 { elem, bytes } => {
                if let (Some(even), [Operand::Value(odd), ptrs @ ..]) = (dest_ptr, args) {
                    self.emit_vec_gather_pair4(*elem, *bytes, even, odd, ptrs);
                }
            }
            IntrinsicOp::VecGather4 { elem, bytes } => {
                if let Some(dest) = dest_ptr {
                    self.emit_vec_gather4(*elem, *bytes, dest, args);
                }
            }
            IntrinsicOp::Lfence | IntrinsicOp::Mfence => {
                self.state.emit("    dmb ish");
            }
            IntrinsicOp::Sfence => {
                self.state.emit("    dmb ishst");
            }
            IntrinsicOp::Pause => {
                self.state.emit("    yield");
            }
            IntrinsicOp::Clflush => {
                // ARM has no direct clflush; use dc civac (clean+invalidate to PoC)
                self.operand_to_x0(&args[0]);
                self.state.emit("    dc civac, x0");
            }
            IntrinsicOp::Movnti => {
                self.emit_nontemporal_store(dest_ptr, args, "w9", "w0");
            }
            IntrinsicOp::Movnti64 => {
                self.emit_nontemporal_store(dest_ptr, args, "x9", "x0");
            }
            IntrinsicOp::Movntdq | IntrinsicOp::Movntpd => {
                // Non-temporal 128-bit store: dest_ptr = target, args[0] = source ptr
                if let Some(ptr) = dest_ptr {
                    self.operand_to_x0(&args[0]);
                    self.state.emit("    ldr q0, [x0]");
                    self.load_ptr_to_reg(ptr, "x0");
                    self.state.emit("    str q0, [x0]");
                }
            }
            IntrinsicOp::Loaddqu => {
                // Load 128-bit unaligned: args[0] = source ptr, dest_ptr = result storage
                if let Some(dptr) = dest_ptr {
                    self.operand_to_x0(&args[0]);
                    self.state.emit("    ldr q0, [x0]");
                    self.load_ptr_to_reg(dptr, "x0");
                    self.state.emit("    str q0, [x0]");
                }
            }
            IntrinsicOp::Storedqu => {
                // Store 128-bit unaligned: dest_ptr = target ptr, args[0] = source data ptr
                if let Some(ptr) = dest_ptr {
                    self.operand_to_x0(&args[0]);
                    self.state.emit("    ldr q0, [x0]");
                    self.load_ptr_to_reg(ptr, "x0");
                    self.state.emit("    str q0, [x0]");
                }
            }
            IntrinsicOp::Pcmpeqb128 => {
                if let Some(dptr) = dest_ptr {
                    self.emit_neon_binary_128(dptr, args, "cmeq");
                }
            }
            IntrinsicOp::Pcmpeqd128 => {
                if let Some(dptr) = dest_ptr {
                    // For 32-bit lane equality, load q regs, use cmeq with .4s arrangement
                    self.operand_to_x0(&args[0]);
                    self.state.emit("    ldr q0, [x0]");
                    if let Operand::Value(v) = &args[1] {
                        self.load_ptr_to_reg(v, "x1");
                    } else {
                        self.operand_to_x0(&args[1]);
                        self.state.emit("    mov x1, x0");
                    }
                    self.state.emit("    ldr q1, [x1]");
                    self.state.emit("    cmeq v0.4s, v0.4s, v1.4s");
                    self.load_ptr_to_reg(dptr, "x0");
                    self.state.emit("    str q0, [x0]");
                }
            }
            IntrinsicOp::Psubusb128 => {
                if let Some(dptr) = dest_ptr {
                    self.emit_neon_binary_128(dptr, args, "uqsub");
                }
            }
            IntrinsicOp::Psubsb128 => {
                if let Some(dptr) = dest_ptr {
                    self.emit_neon_binary_128(dptr, args, "sqsub");
                }
            }
            IntrinsicOp::Por128 => {
                if let Some(dptr) = dest_ptr {
                    self.emit_neon_binary_128(dptr, args, "orr");
                }
            }
            IntrinsicOp::Pand128 => {
                if let Some(dptr) = dest_ptr {
                    self.emit_neon_binary_128(dptr, args, "and");
                }
            }
            IntrinsicOp::Pxor128 => {
                if let Some(dptr) = dest_ptr {
                    self.emit_neon_binary_128(dptr, args, "eor");
                }
            }
            IntrinsicOp::Pmovmskb128 => {
                // Extract the high bit of each byte in a 128-bit vector into a 16-bit mask.
                // NEON has no pmovmskb equivalent, so we use a multi-step sequence:
                //   1. Load 128-bit data into v0
                //   2. Shift right each byte by 7 to isolate the sign bit
                //   3. Multiply by power-of-2 bit positions, then add across lanes
                self.operand_to_x0(&args[0]);
                self.state.emit("    ldr q0, [x0]");
                self.state.emit("    ushr v0.16b, v0.16b, #7");
                // Load bit position constants: [1,2,4,8,16,32,64,128] repeated
                self.state.emit("    movz x0, #0x0201");
                self.state.emit("    movk x0, #0x0804, lsl #16");
                self.state.emit("    movk x0, #0x2010, lsl #32");
                self.state.emit("    movk x0, #0x8040, lsl #48");
                self.state.emit("    fmov d1, x0");
                self.state.emit("    mov v1.d[1], x0");
                self.state.emit("    mul v0.16b, v0.16b, v1.16b");
                // Split and sum each half
                self.state.emit("    ext v1.16b, v0.16b, v0.16b, #8");
                self.state.emit("    addv b0, v0.8b");
                self.state.emit("    umov w0, v0.b[0]");
                self.state.emit("    addv b1, v1.8b");
                self.state.emit("    umov w1, v1.b[0]");
                self.state.emit("    orr w0, w0, w1, lsl #8");
                self.store_scalar_dest(dest, "x0");
            }
            IntrinsicOp::SetEpi8 => {
                if let Some(dptr) = dest_ptr {
                    self.operand_to_x0(&args[0]);
                    self.state.emit("    dup v0.16b, w0");
                    self.load_ptr_to_reg(dptr, "x0");
                    self.state.emit("    str q0, [x0]");
                }
            }
            IntrinsicOp::SetEpi32 => {
                if let Some(dptr) = dest_ptr {
                    self.operand_to_x0(&args[0]);
                    self.state.emit("    dup v0.4s, w0");
                    self.load_ptr_to_reg(dptr, "x0");
                    self.state.emit("    str q0, [x0]");
                }
            }
            IntrinsicOp::Crc32_8 | IntrinsicOp::Crc32_16
            | IntrinsicOp::Crc32_32 | IntrinsicOp::Crc32_64 => {
                let is_64 = matches!(op, IntrinsicOp::Crc32_64);
                let (save_reg, crc_inst) = match op {
                    IntrinsicOp::Crc32_8  => ("w9", "crc32cb w9, w9, w0"),
                    IntrinsicOp::Crc32_16 => ("w9", "crc32ch w9, w9, w0"),
                    IntrinsicOp::Crc32_32 => ("w9", "crc32cw w9, w9, w0"),
                    IntrinsicOp::Crc32_64 => ("x9", "crc32cx w9, w9, x0"),
                    _ => unreachable!(),
                };
                self.operand_to_x0(&args[0]);
                self.state.emit_fmt(format_args!("    mov {}, {}", save_reg, if is_64 { "x0" } else { "w0" }));
                self.operand_to_x0(&args[1]);
                self.state.emit_fmt(format_args!("    {}", crc_inst));
                self.state.emit("    mov x0, x9");
                self.store_scalar_dest(dest, "x0");
            }
            IntrinsicOp::FrameAddress => {
                self.state.emit("    mov x0, x29");
                self.store_scalar_dest(dest, "x0");
            }
            IntrinsicOp::ReturnAddress => {
                // x30 (lr) is clobbered by bl instructions, so read from stack
                self.state.emit("    ldr x0, [x29, #8]");
                self.store_scalar_dest(dest, "x0");
            }
            IntrinsicOp::ThreadPointer => {
                // __builtin_thread_pointer(): read TLS base from tpidr_el0
                self.state.emit("    mrs x0, tpidr_el0");
                self.store_scalar_dest(dest, "x0");
            }
            IntrinsicOp::Fma { f64, neg_product, neg_addend } => {
                let Some(dest) = dest else { return };
                let ty = if *f64 { IrType::F64 } else { IrType::F32 };
                let s = if *f64 { ["d0", "d1", "d2"] } else { ["s0", "s1", "s2"] };
                let a = self.float_operand_to_fp_reg(&args[0], ty, s[0]);
                let b = self.float_operand_to_fp_reg(&args[1], ty, s[1]);
                let c = self.float_operand_to_fp_reg(&args[2], ty, s[2]);
                let d = self.dest_fp_reg(dest).unwrap_or_else(|| s[0].to_string());
                // fmadd: a*b + c; fmsub: c - a*b; fnmsub: a*b - c; fnmadd: -(a*b) - c.
                let mnemonic = match (neg_product, neg_addend) {
                    (false, false) => "fmadd",
                    (true, false) => "fmsub",
                    (false, true) => "fnmsub",
                    (true, true) => "fnmadd",
                };
                self.state.emit_fmt(format_args!("    {mnemonic} {d}, {a}, {b}, {c}"));
                self.finish_float_result(dest, &d, ty);
            }
            IntrinsicOp::SqrtF64 => self.emit_fp_unary(dest, args, "fsqrt", IrType::F64),
            IntrinsicOp::SqrtF32 => self.emit_fp_unary(dest, args, "fsqrt", IrType::F32),
            IntrinsicOp::FabsF64 => self.emit_fp_unary(dest, args, "fabs", IrType::F64),
            IntrinsicOp::FabsF32 => self.emit_fp_unary(dest, args, "fabs", IrType::F32),
            // x86-specific SSE/AES-NI/CLMUL intrinsics - these are x86-only and should
            // not appear in ARM codegen in practice. Cross-compiled code that conditionally
            // uses these behind #ifdef __x86_64__ will have the calls dead-code eliminated.
            // TODO: consider emitting a runtime trap instead of silent zeros
            IntrinsicOp::Aesenc128 | IntrinsicOp::Aesenclast128
            | IntrinsicOp::Aesdec128 | IntrinsicOp::Aesdeclast128
            | IntrinsicOp::Aesimc128 | IntrinsicOp::Aeskeygenassist128
            | IntrinsicOp::Pclmulqdq128
            | IntrinsicOp::Pslldqi128 | IntrinsicOp::Psrldqi128
            | IntrinsicOp::Psllqi128 | IntrinsicOp::Psrlqi128
            | IntrinsicOp::Pshufd128 | IntrinsicOp::Loadldi128
            | IntrinsicOp::Paddw128 | IntrinsicOp::Psubw128
            | IntrinsicOp::Pmulhw128 | IntrinsicOp::Pmaddwd128
            | IntrinsicOp::Pcmpgtw128 | IntrinsicOp::Pcmpgtb128
            | IntrinsicOp::Psllwi128 | IntrinsicOp::Psrlwi128
            | IntrinsicOp::Psrawi128 | IntrinsicOp::Psradi128
            | IntrinsicOp::Pslldi128 | IntrinsicOp::Psrldi128
            | IntrinsicOp::Paddd128 | IntrinsicOp::Psubd128
            | IntrinsicOp::Packssdw128 | IntrinsicOp::Packsswb128 | IntrinsicOp::Packuswb128
            | IntrinsicOp::Punpcklbw128 | IntrinsicOp::Punpckhbw128
            | IntrinsicOp::Punpcklwd128 | IntrinsicOp::Punpckhwd128
            | IntrinsicOp::SetEpi16 | IntrinsicOp::Pinsrw128
            | IntrinsicOp::Pextrw128 | IntrinsicOp::Storeldi128
            | IntrinsicOp::Cvtsi128Si32 | IntrinsicOp::Cvtsi32Si128
            | IntrinsicOp::Cvtsi128Si64
            | IntrinsicOp::Pshuflw128 | IntrinsicOp::Pshufhw128
            | IntrinsicOp::Pinsrd128 | IntrinsicOp::Pextrd128
            | IntrinsicOp::Pinsrb128 | IntrinsicOp::Pextrb128
            | IntrinsicOp::Pinsrq128 | IntrinsicOp::Pextrq128 => {
                // x86-only: zero dest if present
                if let Some(dptr) = dest_ptr {
                    if let Some(slot) = self.state.get_slot(dptr.0) {
                        self.state.emit_fmt(format_args!("    add x9, sp, #{}", slot.0));
                        self.state.emit("    stp xzr, xzr, [x9]");
                    }
                }
            }
        }
    }

    // ---- F128 (long double / IEEE quad precision) soft-float helpers ----
    //
    // On AArch64, long double is IEEE 754 binary128 (16 bytes).
    // Hardware has no quad-precision FP ops, so we use compiler-rt/libgcc soft-float:
    //   Comparison: __eqtf2, __lttf2, __letf2, __gttf2, __getf2
    //   Arithmetic: __addtf3, __subtf3, __multf3, __divtf3
    //   Conversion: __extenddftf2 (f64->f128), __trunctfdf2 (f128->f64)
    // ABI: f128 passed/returned in Q registers (q0, q1). Int result in w0/x0.

}
