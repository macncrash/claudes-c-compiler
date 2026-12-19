//! Optimization passes for the IR.
//!
//! This module contains various optimization passes that transform the IR
//! to produce better code.
//!
//! All optimization levels (-O0 through -O3, -Os, -Oz) run the same full set
//! of passes. While the compiler is still maturing, having separate tiers
//! creates hard-to-find bugs where code works at one level but breaks at
//! another. We always run all passes to maximize test coverage of the
//! optimizer and catch issues early.

mod addr_arg_promote;
pub(crate) mod acc_coalesce;
pub(crate) mod local_bytes;
pub(crate) mod vec_copies;
pub(crate) mod block_place;
mod bound_hoist;
pub(crate) mod cfg_simplify;
pub(crate) mod constant_fold;
pub(crate) mod copy_prop;
pub(crate) mod dce;
pub(crate) mod exit_addr;
mod dead_statics;
mod edge_addr;
pub(crate) mod div_by_const;
mod gep_linear;
mod gep_reassoc;
mod global_promote;
pub(crate) mod gvn;
pub(crate) mod if_convert;
pub(crate) mod inline;
pub(crate) mod ipcp;
pub(crate) mod iv_strength_reduce;
pub(crate) mod iv_widen;
pub(crate) mod lftr;
mod mem_inline;
mod sincos;
mod sroa;
mod vec_split;
pub(crate) mod index_base;
pub(crate) mod licm;
mod ext_elide;
mod step_sink;
mod load_phi;
pub(crate) mod loop_analysis;
pub(crate) mod loop_hoist;
pub(crate) mod loop_promote;
pub(crate) mod loop_layout;
mod loop_unroll;
mod loop_vectorize;
mod outer_vectorize;
mod reduce_vectorize;
pub(crate) mod step_to_load;
pub(crate) mod const_hoist;
pub(crate) mod loop_rotate;
pub(crate) mod mod_ref;
pub(crate) mod narrow;
pub(crate) mod range_fold;
mod phi_cmp;
mod pressure_hoist;
mod remat;
mod resolve_asm;
mod ret_dup;
pub(crate) mod simplify;
pub(crate) mod shrink_split;
pub(crate) mod profile;

use crate::ir::analysis::CfgAnalysis;
use crate::common::fx_hash::FxHashSet;
use crate::ir::reexports::{Instruction, IrFunction, IrModule, Operand};

/// Run a per-function pass only on functions in the visit set.
///
/// `visit` indicates which functions to process in this iteration.
/// `changed` accumulates which functions were modified by any pass
/// (so the next iteration knows what to re-visit).
fn run_on_visited<F>(
    module: &mut IrModule,
    visit: &[bool],
    changed: &mut [bool],
    mut f: F,
) -> usize
where
    F: FnMut(&mut IrFunction) -> usize,
{
    let mut total = 0;
    for (i, func) in module.functions.iter_mut().enumerate() {
        if func.is_declaration {
            continue;
        }
        if i < visit.len() && !visit[i] {
            continue;
        }
        let n = f(func);
        if n > 0 {
            if i < changed.len() {
                changed[i] = true;
            }
            total += n;
        }
    }
    total
}

/// Run GVN, LICM, and IVSR with shared CFG analysis per function.
///
/// For each dirty function, builds CFG/dominator/loop analysis once and passes
/// it to all three passes. This eliminates redundant analysis computation that
/// previously occurred when each pass independently computed build_label_map +
/// build_cfg + compute_dominators (+ find_natural_loops for LICM/IVSR).
///
/// Returns (gvn_changes, licm_changes, ivsr_changes).
fn run_gvn_licm_ivsr_shared(
    module: &mut IrModule,
    visit: &[bool],
    changed: &mut [bool],
    run_gvn: bool,
    run_licm: bool,
    run_ivsr: bool,
    time_passes: bool,
    iter: usize,
) -> (usize, usize, usize) {
    let mut gvn_total = 0usize;
    let mut licm_total = 0usize;
    let mut ivsr_total = 0usize;
    let mr = mod_ref::ModRef::compute(module);

    for (i, func) in module.functions.iter_mut().enumerate() {
        if func.is_declaration {
            continue;
        }
        if i < visit.len() && !visit[i] {
            continue;
        }
        let num_blocks = func.blocks.len();
        if num_blocks == 0 {
            continue;
        }

        // GVN fast path: single-block functions don't need CFG analysis.
        if num_blocks == 1 {
            if run_gvn {
                let n = gvn::run_gvn_function_with(func, Some(&mr));
                if n > 0 {
                    gvn_total += n;
                    if i < changed.len() { changed[i] = true; }
                }
            }
            // LICM and IVSR need loops (>= 2 blocks), so skip.
            continue;
        }

        // Build CFG analysis once for this function.
        let cfg = CfgAnalysis::build(func);

        // Run GVN with shared analysis.
        if run_gvn {
            let t0 = if time_passes { Some(std::time::Instant::now()) } else { None };
            let n = gvn::run_gvn_with_analysis(func, &cfg, Some(&mr));
            if let Some(t0) = t0 {
                eprintln!("[PASS] iter={} gvn (func {}): {:.4}s ({} changes)", iter, func.name, t0.elapsed().as_secs_f64(), n);
            }
            if n > 0 {
                gvn_total += n;
                if i < changed.len() { changed[i] = true; }
            }
        }

        // Run LICM with shared analysis.
        // GVN does not modify the CFG (only replaces operands), so analysis is still valid.
        if run_licm {
            let t0 = if time_passes { Some(std::time::Instant::now()) } else { None };
            let n = licm::licm_with_analysis(func, &cfg);
            if let Some(t0) = t0 {
                eprintln!("[PASS] iter={} licm (func {}): {:.4}s ({} changes)", iter, func.name, t0.elapsed().as_secs_f64(), n);
            }
            if n > 0 {
                licm_total += n;
                if i < changed.len() { changed[i] = true; }
            }
        }

        // Run IVSR with shared analysis.
        // LICM hoists instructions to preheaders but does not add/remove blocks,
        // so CFG analysis is still valid.
        if run_ivsr {
            let t0 = if time_passes { Some(std::time::Instant::now()) } else { None };
            let n = iv_strength_reduce::ivsr_with_analysis(func, &cfg);
            if let Some(t0) = t0 {
                eprintln!("[PASS] iter={} iv_strength_reduce (func {}): {:.4}s ({} changes)", iter, func.name, t0.elapsed().as_secs_f64(), n);
            }
            if n > 0 {
                ivsr_total += n;
                if i < changed.len() { changed[i] = true; }
            }
        }
    }

    if time_passes {
        eprintln!("[PASS] iter={} gvn_total: {} changes", iter, gvn_total);
        eprintln!("[PASS] iter={} licm_total: {} changes", iter, licm_total);
        eprintln!("[PASS] iter={} ivsr_total: {} changes", iter, ivsr_total);
    }

    (gvn_total, licm_total, ivsr_total)
}

/// Run all optimization passes on the module.
///
/// The pass pipeline is:
/// 1. CFG simplification (remove dead blocks, thread jump chains, simplify branches)
/// 2. Copy propagation (replace uses of copies with original values)
/// 3. Algebraic simplification (strength reduction)
/// 4. Constant folding (evaluate const exprs at compile time)
/// 5. GVN / CSE (dominator-based value numbering, eliminates redundant
///    BinOp, UnaryOp, Cmp, Cast, GetElementPtr, and Load across dominated blocks)
/// 6. LICM (hoist loop-invariant code to preheaders)
/// 7. If-conversion (convert branch+phi diamonds to Select)
/// 8. Copy propagation (clean up copies from GVN/simplify/LICM)
/// 9. Dead code elimination (remove dead instructions)
/// 10. CFG simplification (clean up after DCE may have made blocks dead)
/// 11. Dead static function elimination (remove unreferenced internal-linkage functions)
///
struct DisabledPasses {
    cfg: bool,
    copyprop: bool,
    narrow: bool,
    simplify: bool,
    constfold: bool,
    gvn: bool,
    licm: bool,
    ifconv: bool,
    dce: bool,
    ipcp: bool,
}

impl DisabledPasses {
    fn from_env(disabled: &str) -> Self {
        DisabledPasses {
            cfg: disabled.contains("cfg"),
            copyprop: disabled.contains("copyprop"),
            narrow: disabled.contains("narrow"),
            simplify: disabled.contains("simplify"),
            constfold: disabled.contains("constfold"),
            gvn: disabled.contains("gvn"),
            licm: disabled.contains("licm"),
            ifconv: disabled.contains("ifconv"),
            dce: disabled.contains("dce"),
            ipcp: disabled.contains("ipcp"),
        }
    }
}

/// Fold loads of known local bytes, and clear what that leaves: the stores to
/// a local no longer read, and branches on the result.
fn fold_local_bytes(module: &mut IrModule) {
    if local_bytes::fold_module(module) == 0 {
        return;
    }
    for func in module.functions.iter_mut().filter(|f| !f.is_declaration) {
        copy_prop::propagate_copies(func);
        if dce::eliminate_unread_local_stores(func) > 0 {
            dce::eliminate_dead_code(func);
        }
    }
}

/// Run Phase 0: function inlining and post-inline optimization passes.
fn run_inline_phase(module: &mut IrModule, disabled: &str) {
    if disabled.contains("inline") {
        return;
    }
    // Before inlining too: a helper this folds is small enough to inline.
    if !disabled.contains("local_bytes") {
        fold_local_bytes(module);
    }
    // The inliner sizes a callee by its blocks as lowered. Code written
    // with a label and a goto per step (generated C) has several jump-only
    // blocks for each real one, and a four-block helper looked like
    // thirteen: merge those first so the limits see the function's shape.
    if !disabled.contains("pre_inline_cfg") {
        for func in module.functions.iter_mut().filter(|f| !f.is_declaration) {
            cfg_simplify::simplify_cfg(func);
        }
    }
    inline::run(module);
    if !disabled.contains("local_bytes") {
        fold_local_bytes(module);
    }

    // After inlining, convert extern inline gnu_inline functions to declarations.
    // These function bodies were only needed for inlining; they must not be emitted
    // as standalone definitions because their internal calls (e.g., `call btowc`)
    // would resolve to the local definition instead of the external library symbol,
    // causing infinite recursion. Converting to declarations ensures any remaining
    // (non-inlined) calls resolve to the external symbol at link time.
    for func in &mut module.functions {
        if func.is_gnu_inline_def && !func.is_declaration {
            func.is_declaration = true;
            func.blocks.clear();
        }
    }

    crate::ir::mem2reg::promote_allocas_with_params(module);
    constant_fold::run(module);
    copy_prop::run(module);
    simplify::run(module);
    constant_fold::run(module);
    copy_prop::run(module);
    // A local passed by address to an inlined callee (`find(key, &v)`) was
    // still reached through `gep v, 0` and the callee's promoted parameter
    // (a phi where the call sat in a loop). Simplification made the GEP a
    // copy and the uses read v directly; with the dead copies and phis gone,
    // v is only loaded and stored, so promote it now. Only in functions with
    // such a local: DCE this early changes what later passes see elsewhere.
    for func in module.functions.iter_mut().filter(|f| !f.is_declaration && copied_scalar_alloca(f)) {
        dce::eliminate_dead_code(func);
        crate::ir::mem2reg::promote_function_allocas(func);
    }
    resolve_asm::resolve_inline_asm_symbols(module);

    // Locals whose address only goes to calls that do not keep it (`f(&n)`)
    // live in registers, copied to memory just around those calls.
    if !disabled.contains("addr_arg_promote") {
        addr_arg_promote::promote_module(module);
    }

    // File-scope variables a call-free loop updates (an inlined generator's
    // state) live in registers through the loop.
    if !disabled.contains("global_promote") {
        global_promote::promote_module(module);
    }
}

/// Without strict aliasing (-fno-strict-aliasing, -O0, a translation unit
/// using `may_alias`, or CCC_DISABLE_PASSES=tbaa), every access may alias
/// any other: lowering's alias classes are dropped.
pub(crate) fn clear_alias_classes(module: &mut IrModule) {
    for inst in module.functions.iter_mut().flat_map(|f| &mut f.blocks).flat_map(|b| &mut b.instructions) {
        if let Instruction::Load { alias, .. } | Instruction::Store { alias, .. } = inst {
            *alias = crate::common::types::AliasClass::ANY;
        }
    }
}

/// Copies of exactly a scalar local's size into or out of it become a load
/// and a store, so the first mem2reg promotes the local (`memcpy(&v, p, 4)`,
/// an unaligned read). Only where unaligned accesses are fine.
pub(crate) fn scalarize_local_copies(module: &mut IrModule, target: crate::backend::Target) {
    if !matches!(target, crate::backend::Target::Aarch64 | crate::backend::Target::X86_64)
        || std::env::var("CCC_DISABLE_PASSES").is_ok_and(|d| d.contains("mem_inline")) {
        return;
    }
    for func in module.functions.iter_mut().filter(|f| !f.is_declaration) {
        mem_inline::scalarize_local_copies(func);
    }
}

/// Whether a register-sized alloca is read by a Copy or a phi (its address
/// left over from an inlined call), which keeps mem2reg from promoting it.
fn copied_scalar_alloca(func: &IrFunction) -> bool {
    let small: FxHashSet<u32> = func.blocks.iter().flat_map(|b| &b.instructions)
        .filter_map(|i| match i {
            Instruction::Alloca { dest, size, volatile: false, .. } if *size <= 8 => Some(dest.0),
            _ => None,
        })
        .collect();
    func.blocks.iter().flat_map(|b| &b.instructions).any(|i| match i {
        Instruction::Copy { src: Operand::Value(v), .. } => small.contains(&v.0),
        Instruction::Phi { incoming, .. } => incoming.iter().any(|(op, _)| matches!(op, Operand::Value(v) if small.contains(&v.0))),
        _ => false,
    })
}

/// All optimization levels run the same pipeline with the same number of
/// iterations. The `opt_level` parameter is accepted for API compatibility
/// but currently ignored -- all levels behave identically.
///
/// **Why single-level optimization matters for this project:**
///
/// Having multiple optimization tiers (e.g., -O0 doing minimal work, -O1 doing
/// partial work, -O2 doing full work) is exponentially harder to test. Each tier
/// is a separate code path through the optimizer, and bugs that only appear at
/// one level are extremely difficult to reproduce and diagnose. For a compiler
/// that is still maturing and being validated against hundreds of real-world
/// projects (Linux kernel, PostgreSQL, Redis, etc.), a single optimization level
/// ensures that:
///
/// 1. Every test run exercises every optimization pass. A bug in GVN or LICM
///    will be caught even when testing with `-O0`, rather than hiding until a
///    user happens to compile with `-O2`.
/// 2. The number of configurations to validate stays linear (N architectures)
///    rather than quadratic (N architectures × M optimization levels).
/// 3. Build system interactions are predictable — the same code is always
///    generated regardless of which `-O` flag a project's Makefile passes.
///
/// The `optimize` and `optimize_size` booleans on the Driver still control the
/// `__OPTIMIZE__` and `__OPTIMIZE_SIZE__` predefined macros, which build systems
/// like the Linux kernel depend on (e.g., `BUILD_BUG()` uses `__OPTIMIZE__` to
/// select between a noreturn function call and a no-op). The actual pass pipeline
/// is unaffected by these flags.
pub(crate) fn run_passes(module: &mut IrModule, _opt_level: u32, target: crate::backend::Target, wrapv: bool) {
    let disabled = std::env::var("CCC_DISABLE_PASSES").unwrap_or_default();
    if disabled.contains("all") {
        return;
    }

    run_inline_phase(module, &disabled);
    // Local structs reached only at constant offsets: one local per field,
    // promoted (see sroa.rs). Little-endian targets only.
    if matches!(target, crate::backend::Target::Aarch64 | crate::backend::Target::X86_64) && !disabled.contains("sroa") {
        for func in module.functions.iter_mut().filter(|f| !f.is_declaration) {
            // More than once: a local copied whole into another is split
            // after the one it is copied to.
            for _ in 0..8 {
                if sroa::split_function(func) == 0 {
                    break;
                }
                crate::ir::mem2reg::promote_function_allocas(func);
            }
        }
    }
    // Local arrays of vectors: one local per vector (see vec_split.rs).
    if target == crate::backend::Target::Aarch64 && !disabled.contains("vec_split") {
        for func in module.functions.iter_mut().filter(|f| !f.is_declaration) {
            vec_split::split_function(func);
        }
    }
    constant_fold::resolve_remaining_is_constant(module);
    if !disabled.contains("constfold") {
        constant_fold::fold_const_global_loads(module);
    }

    let iterations = 3;
    let num_funcs = module.functions.len();
    let mut dirty = vec![true; num_funcs];
    let dis = DisabledPasses::from_env(&disabled);

    // `changed` accumulates which functions were modified during each iteration.
    let mut changed = vec![false; num_funcs];

    let time_passes = std::env::var("CCC_TIME_PASSES").is_ok();

    // Per-pass change counts from the previous iteration, used for skip decisions.
    // Pass indices: 0=cfg1, 1=copyprop1, 2=narrow, 3=simplify, 4=constfold,
    //               5=gvn, 6=licm, 7=ifconv, 8=copyprop2, 9=dce, 10=cfg2
    const NUM_PASSES: usize = 11;
    let mut prev_pass_changes = [usize::MAX; NUM_PASSES]; // MAX = "assume changed" for iter 0

    // Track first iteration's total changes for diminishing-returns early exit.
    let mut iter0_total_changes = 0usize;

    for iter in 0..iterations {
        let mut total_changes = 0usize;
        let mut total_changes_excl_dce = 0usize; // Exclude DCE for diminishing-returns check
        let mut cur_pass_changes = [0usize; NUM_PASSES];

        // Clear the changed accumulator for this iteration
        changed.iter_mut().for_each(|c| *c = false);

        macro_rules! timed_pass {
            ($name:expr, $body:expr) => {{
                if time_passes {
                    let t0 = std::time::Instant::now();
                    let n = $body;
                    let elapsed = t0.elapsed().as_secs_f64();
                    eprintln!("[PASS] iter={} {}: {:.4}s ({} changes)", iter, $name, elapsed, n);
                    n
                } else {
                    $body
                }
            }};
        }

        // Helper: check if a pass should run based on upstream pass changes.
        // A pass runs if it or any of its upstream passes made changes last iteration.
        // On iteration 0, all passes run (prev_pass_changes are MAX).
        //
        // Pass dependency graph (which passes create opportunities for which):
        //   cfg_simplify → copy_prop, gvn, dce (simpler CFG)
        //   copy_prop → simplify, constfold, gvn, narrow (propagated values)
        //   narrow → simplify, constfold (smaller types)
        //   simplify → constfold, copy_prop, gvn (reduced expressions, folded casts to copies)
        //   constfold → cfg_simplify, copy_prop, dce (constant branches/dead code, folded exprs to copies)
        //   gvn → copy_prop, dce (eliminated redundant computations)
        //   licm → copy_prop, dce (hoisted code)
        //   if_convert → copy_prop, dce (eliminated branches)
        //   dce → cfg_simplify (empty blocks)
        macro_rules! should_run {
            ($self_idx:expr, $($upstream:expr),*) => {{
                prev_pass_changes[$self_idx] > 0 $(|| prev_pass_changes[$upstream] > 0)*
            }};
        }

        // Phase 1: CFG simplification
        // Upstream: constfold (constant branches), dce (empty blocks)
        if !dis.cfg && should_run!(0, 4, 9) {
            let n = timed_pass!("cfg_simplify1", run_on_visited(module, &dirty, &mut changed, cfg_simplify::run_function));
            cur_pass_changes[0] = n;
            total_changes += n;
            total_changes_excl_dce += n;
        }

        // Phase 2: Copy propagation
        // Upstream: cfg_simplify (simpler CFG), gvn (eliminated exprs), licm (hoisted code), if_convert
        if !dis.copyprop && should_run!(1, 0, 5, 6, 7) {
            let n = timed_pass!("copy_prop1", run_on_visited(module, &dirty, &mut changed, copy_prop::propagate_copies));
            cur_pass_changes[1] = n;
            total_changes += n;
            total_changes_excl_dce += n;
        }

        // Phase 2a: Division-by-constant strength reduction (first iteration only).
        // Replaces slow div/idiv instructions with fast multiply-and-shift sequences.
        // Run early so subsequent passes (narrowing, simplify, constant folding, DCE)
        // can optimize the expanded instruction sequences.
        //
        // Disabled on i686: the pass generates I64 multiply + shift-right-32 sequences
        // to extract the high 32 bits of a widened multiplication. The i686 backend
        // cannot execute 64-bit arithmetic correctly (it truncates to 32 bits), so these
        // sequences produce wrong results. Fall back to hardware idiv/div instead.
        // TODO: Re-enable once i686 has proper 64-bit arithmetic support, or implement
        // a 32-bit-aware variant that uses single-operand imull for mulhi.
        if iter == 0 && !disabled.contains("divconst") && !target.is_32bit() {
            let n = timed_pass!("div_by_const", run_on_visited(module, &dirty, &mut changed, div_by_const::div_by_const_function));
            total_changes += n;
            total_changes_excl_dce += n;
        }

        // Phase 2b: Integer narrowing
        // Upstream: copy_prop (propagated values expose narrowing)
        if !dis.narrow && should_run!(2, 1) {
            let n = timed_pass!("narrow", run_on_visited(module, &dirty, &mut changed, narrow::narrow_function));
            cur_pass_changes[2] = n;
            total_changes += n;
            total_changes_excl_dce += n;
        }

        // Phase 3: Algebraic simplification
        // Upstream: copy_prop (propagated values), narrow (smaller types),
        //           if_convert (selects, e.g. from && and ||), copy_prop2
        if !dis.simplify && should_run!(3, 1, 2, 7, 8) {
            let n = timed_pass!("simplify", run_on_visited(module, &dirty, &mut changed, simplify::simplify_function));
            cur_pass_changes[3] = n;
            total_changes += n;
            total_changes_excl_dce += n;
        }

        // Phase 4: Constant folding
        // Upstream: copy_prop (propagated constants), narrow, simplify (reduced exprs),
        //           if_convert (creates Select that constfold can fold with known-constant cond),
        //           copy_prop2 (propagates constants into Select/Cmp operands after if_convert)
        if !dis.constfold && should_run!(4, 1, 2, 3, 7, 8) {
            let n = timed_pass!("constfold", run_on_visited(module, &dirty, &mut changed, constant_fold::fold_function));
            cur_pass_changes[4] = n;
            total_changes += n;
            total_changes_excl_dce += n;
        }

        // Phase 4a: Comparisons decided by value ranges and dominating branch
        // conditions. Same upstream passes as constfold; its folds count as
        // constfold's, which they feed (constant branches, dead code).
        if !disabled.contains("range_fold") && should_run!(4, 1, 2, 3, 7, 8) {
            let n = timed_pass!("range_fold", run_on_visited(module, &dirty, &mut changed, range_fold::range_fold_function));
            cur_pass_changes[4] += n;
            total_changes += n;
            total_changes_excl_dce += n;
        }

        // Phase 4b: Full unrolling of small constant-trip loops (first
        // iteration only, once constants have propagated into their bounds).
        // Counted as a CFG change: copy propagation, constant folding and
        // GVN then clean up the copies.
        if iter == 0 && !disabled.contains("loop_unroll") {
            let mut next_block_id = module
                .functions
                .iter()
                .flat_map(|f| f.blocks.iter())
                .map(|b| b.label.0)
                .max()
                .unwrap_or(0)
                + 1;
            let n = timed_pass!("loop_unroll", {
                let mut unrolled = 0usize;
                for (i, func) in module.functions.iter_mut().enumerate() {
                    if !dirty[i] || func.is_declaration || func.blocks.is_empty() {
                        continue;
                    }
                    let c = loop_unroll::unroll_function_with_labels(func, &mut next_block_id);
                    if c > 0 {
                        changed[i] = true;
                        unrolled += c;
                    }
                }
                unrolled
            });
            cur_pass_changes[0] += n;
            total_changes += n;
            total_changes_excl_dce += n;
        }

        // Phases 5-6a: GVN + LICM + IVSR with shared CFG analysis.
        //
        // These three passes all need CFG + dominator + loop analysis. Since GVN
        // does not modify the CFG (it only replaces instruction operands within
        // existing blocks), the analysis computed for GVN remains valid for LICM
        // and IVSR. We compute it once per function and share it across all three.
        {
            let run_gvn = !dis.gvn && should_run!(5, 0, 1, 3);
            let run_licm = !dis.licm && should_run!(6, 0, 1, 5);
            let run_ivsr = iter == 0 && !disabled.contains("ivsr");

            if run_gvn || run_licm || run_ivsr {
                let (gvn_n, licm_n, ivsr_n) = run_gvn_licm_ivsr_shared(
                    module, &dirty, &mut changed,
                    run_gvn, run_licm, run_ivsr,
                    time_passes, iter,
                );
                cur_pass_changes[5] = gvn_n;
                total_changes += gvn_n;
                total_changes_excl_dce += gvn_n;
                cur_pass_changes[6] = licm_n;
                total_changes += licm_n;
                total_changes_excl_dce += licm_n;
                total_changes += ivsr_n;
                total_changes_excl_dce += ivsr_n;
            }
        }

        // Phase 7: If-conversion
        // Upstream: cfg_simplify (simpler CFG), constfold (simplified conditions)
        if !dis.ifconv && should_run!(7, 0, 4) {
            let n = timed_pass!("if_convert", run_on_visited(module, &dirty, &mut changed, if_convert::if_convert_function));
            cur_pass_changes[7] = n;
            total_changes += n;
            total_changes_excl_dce += n;
        }

        // Phase 8: Copy propagation again
        // Upstream: simplify (folded casts to copies), constfold (folded exprs to copies),
        //           gvn (produced copies), licm (hoisted code), if_convert (select values)
        // Note: simplify and constfold run earlier in this iteration, so we check
        // cur_pass_changes for them (not just prev_pass_changes via should_run!).
        if !dis.copyprop && (should_run!(8, 5, 6, 7) || cur_pass_changes[3] > 0 || cur_pass_changes[4] > 0) {
            let n = timed_pass!("copy_prop2", run_on_visited(module, &dirty, &mut changed, copy_prop::propagate_copies));
            cur_pass_changes[8] = n;
            total_changes += n;
            total_changes_excl_dce += n;
        }

        // Phase 9: Dead code elimination
        // Upstream: gvn, licm, if_convert, copy_prop2 (produced dead instructions)
        // Note: DCE changes are excluded from the diminishing-returns comparison
        // (total_changes_excl_dce) because DCE is a cleanup pass that removes dead
        // instructions. Its large change count (often 5000+ in iteration 0) inflates
        // iter0_total_changes, and by removing instructions, DCE actually reduces
        // the work subsequent passes can do in later iterations. This combination
        // causes the diminishing-returns heuristic to exit too early, preventing
        // the optimizer from completing multi-iteration constant propagation chains
        // (e.g., kernel's cpucap_is_possible switch folding through inlined
        // system_supports_sme -> alternative_has_cap_unlikely -> cpucap_is_possible).
        if !dis.dce && should_run!(9, 5, 6, 7, 8) {
            let n = timed_pass!("dce", run_on_visited(module, &dirty, &mut changed, dce::eliminate_dead_code));
            cur_pass_changes[9] = n;
            total_changes += n;
            // Intentionally NOT added to total_changes_excl_dce
        }

        // Phase 10: CFG simplification again
        // Upstream: constfold (constant branches), dce (dead blocks), if_convert
        if !dis.cfg && should_run!(10, 4, 7, 9) {
            let n = timed_pass!("cfg_simplify2", run_on_visited(module, &dirty, &mut changed, cfg_simplify::run_function));
            cur_pass_changes[10] = n;
            total_changes += n;
            total_changes_excl_dce += n;
        }

        // Phase 10.5: Interprocedural constant propagation (IPCP).
        // Run on every iteration, not just iter 0, because later iterations may
        // have simplified call arguments to constants (e.g., phi nodes collapsed
        // after CFG simplification resolved dead branches from IS_ENABLED() checks).
        let mut ipcp_changes = 0;
        if !dis.ipcp {
            ipcp_changes = timed_pass!("ipcp", ipcp::run(module));
            if ipcp_changes > 0 {
                changed.iter_mut().for_each(|c| *c = true);
            }
            total_changes += ipcp_changes;
            total_changes_excl_dce += ipcp_changes;
        }

        if iter == 0 {
            iter0_total_changes = total_changes_excl_dce;
        }

        // Early exit: if no passes changed anything, additional iterations are useless.
        if total_changes == 0 {
            break;
        }

        // Diminishing returns: if this iteration produced very few changes relative
        // to the first iteration, another iteration is unlikely to be worthwhile.
        // The optimizer converges quickly: typically iter 0 finds ~264K changes,
        // iter 1 finds ~10K, iter 2 finds ~200. Stopping when an iteration yields
        // less than 5% of the first iteration's output saves one full pipeline
        // iteration with negligible impact on optimization quality.
        //
        // We use total_changes_excl_dce for this comparison because DCE is a
        // cleanup pass whose large change count (removing dead instructions)
        // inflates iter0's total and makes subsequent iterations look like
        // diminishing returns even when they're still making meaningful progress.
        // DCE also reduces the number of instructions available for other passes,
        // naturally lowering their change counts in later iterations.
        //
        // Exception: if IPCP made changes this iteration, always run another
        // iteration regardless of diminishing returns. IPCP changes (constant
        // argument propagation, dead call elimination) create opportunities for
        // constant folding, DCE, and CFG simplification that require a full pass
        // to clean up. Without this, dead code referencing undefined symbols
        // (like the kernel's convert_to_fxsr) would survive.
        // We require iter > 1 (at least 2 full iterations) because multi-step
        // constant propagation chains (e.g., kernel's switch folding through
        // inlined cpucap_is_possible -> alternative_has_cap_unlikely) need at
        // least 2 iterations to complete: iter0 for initial folding, iter1 for
        // propagating results through the control flow.
        const DIMINISHING_RETURNS_FACTOR: usize = 20; // 1/20 = 5% threshold
        if iter > 1 && ipcp_changes == 0 && iter0_total_changes > 0
            && total_changes_excl_dce * DIMINISHING_RETURNS_FACTOR < iter0_total_changes
        {
            break;
        }

        // Save per-pass change counts for next iteration's skip decisions.
        prev_pass_changes = cur_pass_changes;

        // Prepare dirty set for next iteration: only re-visit functions that changed.
        std::mem::swap(&mut dirty, &mut changed);
    }

    // Phase 9b: Small constant-length memcpy/memset calls (lengths that
    // became constant during optimization) done in place.
    if !disabled.contains("mem_inline") {
        let wide = matches!(target, crate::backend::Target::Aarch64 | crate::backend::Target::X86_64);
        for func in module.functions.iter_mut().filter(|f| !f.is_declaration) {
            if mem_inline::inline_function(func, wide) > 0 {
                copy_prop::propagate_copies(func);
            }
        }
    }

    // Phase 9c: Loads whose location holds a known value on every path to
    // them (stored or loaded before, in a predecessor or across a merge)
    // read that value, through phis where paths meet.
    if !disabled.contains("load_phi") {
        let mut changed = vec![false; module.functions.len()];
        if load_phi::load_phis_module(module, &mut changed) > 0 {
            for (func, _) in module.functions.iter_mut().zip(&changed).filter(|(_, c)| **c) {
                copy_prop::propagate_copies(func);
                dce::eliminate_dead_code(func);
                // A merged load is now a phi a block may only test: edges
                // whose own branch decides that test skip the block.
                if !disabled.contains("range_fold") && range_fold::thread_decided_tests(func) > 0 {
                    cfg_simplify::run_function(func);
                }
            }
        }
    }

    // Phase 9d: Locals whose loads 9b and 9c turned into values (a
    // `memcpy(&v, ...)` into one) are now only stored: drop the stores.
    if !disabled.contains("unread_locals") {
        for func in module.functions.iter_mut().filter(|f| !f.is_declaration) {
            if dce::eliminate_unread_local_stores(func) > 0 {
                dce::eliminate_dead_code(func);
            }
        }
    }

    // Phase 10a: Move loads an exit test reads from memory the loop never
    // writes out of the loop, so iv_widen and lftr see a loop-invariant bound.
    if !disabled.contains("bound_hoist") {
        let mr = mod_ref::ModRef::compute(module);
        for func in module.functions.iter_mut().filter(|f| !f.is_declaration) {
            bound_hoist::hoist_function(func, &mr);
        }
    }

    // Phase 10b: Widen signed 32-bit loop counters to 64 bits (after narrowing
    // has produced their I32 increments), then fold the copies it leaves.
    // Not with -fwrapv: the widened counter assumes signed overflow is UB.
    if !wrapv && !disabled.contains("iv_widen") {
        for func in module.functions.iter_mut().filter(|f| !f.is_declaration) {
            if iv_widen::widen_function(func) > 0 {
                copy_prop::propagate_copies(func);
                dce::eliminate_dead_code(func);
            }
        }
    }
    // Phase 10c: Move each loop's exit test off a counter that is otherwise
    // only stepped or shifted, so one induction variable remains. Also
    // assumes the counter does not wrap.
    if !wrapv && !disabled.contains("lftr") {
        for func in module.functions.iter_mut().filter(|f| !f.is_declaration) {
            if lftr::lftr_function(func) > 0 {
                copy_prop::propagate_copies(func);
                dce::eliminate_dead_code(func);
            }
        }
    }

    // Phase 10c1: Loops rewriting each element of an array in place with
    // one lane operation do 16 bytes at a time (AArch64 NEON).
    if target == crate::backend::Target::Aarch64 && !disabled.contains("loop_vectorize") {
        loop_vectorize::vectorize_module(module);
    }
    // Phase 10c1a: An outer loop around a counted inner loop of float sums
    // does four outer iterations at a time, one per lane, behind a run-time
    // check that its stores write nothing it reads (AArch64 NEON). Before
    // reduce_vectorize, which would otherwise take the inner loop.
    if target == crate::backend::Target::Aarch64 && !disabled.contains("outer_vectorize") {
        outer_vectorize::vectorize_module(module);
    }
    // Phase 10c1b: Loops adding float terms into sums do four iterations at
    // a time, each sum's additions kept in order (AArch64 NEON).
    if target == crate::backend::Target::Aarch64 && !disabled.contains("reduce_vectorize") {
        reduce_vectorize::vectorize_module(module);
    }

    // Phase 10c2: Cancel terms between the offsets of GEP chains
    // (p->a[x / 6][x % 6] is p + 8 x).
    if !disabled.contains("gep_linear") {
        for func in module.functions.iter_mut().filter(|f| !f.is_declaration) {
            if gep_linear::cancel_function(func) > 0 {
                dce::eliminate_dead_code(func);
            }
        }
    }

    // Phase 10d: Hoist instructions that end several live ranges to where
    // their operands are defined.
    if !disabled.contains("pressure_hoist") {
        for func in module.functions.iter_mut().filter(|f| !f.is_declaration) {
            pressure_hoist::hoist_function(func);
        }
    }

    // Phase 10e: Move constant GEP offsets past variable ones so the
    // backend folds them into loads and stores.
    if !disabled.contains("gep_reassoc") {
        for func in module.functions.iter_mut().filter(|f| !f.is_declaration) {
            if gep_reassoc::reassociate_function(func, target == crate::backend::Target::Aarch64)
                + gep_reassoc::hoist_invariant_subtrahends(func) > 0
            {
                copy_prop::propagate_copies(func);
                dce::eliminate_dead_code(func);
            }
        }
    }

    // Phase 10e2: Recompute after a loop the element addresses it also
    // accesses inside, so the backend folds them into the loop's accesses.
    if target == crate::backend::Target::Aarch64 && !disabled.contains("exit_addr") {
        for func in module.functions.iter_mut().filter(|f| !f.is_declaration) {
            exit_addr::split_function(func);
        }
    }

    // Phase 10e3: Recompute on the edge into a phi a constant-offset
    // address its block only accesses through, so the access folds it.
    if !disabled.contains("edge_addr") {
        edge_addr::split_module(module);
    }

    // Phase 10f: Recompute cheap values in blocks of leaf functions where
    // more values are live than the caller-saved registers hold (AArch64).
    if target == crate::backend::Target::Aarch64 && !disabled.contains("remat") {
        for func in module.functions.iter_mut().filter(|f| !f.is_declaration) {
            if let Some(budget) = remat::aarch64_leaf_budget(func) {
                if remat::remat_function(func, budget) > 0 {
                    dce::eliminate_dead_code(func);
                }
            }
        }
    }

    // Phase 10g: Give each predecessor of a small return block its own
    // copy, so early exits return their constant directly.
    if !disabled.contains("ret_dup") {
        let mut dup = vec![false; module.functions.len()];
        if ret_dup::duplicate_returns(module, &mut dup) > 0 {
            for (func, _) in module.functions.iter_mut().zip(&dup).filter(|(_, d)| **d) {
                constant_fold::fold_function(func);
                copy_prop::propagate_copies(func);
                dce::eliminate_dead_code(func);
                cfg_simplify::simplify_cfg(func);
            }
        }
    }

    // Phase 10g2: A flag each predecessor computed with the same compare,
    // only branched on where they meet, compared there instead.
    if !disabled.contains("phi_cmp") {
        for func in module.functions.iter_mut().filter(|f| !f.is_declaration) {
            if phi_cmp::sink_compares(func) > 0 {
                dce::eliminate_dead_code(func);
            }
        }
    }

    // Phase 10h: Extensions of 8-, 16- and 32-bit values that their loads
    // already made, through phis, int operations whose sign extension
    // no use reads made unsigned, and truncations no use reads above the
    // kept bits dropped (AArch64).
    if target == crate::backend::Target::Aarch64 && !disabled.contains("ext_elide") {
        for func in module.functions.iter_mut().filter(|f| !f.is_declaration) {
            // (The copies left are read through, so a step reads the
            // counter itself rather than its elided extension.)
            if ext_elide::elide_extensions(func) > 0 {
                copy_prop::propagate_copies(func);
                dce::eliminate_dead_code(func);
            }
        }
    }

    // Phase 10i: Move each loop counter's step below the counter's last use
    // in its block, so phi elimination's back-edge copy can be coalesced.
    if !disabled.contains("step_sink") {
        for func in module.functions.iter_mut().filter(|f| !f.is_declaration) {
            step_sink::sink_steps(func);
        }
    }

    // Phase 10j: Move indexed addresses down to their load or store, so
    // the backend folds them into it (AArch64).
    if target == crate::backend::Target::Aarch64 && !disabled.contains("addr_sink") {
        for func in module.functions.iter_mut().filter(|f| !f.is_declaration) {
            step_sink::sink_addresses(func);
        }
    }

    // Phase 10j2: A load of the word after another load's, moved up next
    // to it, so the backend pairs them (AArch64).
    if target == crate::backend::Target::Aarch64 && !disabled.contains("load_group") {
        for func in module.functions.iter_mut().filter(|f| !f.is_declaration) {
            step_sink::group_loads(func);
        }
    }

    // Phase 10k: Constant GEP offsets no add immediate holds, taken from an
    // earlier GEP of the same base within one (AArch64).
    if target == crate::backend::Target::Aarch64 && !disabled.contains("gep_reassoc") {
        for func in module.functions.iter_mut().filter(|f| !f.is_declaration) {
            gep_reassoc::chain_large_offsets(func);
        }
    }

    // Phase 10l: sin(x) and cos(x) of one x in one call (Apple's
    // __sincos_stret; AArch64, where ccc returns its HFA in registers).
    if target == crate::backend::Target::Aarch64 && crate::common::types::target_is_darwin()
        && !disabled.contains("sincos")
    {
        for func in module.functions.iter_mut().filter(|f| !f.is_declaration) {
            sincos::fuse_function(func);
        }
    }

    // Phase 11: Dead static function elimination.
    // After all optimizations, remove internal-linkage (static) functions that are
    // never referenced by any other function or global initializer. This is critical
    // for `static inline` functions from headers: after intra-procedural optimizations
    // eliminate dead code paths (e.g., `if (1 || expr)` removes the else branch),
    // some static inline callees may become completely unreferenced and can be removed.
    // Without this, the dead functions may reference undefined external symbols
    // (e.g., kernel's `___siphash_aligned` calling `__siphash_aligned` which doesn't
    // exist on x86 where CONFIG_HAVE_EFFICIENT_UNALIGNED_ACCESS is set).
    dead_statics::eliminate_dead_static_functions(module);
}
