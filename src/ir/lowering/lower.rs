//! Core lowering logic: AST -> alloca-based IR.
//!
//! This file contains the `Lowerer` struct and its primary methods:
//! - Construction and top-level orchestration (`lower()`)
//! - IR emission helpers (fresh_value, emit, terminate, etc.)
//! - Scope management delegation
//! - Enum/label helpers and string/array init helpers
//!
//! Function lowering pipeline is in `func_lowering.rs`, global declaration
//! lowering and declaration analysis are in `global_decl.rs`.
//!
//! Data structure definitions are in `definitions.rs`, per-function state in
//! `func_state.rs`, and type-system state in `frontend::sema::type_context`.

use crate::common::types::AliasClass;
use std::cell::RefCell;
use std::mem::Discriminant;
use crate::common::fx_hash::{FxHashMap, FxHashSet};
use crate::common::error::DiagnosticEngine;
use crate::common::source::Span;
use crate::frontend::parser::ast::{
    DerivedDeclarator,
    Expr,
    ExprId,
    ExternalDecl,
    ParamDecl,
    TranslationUnit,
    TypeSpecifier,
};
use crate::frontend::sema::{FunctionInfo, ExprTypeMap, ConstMap, GenericAssocTypeMap};
use crate::ir::reexports::{
    BasicBlock,
    BlockId,
    CallInfo,
    Instruction,
    IrBinOp,
    IrCmpOp,
    IrConst,
    IrModule,
    Operand,
    Terminator,
    Value,
};
use crate::common::types::{AccessQuals, AddressSpace, IrType, CType};
use crate::backend::Target;
use super::definitions::*;
use super::func_state::FunctionBuildState;
use crate::frontend::sema::type_context::TypeContext;

/// Most bytes of a local cleared with stores; memset does the rest.
const MAX_ZEROED_BY_STORES: usize = 256;

pub(super) type ExprCTypeCacheEntry = (Discriminant<Expr>, Span, Option<CType>);
pub(super) type TypeScopeLocalShadow = (String, Option<LocalInfo>, Option<String>);

/// Lowers AST to IR (alloca-based, not yet SSA).
pub struct Lowerer {
    /// Target architecture, used for ABI-specific lowering decisions
    pub(super) target: Target,
    /// Contract a * b + c into one fused multiply-add within an expression
    /// (-ffp-contract=on, the default; off with -ffp-contract=off).
    pub(super) fp_contract: bool,
    pub(super) next_label: u32,
    pub(super) next_string: u32,
    pub(super) next_anon_struct: u32,
    /// Counter for unique static local variable names
    pub(super) next_static_local: u32,
    pub(super) module: IrModule,
    /// Per-function build state. None between functions, Some during lowering.
    pub(super) func_state: Option<FunctionBuildState>,
    // Global variable tracking
    pub(super) globals: FxHashMap<String, GlobalInfo>,
    // Set of known function names
    pub(super) known_functions: FxHashSet<String>,
    // Set of already-defined function bodies
    pub(super) defined_functions: FxHashSet<String>,
    // Set of function names declared with static linkage
    pub(super) static_functions: FxHashSet<String>,
    /// Set of function names declared with __attribute__((error("..."))) or __attribute__((warning("..."))).
    /// Calls to these functions should be treated as unreachable (they are compile-time assertion traps).
    pub(super) error_functions: FxHashSet<String>,
    /// Set of function names declared with __attribute__((noreturn)) or _Noreturn.
    /// After calls to these functions, emit Unreachable to avoid generating dead epilogue code.
    pub(super) noreturn_functions: FxHashSet<String>,
    /// Set of function names declared with __attribute__((fastcall)).
    /// On i386, these use ecx/edx for the first two integer/pointer args.
    pub(super) fastcall_functions: FxHashSet<String>,
    /// Set of function names that have at least one file-scope declaration
    /// without the `inline` specifier OR with `extern`. Per C99 6.7.4p7,
    /// an inline definition is only an "inline definition" (no external def)
    /// if ALL file-scope declarations include `inline` WITHOUT `extern`.
    /// If any declaration lacks `inline` or has `extern`, the definition
    /// provides an external definition.
    pub(super) has_non_inline_decl: FxHashSet<String>,
    /// Type-system state (struct layouts, typedefs, enum constants, type caches)
    pub(super) types: TypeContext,
    /// Metadata about known functions (consolidated FuncSig)
    pub(super) func_meta: FunctionMeta,
    /// Set of emitted global variable names (O(1) dedup)
    pub(super) emitted_global_names: FxHashSet<String>,
    /// Function signatures from semantic analysis.
    /// Used as authoritative source for function return types and parameter types,
    /// reducing the lowerer's need to re-derive type information from the raw AST.
    pub(super) sema_functions: FxHashMap<String, FunctionInfo>,
    /// Expression type annotations from semantic analysis.
    /// Maps `ExprId` keys to their sema-inferred CTypes.
    /// Consulted as a fast O(1) fallback in get_expr_ctype() before the lowerer
    /// does its own (more expensive) type inference using lowering-specific state.
    pub(super) sema_expr_types: ExprTypeMap,
    /// Pre-computed constant expression values from semantic analysis.
    /// Maps `ExprId` keys to their IrConst values.
    /// Consulted as an O(1) fast path in eval_const_expr() before the lowerer
    /// falls back to its own evaluation (which handles lowering-specific cases
    /// like global addresses, func_state const locals, etc.).
    pub(super) sema_const_values: ConstMap,
    /// _Generic association types from sema with enum identity intact, keyed
    /// by the controlling expression's `ExprId` (see resolve_generic_selection_expr).
    pub(super) sema_generic_assoc_types: GenericAssocTypeMap,
    /// Stack of local label scopes from GNU __label__ declarations.
    /// Each entry maps a label name to its scope-qualified name.
    /// When resolving a label, the stack is searched top-down so that
    /// inner __label__ declarations shadow outer ones.
    pub(super) local_label_scopes: Vec<FxHashMap<String, String>>,
    /// Counter for generating unique local label scope IDs.
    pub(super) next_local_label_scope: u32,
    /// Maps C function/variable names to linker symbol overrides from __asm__("label").
    /// E.g., `extern int strerror_r(...) __asm__("__xpg_strerror_r")` maps
    /// "strerror_r" -> "__xpg_strerror_r". Used to redirect calls/references at IR emission.
    pub(super) asm_label_map: FxHashMap<String, String>,
    /// Maps file-scope variable C names to linker symbol overrides from `__asm__("label")`.
    /// Applied at file-scope global reference sites (not post-hoc in `emit`, so
    /// block-scope `extern ... __asm__` and function labels are never double-renamed).
    pub(super) var_asm_label_map: FxHashMap<String, String>,
    /// Undo stack for local/static variable shadows created by enum constants inside
    /// lightweight type-only scopes (`push_type_scope` / `pop_type_scope`).
    pub(super) type_scope_local_shadows: Vec<Vec<TypeScopeLocalShadow>>,
    /// Set while lowering a `for` loop's increment expression whose enum constants
    /// were already collected before the loop body (prevents double evaluation of
    /// self-shadowing enumerators like `enum { A = A + 1 }`).
    pub(super) suppress_expr_enum_collection: bool,
    /// Memoization cache for get_expr_ctype().
    /// Maps `ExprId` keys to their resolved CType plus the Expr discriminant at
    /// insertion time. The discriminant is checked on cache hit to detect address
    /// reuse (ABA): expressions inside TypeSpecifier trees (typeof, _Generic) can
    /// share addresses with different Expr variants in the main AST, so a stale
    /// hit from a prior discriminant must be treated as a miss to avoid returning
    /// the wrong type.
    ///
    /// TODO: Once ExprId is backed by a counter-based scheme instead of pointer
    /// addresses, the ABA discriminant check can be removed entirely.
    pub(super) expr_ctype_cache: RefCell<FxHashMap<ExprId, ExprCTypeCacheEntry>>,
    /// Depth of static initializer lowering. Those paths clone initializer
    /// items into temporaries whose freed addresses the next clone reuses, so
    /// the address-keyed caches above are not consulted while it is nonzero:
    /// a later global's &SA[2] took the cached type of an earlier &SA[0].in[1].
    pub(super) static_init_depth: u32,
    /// Binary operators of the statement being lowered that are not constant
    /// (see eval_const_expr), and the IR types of those asked (get_expr_type).
    /// Keyed by `(ExprId, Span)` so cloned initializer expressions whose heap
    /// addresses get reused within one statement never collide.
    /// Cleared at each statement and declaration (forget_statement_memos).
    pub(super) not_const_binops: RefCell<FxHashSet<(ExprId, Span)>>,
    pub(super) binop_ir_types: RefCell<FxHashMap<(ExprId, Span), IrType>>,
    /// Diagnostic engine for emitting structured errors and warnings during lowering.
    /// Threaded from the driver through the compilation pipeline so that lowering-phase
    /// diagnostics get the same source location rendering and warning control as
    /// parser/sema diagnostics.
    /// Wrapped in RefCell because many lowering methods take &self (not &mut self)
    /// but still need to emit diagnostics (same pattern as expr_ctype_cache).
    pub(super) diagnostics: RefCell<DiagnosticEngine>,
    /// Maps `*const Expr` identity of compound literal nodes to their materialized
    /// anonymous global names. Populated by `materialize_compound_literals_in_expr()`
    /// before `eval_global_addr_expr()` is called, so that compound literals
    /// embedded in pointer arithmetic (e.g., `(char*)(int[]){1,2,3} + 8`)
    /// can be resolved as global addresses.
    ///
    /// Lifetime: entries persist for the entire lowering session since the AST
    /// (and therefore Expr node addresses) lives through the full lowering pass.
    /// If the same compound literal appears in multiple globals, it will be
    /// materialized once and reused via this cache.
    ///
    /// Precondition: callers of `eval_global_addr_expr()` that may encounter
    /// compound literals in arithmetic contexts must first call
    /// `materialize_compound_literals_in_expr()` to populate this map.
    pub(super) materialized_compound_literals: FxHashMap<usize, String>,
    /// Whether GNU89 inline semantics are in effect (-fgnu89-inline, -std=c89, etc).
    /// When true, `extern inline` without `__attribute__((gnu_inline__))` is treated
    /// as an inline-only definition (no external def emitted), matching the behaviour
    /// of GCC in GNU89 mode. The default (false) uses C99 inline semantics.
    pub(super) gnu89_inline: bool,
}

impl Lowerer {
    /// Create a new Lowerer with pre-populated state from semantic analysis.
    ///
    /// The sema-provided TypeContext contains typedefs, enum constants, struct layouts,
    /// and function typedef info collected during the sema pass.
    ///
    /// The sema-provided function map contains function signatures (return types,
    /// parameter types, variadic status) collected during sema. This is used to:
    /// - Pre-populate `known_functions` so function names are recognized immediately
    /// - Pre-populate `func_return_ctypes` for function call return type resolution
    /// - Provide authoritative CType info for `get_expr_ctype` fallback
    ///
    /// The sema-provided expr_types map contains CType annotations for AST expression
    /// nodes, keyed by their pointer address. The lowerer consults this as a fast
    /// fallback in get_expr_ctype() before doing its own type inference.
    pub fn with_type_context(
        target: Target,
        type_context: TypeContext,
        sema_functions: FxHashMap<String, FunctionInfo>,
        sema_expr_types: ExprTypeMap,
        sema_const_values: ConstMap,
        sema_generic_assoc_types: GenericAssocTypeMap,
        diagnostics: DiagnosticEngine,
        gnu89_inline: bool,
    ) -> Self {
        // Pre-populate known_functions from sema's function map.
        // This means the lowerer knows about all functions before the first pass,
        // which helps with early identifier resolution.
        let mut known_functions = FxHashSet::default();
        for name in sema_functions.keys() {
            known_functions.insert(name.clone());
        }

        Self {
            target,
            fp_contract: true,
            next_label: 0,
            next_string: 0,
            next_anon_struct: 0,
            next_static_local: 0,
            module: IrModule::new(),
            func_state: None,
            globals: FxHashMap::default(),
            known_functions,
            defined_functions: FxHashSet::default(),
            static_functions: FxHashSet::default(),
            error_functions: FxHashSet::default(),
            noreturn_functions: FxHashSet::default(),
            fastcall_functions: FxHashSet::default(),
            has_non_inline_decl: FxHashSet::default(),
            types: type_context,
            func_meta: FunctionMeta::default(),
            emitted_global_names: FxHashSet::default(),
            sema_functions,
            sema_expr_types,
            sema_const_values,
            sema_generic_assoc_types,
            local_label_scopes: Vec::new(),
            next_local_label_scope: 0,
            asm_label_map: FxHashMap::default(),
            var_asm_label_map: FxHashMap::default(),
            type_scope_local_shadows: Vec::new(),
            suppress_expr_enum_collection: false,
            expr_ctype_cache: RefCell::new(FxHashMap::default()),
            static_init_depth: 0,
            not_const_binops: RefCell::new(FxHashSet::default()),
            binop_ir_types: RefCell::new(FxHashMap::default()),
            diagnostics: RefCell::new(diagnostics),
            materialized_compound_literals: FxHashMap::default(),
            gnu89_inline,
        }
    }

    // --- State accessors ---

    /// Access the current function build state (panics if not inside a function).
    #[inline]
    /// Allow or forbid contracting a * b + c into a fused multiply-add.
    pub fn set_fp_contract(&mut self, on: bool) {
        self.fp_contract = on;
    }

    pub(super) fn func(&self) -> &FunctionBuildState {
        self.func_state.as_ref().expect("not inside a function")
    }

    /// The type of `__func__` (and `__FUNCTION__`, `__PRETTY_FUNCTION__`)
    /// inside a function: `static const char __func__[]` holding its name
    /// (C11 6.4.2.2), so `sizeof __func__` counts the terminating NUL.
    pub(super) fn func_name_ctype(&self, name: &str) -> Option<CType> {
        if !matches!(name, "__func__" | "__FUNCTION__" | "__PRETTY_FUNCTION__") {
            return None;
        }
        let fs = self.func_state.as_ref()?;
        Some(CType::Array(Box::new(CType::Char), Some(fs.name.len() + 1)))
    }

    /// Mutably access the current function build state (panics if not inside a function).
    #[inline]
    pub(super) fn func_mut(&mut self) -> &mut FunctionBuildState {
        self.func_state.as_mut().expect("not inside a function")
    }

    /// Returns true if the target is x86 (either x86-64 or i686).
    /// Used to select x87 80-bit extended precision format for long double memory layout.
    pub(super) fn is_x86(&self) -> bool {
        self.target == Target::X86_64 || self.target == Target::I686
    }

    /// Returns true if the target is RISC-V 64.
    /// RISC-V stores full IEEE binary128 long doubles in memory.
    pub(super) fn is_riscv(&self) -> bool {
        self.target == Target::Riscv64
    }

    /// Returns true if the target is AArch64.
    /// ARM64 stores full IEEE binary128 long doubles in memory.
    pub(super) fn is_arm(&self) -> bool {
        self.target == Target::Aarch64
    }

    /// Returns true if the function has `extern inline` semantics that do NOT
    /// emit an external definition. This covers two cases:
    ///
    ///   1. `extern inline` + `__attribute__((gnu_inline__))` (explicit GNU inline attr)
    ///   2. `extern inline` in GNU89 mode (`-std=c89`, `-fgnu89-inline`) without the attr
    ///
    /// In both cases, the function body is available for inlining but the compiler
    /// must not emit a standalone global symbol.
    pub(super) fn is_gnu_inline_no_extern_def(&self, attrs: &crate::frontend::parser::ast::FunctionAttributes) -> bool {
        attrs.is_inline() && attrs.is_extern() &&
            (attrs.is_gnu_inline() || self.gnu89_inline)
    }

    /// Returns true if the target uses x86-64 style packed _Complex float ABI
    /// (two F32s packed into a single F64/xmm register).
    /// Returns false for ARM/RISC-V which pass _Complex float as two separate F32 registers.
    /// Returns false for i686 where _Complex float is passed/returned as a struct (8 bytes
    /// in eax:edx or on the stack), not packed into an XMM register.
    pub(super) fn uses_packed_complex_float(&self) -> bool {
        self.target == Target::X86_64
    }

    /// Returns true if the target packs _Complex float into a single 8-byte value
    /// for variadic function calls. On RISC-V, variadic float args go through GP
    /// registers, so _Complex float (2xF32) must be packed into one I64 GP register.
    /// On Apple arm64 every variadic argument takes 8-byte stack slots, and a
    /// _Complex float takes one, holding both parts (as clang passes it).
    pub(super) fn packs_complex_float_variadic(&self) -> bool {
        self.target == Target::Riscv64 || self.target.is_darwin()
    }

    /// The FP-register classification of a struct passed or returned by value:
    /// an HFA on AArch64, a RISC-V LP64D float struct elsewhere (ignored by
    /// backends that don't set `use_riscv_float_struct_classification`).
    pub(super) fn fp_struct_class(
        &self,
        layout: &crate::common::types::StructLayout,
        ctx: &dyn crate::common::types::StructLayoutProvider,
    ) -> Option<crate::common::types::RiscvFloatClass> {
        if self.target == Target::Aarch64 {
            layout.classify_hfa(ctx)
        } else {
            layout.classify_riscv_float_fields(ctx)
        }
    }

    /// If a declarator declares a function, its parameters and variadic flag,
    /// with the number of pointer layers in its return type. The parser lists
    /// derived declarators innermost first, so the function is the last one:
    /// `double (*f(void))(int)` is [Function(int), Pointer, Function(void)].
    pub(super) fn declared_function(derived: &[DerivedDeclarator]) -> (usize, Option<(Vec<ParamDecl>, bool)>) {
        match derived.split_last() {
            Some((DerivedDeclarator::Function(p, v), inner)) => {
                let ptr_count = inner.iter().filter(|d| matches!(d, DerivedDeclarator::Pointer(_))).count();
                (ptr_count, Some((p.clone(), *v)))
            }
            _ => (0, None),
        }
    }

    /// AArch64: the HFA class of a struct type or short vector, if it is one.
    /// Returned HFAs come back in v0-v3, which lowering models as sret.
    pub(super) fn hfa_class_of(&self, ret_ct: &CType) -> Option<crate::common::types::RiscvFloatClass> {
        use crate::common::types::StructLayoutProvider;
        if self.target != Target::Aarch64 {
            return None;
        }
        // AAPCS64 short vectors go in one SIMD register (d or q), like a
        // one-member HFA of that size.
        if let CType::Vector(_, size @ (8 | 16)) = ret_ct {
            return Some(crate::common::types::RiscvFloatClass::Hfa { count: 1, elem_size: *size });
        }
        let (CType::Struct(key) | CType::Union(key)) = ret_ct else { return None };
        let layouts = self.types.borrow_struct_layouts();
        let layout = layouts.get_struct_layout(key)?;
        layout.classify_hfa(&*layouts)
    }

    /// Returns true if the target decomposes _Complex long double into 2 F128 scalar
    /// components for function argument/parameter passing.
    /// On ARM64 (AAPCS64): _Complex long double is an HFA passed in Q0/Q1 registers,
    ///   so we decompose into 2 F128 values.
    /// On x86-64: _Complex long double is passed on the stack (MEMORY class), not decomposed.
    /// On RISC-V: _Complex long double is passed by reference (pointer), not decomposed.
    pub(super) fn decomposes_complex_long_double(&self) -> bool {
        self.target == Target::Aarch64
    }

    /// Returns true if the target returns _Complex long double via register pairs
    /// rather than via sret hidden pointer.
    /// On x86-64: true (COMPLEX_X87 class, returned in st(0) and st(1)).
    /// On ARM64: true (HFA with 2 quad-precision members, returned in q0/q1).
    /// On i686: false (24 bytes > 8-byte reg pair; uses sret hidden pointer like GCC).
    /// On RISC-V: false (returned via sret hidden pointer).
    pub(super) fn returns_complex_long_double_in_regs(&self) -> bool {
        self.target == Target::X86_64 || self.target == Target::Aarch64
    }

    /// Returns true if the target decomposes _Complex double into two separate
    /// FP scalar arguments/returns (real, imag) rather than passing as a struct.
    /// On x86-64: true (xmm0/xmm1 for return, separate XMM regs for params).
    /// On ARM64: true (d0/d1 for return, separate FP regs for params).
    /// On RISC-V: true (fa0/fa1 for return, separate FP regs for params).
    /// On i686: false (16 bytes > 8; uses sret for return, struct-on-stack for params).
    pub(super) fn decomposes_complex_double(&self) -> bool {
        self.target != Target::I686
    }

    /// Returns true if the target decomposes _Complex float into two separate
    /// FP scalar arguments rather than passing as a struct.
    /// On i686: false (8 bytes fits in eax:edx for return, passed as struct on stack).
    /// On all 64-bit targets: true (decomposed into two FP register args).
    pub(super) fn decomposes_complex_float(&self) -> bool {
        self.target != Target::I686
    }

    // --- Diagnostic helpers ---

    /// Emit a warning diagnostic with a source span.
    /// Uses RefCell for interior mutability so this can be called from &self methods.
    pub(super) fn emit_warning(&self, message: impl Into<String>, span: Span) {
        self.diagnostics.borrow_mut().warning(message, span);
    }

    /// Look up the shared type metadata for a variable by name.
    ///
    /// Checks locals first, then globals. Returns `&VarInfo` which provides
    /// access to the shared fields (ty, elem_size, is_array, pointee_type,
    /// struct_layout, is_struct, array_dim_strides, c_type).
    pub(super) fn lookup_var_info(&self, name: &str) -> Option<&VarInfo> {
        if let Some(ref fs) = self.func_state {
            if let Some(info) = fs.locals.get(name) {
                return Some(&info.var);
            }
        }
        if let Some(ginfo) = self.globals.get(name) {
            return Some(&ginfo.var);
        }
        None
    }

    /// Resolve the CType of a struct/union field, handling both direct member access
    /// (s.field) and pointer member access (p->field) through a single entry point.
    pub(super) fn resolve_field_ctype(&self, base_expr: &Expr, field_name: &str, is_pointer_access: bool) -> Option<CType> {
        self.resolve_member_field_ctype_impl(base_expr, field_name, is_pointer_access)
    }

    // --- Scope management delegation ---

    /// Push a new scope frame onto both TypeContext and FunctionBuildState scope stacks.
    /// Call this at the start of a compound statement or function body.
    pub(super) fn push_scope(&mut self) {
        self.types.push_scope();
        self.func_mut().push_scope();
    }

    /// Pop the top scope frame from both TypeContext and FunctionBuildState,
    /// undoing all scoped changes made in that scope.
    /// Emits cleanup function calls for variables with __attribute__((cleanup(func)))
    /// in reverse declaration order, then restores the stack pointer for VLAs.
    pub(super) fn pop_scope(&mut self) {
        let (scope_stack_save, cleanup_vars) = self.func_mut().pop_scope();
        self.types.pop_scope();
        // Emit cleanup calls in reverse declaration order (C semantics: last declared = first cleaned up)
        self.emit_cleanup_calls(&cleanup_vars);
        // If this scope contained VLA declarations, restore the stack pointer
        // to reclaim the dynamically-allocated stack space.
        if let Some(save_val) = scope_stack_save {
            self.emit(Instruction::StackRestore { ptr: save_val });
        }
    }

    /// Emit cleanup function calls for variables with __attribute__((cleanup(func))).
    /// Calls func(&var) for each cleanup variable, in reverse declaration order.
    pub(super) fn emit_cleanup_calls(&mut self, cleanup_vars: &[(String, Value)]) {
        for (func_name, alloca_val) in cleanup_vars.iter().rev() {
            let dest = Some(self.fresh_value());
            self.emit(Instruction::Call {
                func: func_name.clone(),
                info: CallInfo {
                    dest,
                    args: vec![Operand::Value(*alloca_val)],
                    arg_types: vec![IrType::Ptr],
                    return_type: IrType::Void,
                    is_variadic: false,
                    num_fixed_args: 1,
                    struct_arg_sizes: vec![None],
                    struct_arg_aligns: vec![],
                    struct_arg_classes: Vec::new(),
                    struct_arg_riscv_float_classes: Vec::new(),
                    is_sret: false,
                    is_fastcall: false,
                    ret_eightbyte_classes: Vec::new(),
                },
            });
        }
    }

    /// Collect all cleanup variables from all active scopes (for return statements),
    /// in declaration order; see collect_scope_cleanup_vars_above_depth.
    pub(super) fn collect_all_scope_cleanup_vars(&self) -> Vec<(String, Value)> {
        self.collect_scope_cleanup_vars_above_depth(0)
    }

    /// Collect cleanup variables from scopes above `target_depth` (for break/continue/goto),
    /// in declaration order: outermost scope first, each scope's vars as declared.
    /// emit_cleanup_calls runs them in reverse, innermost and latest first, as a scope's
    /// own end does. (Returning them already reversed made every return, break,
    /// continue and goto run its cleanups in declaration order.)
    pub(super) fn collect_scope_cleanup_vars_above_depth(&self, target_depth: usize) -> Vec<(String, Value)> {
        self.func().scope_stack[target_depth..]
            .iter()
            .flat_map(|frame| frame.cleanup_vars.iter().cloned())
            .collect()
    }

    /// Push a lightweight type-only scope (for C99 selection/iteration statements
    /// and declaration-free blocks) without touching `func_state.scope_stack`,
    /// VLA stack saves, cleanup variables, or goto label depths.
    pub(super) fn push_type_scope(&mut self) {
        self.types.push_scope();
        self.type_scope_local_shadows.push(Vec::new());
    }

    /// Pop a lightweight type-only scope and restore any shadowed locals/statics.
    pub(super) fn pop_type_scope(&mut self) {
        self.types.pop_scope();
        if let Some(shadows) = self.type_scope_local_shadows.pop() {
            if let Some(fs) = self.func_state.as_mut() {
                for (name, old_local, old_static) in shadows.into_iter().rev() {
                    if let Some(li) = old_local {
                        fs.locals.insert(name.clone(), li);
                    }
                    if let Some(st) = old_static {
                        fs.static_local_names.insert(name, st);
                    }
                }
            }
        }
    }

    /// Resolve a file-scope variable C name through `var_asm_label_map`.
    pub(super) fn resolve_var_asm_label(&self, name: &str) -> String {
        self.var_asm_label_map.get(name).cloned().unwrap_or_else(|| name.to_string())
    }

    /// Remove a local variable, tracking the removal in the current scope frame.
    pub(super) fn shadow_local_for_scope(&mut self, name: &str) {
        self.func_mut().shadow_local_for_scope(name);
    }

    /// Remove a static local name, tracking the removal in the current scope frame.
    pub(super) fn shadow_static_for_scope(&mut self, name: &str) {
        self.func_mut().shadow_static_for_scope(name);
    }

    /// Insert a local variable, tracking the change in the current scope frame.
    pub(super) fn insert_local_scoped(&mut self, name: String, info: LocalInfo) {
        self.func_mut().insert_local_scoped(name, info);
    }

    /// Insert an enum constant, tracking the change in the current scope frame.
    pub(super) fn insert_enum_scoped(&mut self, name: String, value: i64) {
        self.types.insert_enum_scoped(name, value);
    }

    /// Insert a static local name, tracking the change in the current scope frame.
    pub(super) fn insert_static_local_scoped(&mut self, name: String, mangled: String) {
        self.func_mut().insert_static_local_scoped(name, mangled);
    }

    /// Insert a const local value, tracking the change in the current scope frame.
    pub(super) fn insert_const_local_scoped(&mut self, name: String, value: i64) {
        self.func_mut().insert_const_local_scoped(name, value);
    }

    // --- Top-level orchestration ---

    pub fn lower(mut self, tu: &TranslationUnit) -> (IrModule, DiagnosticEngine) {
        // Sema has already populated TypeContext with typedefs, enum constants,
        // struct/union layouts, function typedefs, and function pointer typedefs.
        // We only need to seed target-dependent builtin typedefs (va_list, size_t, etc.)
        // and libc math function signatures that sema doesn't know about.
        self.seed_builtin_typedefs();
        self.seed_libc_math_functions();

        // Mark transparent_union on union StructLayouts before the first pass,
        // so that register_function_meta can exclude them from param_struct_sizes.
        for decl in &tu.decls {
            if let ExternalDecl::Declaration(decl) = decl {
                if decl.is_transparent_union() {
                    self.mark_transparent_union(decl);
                }
            }
        }

        // Pre-pass: register struct/union layouts from all declarations and function
        // definitions so that function signature registration (below) can compute
        // correct SysV eightbyte classification for struct return types.
        // Without this, structs/unions defined via typedef before a function that
        // returns them would not have their layout available during classify_sysv_eightbytes.
        for decl in &tu.decls {
            match decl {
                ExternalDecl::Declaration(decl) => {
                    self.register_struct_type(&decl.type_spec);
                }
                ExternalDecl::FunctionDef(func) => {
                    self.register_struct_type(&func.return_type);
                    for p in &func.params {
                        self.register_struct_type(&p.type_spec);
                    }
                }
                ExternalDecl::TopLevelAsm(_) => {}
            }
        }

        // First pass: collect all function signatures (return types, param types,
        // variadic status, sret) so we can distinguish functions from globals and
        // insert proper casts/ABI handling during lowering.
        for decl in &tu.decls {
            if let ExternalDecl::FunctionDef(func) = decl {
                self.register_function_meta(
                    &func.name, &func.return_type, 0,
                    &func.params, func.variadic, func.attrs.is_static(), func.is_kr,
                );
                self.note_const_return(&func.name, &func.return_type, func.attrs.returns_const());
            }
            if let ExternalDecl::Declaration(decl) = decl {
                for declarator in &decl.declarators {
                    // Collect __asm__("label") linker symbol redirects on function declarations.
                    // When a function declaration has __asm__("symbol"), calls to that function
                    // should emit the asm label as the linker symbol instead of the C name.
                    // E.g.: extern int strerror_r(...) __asm__("__xpg_strerror_r");
                    // Note: register variables also use asm_register for register pinning
                    // (e.g., `register int x __asm__("rbx")`), which is handled separately
                    // in lower_global_decl. We only redirect function declarations here.
                    if let Some(ref asm_label) = declarator.attrs.asm_register {
                        let is_function_decl = declarator.derived.iter().any(|d|
                            matches!(d, DerivedDeclarator::Function(_, _))
                        );
                        if is_function_decl {
                            // Darwin asm labels spell the raw Mach-O symbol, with
                            // the `_` user-label prefix that the Mach-O translation
                            // adds back (e.g. SDK `__asm("_" "fopen" "$DARWIN_EXTSN")`).
                            let label = match asm_label.strip_prefix('_') {
                                Some(rest) if self.target.is_darwin() => rest.to_string(),
                                _ => asm_label.clone(),
                            };
                            self.asm_label_map.insert(declarator.name.clone(), label);
                        } else if Self::is_asm_label_alias(decl, declarator) {
                            // A variable named by its linker symbol (same Darwin
                            // `_` rule as above).
                            let label = match asm_label.strip_prefix('_') {
                                Some(rest) if self.target.is_darwin() => rest.to_string(),
                                _ => asm_label.clone(),
                            };
                            self.var_asm_label_map.insert(declarator.name.clone(), label);
                        }
                    }

                    let (ptr_count, func_info) = Self::declared_function(&declarator.derived);
                    if let Some((params, variadic)) = func_info {
                        self.register_function_meta(
                            &declarator.name, &decl.type_spec, ptr_count,
                            &params, variadic, decl.is_static(), false,
                        );
                        self.note_const_return(&declarator.name, &decl.type_spec, decl.is_const());
                        // C99 6.7.4p7: Track function declarations that would make
                        // an inline definition provide an external definition.
                        // An inline definition is "inline only" (no external def) ONLY
                        // if ALL file-scope declarations include `inline` WITHOUT `extern`.
                        // So: if any declaration lacks `inline` OR has `extern`, mark it.
                        if !declarator.name.is_empty()
                            && (!decl.is_inline() || decl.is_extern())
                        {
                            self.has_non_inline_decl.insert(declarator.name.clone());
                        }
                    } else if declarator.derived.is_empty() {
                        // Check if the base type is a function typedef
                        // (e.g., `func_t add;` where func_t is typedef int func_t(int);)
                        // Only when derived is empty — `func_t *callback;` is a variable,
                        // not a function declaration.
                        if let TypeSpecifier::TypedefName(tname) = &decl.type_spec {
                            if let Some(fti) = self.types.function_typedefs.get(tname).cloned() {
                                self.register_function_meta(
                                    &declarator.name, &fti.return_type, 0,
                                    &fti.params, fti.variadic, false, false,
                                );
                                self.note_const_return(&declarator.name, &fti.return_type, false);
                            }
                        }
                    }
                }
            }
        }

        // Collect constructor/destructor/alias attributes from function definitions and declarations
        for decl in &tu.decls {
            match decl {
                ExternalDecl::FunctionDef(func) => {
                    if func.attrs.is_constructor() && !self.module.constructors.contains(&func.name) {
                        self.module.constructors.push(func.name.clone());
                    }
                    if func.attrs.is_destructor() && !self.module.destructors.contains(&func.name) {
                        self.module.destructors.push(func.name.clone());
                    }
                    if let Some(p) = func.attrs.ctor_priority {
                        self.module.ctor_priority.push((func.name.clone(), p));
                    }
                    if let Some(p) = func.attrs.dtor_priority {
                        self.module.dtor_priority.push((func.name.clone(), p));
                    }
                    if func.attrs.is_fastcall() {
                        self.fastcall_functions.insert(func.name.clone());
                    }
                }
                ExternalDecl::Declaration(decl) => {
                    for declarator in &decl.declarators {
                        if declarator.attrs.is_constructor() && !declarator.name.is_empty()
                            && !self.module.constructors.contains(&declarator.name)
                        {
                            self.module.constructors.push(declarator.name.clone());
                        }
                        if declarator.attrs.is_destructor() && !declarator.name.is_empty()
                            && !self.module.destructors.contains(&declarator.name)
                        {
                            self.module.destructors.push(declarator.name.clone());
                        }
                        if !declarator.name.is_empty() {
                            if let Some(p) = declarator.attrs.ctor_priority {
                                self.module.ctor_priority.push((declarator.name.clone(), p));
                            }
                            if let Some(p) = declarator.attrs.dtor_priority {
                                self.module.dtor_priority.push((declarator.name.clone(), p));
                            }
                        }
                        // Collect __attribute__((alias("target"))) declarations
                        if let Some(ref target) = declarator.attrs.alias_target {
                            if !declarator.name.is_empty() {
                                self.module.aliases.push((
                                    declarator.name.clone(),
                                    target.clone(),
                                    declarator.attrs.is_weak(),
                                ));
                            }
                        }
                        // Collect __attribute__((symver("..."))) declarations
                        if let Some(ref sv) = declarator.attrs.symver {
                            if !declarator.name.is_empty() {
                                self.module.symver_directives.push((
                                    declarator.name.clone(),
                                    sv.clone(),
                                ));
                            }
                        }
                        // Collect __attribute__((error("..."))) / __attribute__((warning("...")))
                        if declarator.attrs.is_error_attr() && !declarator.name.is_empty() {
                            self.error_functions.insert(declarator.name.clone());
                        }
                        // Collect __attribute__((noreturn)) / _Noreturn
                        if declarator.attrs.is_noreturn() && !declarator.name.is_empty() {
                            self.noreturn_functions.insert(declarator.name.clone());
                        }
                        // Collect __attribute__((fastcall))
                        if declarator.attrs.is_fastcall() && !declarator.name.is_empty() {
                            self.fastcall_functions.insert(declarator.name.clone());
                        }
                        // Collect weak/visibility attributes on extern declarations (not aliases).
                        // Skip typedefs: they are not linker symbols and should never get
                        // .weak/.hidden directives. This matters when #pragma GCC visibility
                        // push(hidden) is active (e.g., kernel EFI stub) because it would
                        // otherwise emit .hidden for thousands of typedef names.
                        if !decl.is_typedef()
                            && declarator.attrs.alias_target.is_none()
                            && !declarator.name.is_empty()
                            && (declarator.attrs.is_weak() || declarator.attrs.visibility.is_some())
                        {
                            self.module.symbol_attrs.push((
                                declarator.name.clone(),
                                declarator.attrs.is_weak(),
                                declarator.attrs.visibility.clone(),
                            ));
                        }
                    }
                }
                ExternalDecl::TopLevelAsm(_) => {
                    // Handled in the third pass
                }
            }
        }

        // Pass 2.5: collect referenced static functions so we can skip unreferenced ones.
        // Static/inline functions from headers that are never called don't need to be lowered.
        let referenced_statics = self.collect_referenced_static_functions(tu);

        // Third pass: lower everything
        for decl in tu.decls.iter() {
            match decl {
                ExternalDecl::FunctionDef(func) => {
                    // Skip unreferenced static/static-inline functions (e.g., static inline
                    // from headers that are never called).
                    //
                    // GNU89/gnu_inline semantics (explicit __attribute__((gnu_inline)) OR
                    // -fgnu89-inline / -std=c89 mode):
                    //   extern inline = inline definition only, no external def
                    //   → treat like static inline (can skip if unreferenced, local if emitted)
                    //   inline (no extern) = external definition (must emit, global)
                    //
                    // C99 semantics (default for -std=c99 and later):
                    //   extern inline = provides external definition (must emit, global)
                    //   inline (alone) = inline definition only (no external def)
                    let is_gnu_inline_no_extern_def = self.is_gnu_inline_no_extern_def(&func.attrs);
                    // C99 6.7.4p7: A plain `inline` definition (without `extern`)
                    // does not provide an external definition. We lower these as
                    // static functions so their bodies are available for inlining.
                    // If unreferenced, they are skipped. If referenced but all calls
                    // are inlined, dead code elimination removes them.
                    // Note: this only applies in C99 mode; in GNU89 mode, `inline`
                    // without `extern` provides the external definition.
                    let is_c99_inline_only = !self.gnu89_inline
                        && func.attrs.is_inline() && !func.attrs.is_extern()
                        && !func.attrs.is_static() && !func.attrs.is_gnu_inline()
                        && !self.has_non_inline_decl.contains(&func.name);
                    let can_skip = if is_c99_inline_only {
                        // C99 inline-only functions don't provide an external definition.
                        // Lower them as static so their bodies are available for inlining.
                        // If all call sites are inlined, dead code elimination removes them.
                        // If not inlined, they're emitted as local symbols (safe fallback).
                        true
                    } else if func.attrs.is_static() {
                        // static or static inline: internal linkage, safe to skip if unreferenced
                        true
                    } else if is_gnu_inline_no_extern_def {
                        // extern inline (gnu89 or gnu_inline attr): no external def, skip if unreferenced
                        true
                    } else {
                        false
                    };
                    if can_skip && !func.attrs.is_used()
                        && !func.attrs.is_constructor() && !self.module.constructors.contains(&func.name)
                        && !func.attrs.is_destructor() && !self.module.destructors.contains(&func.name)
                        && !referenced_statics.contains(&func.name) {
                        continue;
                    }
                    self.lower_function(func);
                }
                ExternalDecl::Declaration(decl) => {
                    self.lower_global_decl(decl);
                }
                ExternalDecl::TopLevelAsm(asm_str) => {
                    self.module.toplevel_asm.push(asm_str.clone());
                }
            }
        }
        self.apply_var_asm_labels();
        (self.module, self.diagnostics.into_inner())
    }

    /// Register function metadata (return type, param types, variadic, sret) for
    /// a function name. This shared helper eliminates the triplicated pattern in `lower()`
    /// where function definitions, extern declarations, and typedef-based declarations
    /// all needed to register the same metadata fields.
    ///
    /// When sema has already collected the function's CType info (via FunctionInfo),
    /// this method uses sema's return CType as source-of-truth instead of re-computing
    /// it from the AST TypeSpecifier. This reduces duplicated work and establishes
    /// sema as the authority on function type information.
    fn register_function_meta(
        &mut self,
        name: &str,
        ret_type_spec: &TypeSpecifier,
        ptr_count: usize,
        params: &[ParamDecl],
        variadic: bool,
        is_static: bool,
        is_kr: bool,
    ) {
        self.known_functions.insert(name.to_string());
        if is_static {
            self.static_functions.insert(name.to_string());
        }

        // Compute the return CType once. Prefer sema's authoritative CType if available,
        // falling back to re-computing from the AST TypeSpecifier.
        // When sema provides the return type, it already includes pointer levels from
        // the declarator chain, so we must NOT add ptr_count layers again.
        // Only the AST fallback path needs ptr_count wrapping, since type_spec_to_ctype
        // only resolves the base type specifier without pointer derivators.
        let full_ret_ctype = if let Some(func_info) = self.sema_functions.get(name) {
            let sema_ct = func_info.return_type.clone();
            // Sema doesn't resolve vector_size attributes, so if the lowerer's
            // type_spec_to_ctype produces a Vector but sema doesn't, prefer the
            // lowerer's result which correctly includes vector information.
            if !sema_ct.is_vector() && ptr_count == 0 {
                let lowerer_ct = self.type_spec_to_ctype(ret_type_spec);
                if lowerer_ct.is_vector() {
                    lowerer_ct
                } else {
                    sema_ct
                }
            } else {
                sema_ct
            }
        } else {
            let mut ct = self.type_spec_to_ctype(ret_type_spec);
            for _ in 0..ptr_count {
                ct = CType::Pointer(Box::new(ct), AccessQuals::NONE);
            }
            ct
        };

        // Compute return type, wrapping with pointer levels if needed
        let mut ret_ty = IrType::from_ctype(&full_ret_ctype);
        // Complex return types need special IR type overrides based on target ABI:
        //
        // x86-64:
        //   _Complex double: real in xmm0 (F64), imag in xmm1 -> IR ret type F64
        //   _Complex float: packed two F32 in xmm0 as F64 -> IR ret type F64
        //   _Complex long double: real in x87 st(0) -> IR ret type F128
        //
        // ARM64/RISC-V:
        //   _Complex double: real in d0 (F64), imag in d1 -> IR ret type F64
        //   _Complex float: real in s0 (F32), imag in s1 -> IR ret type F32
        //
        // i686:
        //   _Complex float (8 bytes): packed in eax:edx -> IR ret type I64
        //   _Complex double (16 bytes): sret hidden pointer (ret_ty stays Ptr)
        //   _Complex long double (24 bytes): sret hidden pointer (ret_ty stays Ptr)
        if ptr_count == 0 {
            if matches!(full_ret_ctype, CType::ComplexLongDouble) && self.returns_complex_long_double_in_regs() {
                // x86-64: real part in x87 st(0); ARM64: real part in q0
                ret_ty = IrType::F128;
            } else if matches!(full_ret_ctype, CType::ComplexDouble) && self.decomposes_complex_double() {
                // x86-64/ARM64/RISC-V: _Complex double returns real in FP reg
                ret_ty = IrType::F64;
            } else if matches!(full_ret_ctype, CType::ComplexFloat) {
                if self.uses_packed_complex_float() {
                    // x86-64: packed two F32 in one xmm register as F64
                    ret_ty = IrType::F64;
                } else if self.decomposes_complex_float() {
                    // ARM64/RISC-V: real in first FP register as F32
                    ret_ty = IrType::F32;
                } else {
                    // i686: _Complex float (8 bytes) fits in eax:edx, pack as I64
                    ret_ty = IrType::I64;
                }
            }
            // i686: ComplexDouble (16 bytes) and ComplexLongDouble (24 bytes) keep
            // ret_ty = IrType::Ptr (the default from_ctype mapping for complex types).
            // They will be handled via sret below.
        }

        // Track CType for pointer-returning functions
        let return_ctype = if ret_ty == IrType::Ptr {
            Some(full_ret_ctype.clone())
        } else {
            None
        };

        // Record complex return types for expr_ctype resolution
        if ptr_count == 0 && full_ret_ctype.is_complex() {
            self.types.func_return_ctypes.insert(name.to_string(), full_ret_ctype.clone());
        }

        // Detect struct/complex/vector returns that need special ABI handling.
        let mut sret_size = None;
        let mut two_reg_ret_size = None;
        let mut ret_hfa = None;
        if ptr_count == 0 {
            if full_ret_ctype.is_struct_or_union() {
                let size = self.sizeof_type(ret_type_spec);
                let (s, t) = Self::classify_struct_return(size);
                sret_size = s;
                two_reg_ret_size = t;
                ret_hfa = self.hfa_class_of(&full_ret_ctype);
                if ret_hfa.is_some() {
                    sret_size = Some(size);
                    two_reg_ret_size = None;
                }
            }
            // Vector types use the same by-value return convention as structs:
            // small vectors (<=8 bytes) are packed into a register, larger ones use sret.
            // AArch64 short vectors come back in d0/q0, lowered as sret like
            // an HFA.
            if full_ret_ctype.is_vector() {
                let size = self.sizeof_type(ret_type_spec);
                let (s, t) = Self::classify_struct_return(size);
                sret_size = s;
                two_reg_ret_size = t;
                ret_hfa = self.hfa_class_of(&full_ret_ctype);
                if ret_hfa.is_some() {
                    sret_size = Some(size);
                    two_reg_ret_size = None;
                } else if s.is_none() && t.is_none() {
                    // Small vector returns (<=8 bytes, no sret/two_reg) need I64 return type
                    // so the packed vector data is returned in a register, not as a pointer.
                    ret_ty = IrType::I64;
                }
            }
            if matches!(full_ret_ctype, CType::ComplexLongDouble) {
                // On x86-64, _Complex long double is returned via x87 st(0)/st(1),
                // not via hidden pointer (sret). On i686 and other targets, use sret.
                if !self.returns_complex_long_double_in_regs() {
                    let size = self.sizeof_type(ret_type_spec);
                    sret_size = Some(size);
                }
            }
            // On i686, _Complex double (16 bytes) exceeds the 8-byte register pair
            // (eax:edx), so it must use sret (hidden pointer return).
            // On 64-bit targets, _Complex double is returned in two FP registers.
            if matches!(full_ret_ctype, CType::ComplexDouble) && !self.decomposes_complex_double() {
                let size = full_ret_ctype.size();
                sret_size = Some(size);
            }
        }

        // Compute SysV eightbyte classification for two-register struct returns
        let ret_eightbyte_classes = if two_reg_ret_size.is_some() && ptr_count == 0 {
            if full_ret_ctype.is_struct_or_union() || full_ret_ctype.is_vector() {
                if let Some(layout) = self.get_struct_layout_for_type(ret_type_spec) {
                    layout.classify_sysv_eightbytes(&*self.types.borrow_struct_layouts())
                } else {
                    Vec::new()
                }
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        };

        // Collect parameter types, with K&R default argument promotions.
        // Use sema's param CTypes when available to avoid re-computing from AST.
        let sema_param_ctypes = self.sema_functions.get(name)
            .map(|fi| fi.params.iter().map(|(ct, _)| ct.clone()).collect::<Vec<_>>());

        let param_tys: Vec<IrType> = params.iter().enumerate().map(|(i, p)| {
            let ty = if let Some(ref sema_cts) = sema_param_ctypes {
                if let Some(ct) = sema_cts.get(i) {
                    IrType::from_ctype(ct)
                } else {
                    self.type_spec_to_ir(&p.type_spec)
                }
            } else {
                self.type_spec_to_ir(&p.type_spec)
            };
            if is_kr {
                match ty {
                    IrType::F32 => IrType::F64,
                    IrType::I8 | IrType::U8 | IrType::I16 | IrType::U16 => IrType::I32,
                    other => other,
                }
            } else { ty }
        }).collect();
        let param_bool_flags: Vec<bool> = params.iter().map(|p| {
            self.is_type_bool(&p.type_spec)
        }).collect();
        // Collect parameter CTypes for complex argument conversion.
        // Prefer sema's authoritative CTypes when available.
        let param_ctypes: Vec<CType> = if let Some(sema_cts) = sema_param_ctypes {
            params.iter().enumerate().map(|(i, p)| {
                if let Some(ct) = sema_cts.get(i) {
                    ct.clone()
                } else {
                    self.type_spec_to_ctype(&p.type_spec)
                }
            }).collect()
        } else {
            params.iter().map(|p| {
                self.type_spec_to_ctype(&p.type_spec)
            }).collect()
        };

        // Collect per-parameter struct sizes for by-value struct passing ABI.
        // ComplexLongDouble is included as a struct on platforms that don't decompose it
        // (x86-64, RISC-V) since it's passed like a struct (on stack / by reference).
        // On i686, ComplexDouble (16 bytes) and ComplexFloat (8 bytes) are also passed
        // as structs on the stack since they aren't decomposed into separate FP args.
        // Transparent unions are excluded — they are passed as their first member.
        let decomposes_cld = self.decomposes_complex_long_double();
        let decomposes_cd = self.decomposes_complex_double();
        let decomposes_cf = self.decomposes_complex_float();
        let param_struct_sizes: Vec<Option<usize>> = params.iter().map(|p| {
            let ctype = self.type_spec_to_ctype(&p.type_spec);
            if self.is_type_struct_or_union(&p.type_spec) && !self.is_transparent_union(&p.type_spec) {
                Some(self.sizeof_type(&p.type_spec))
            } else if ctype.is_vector() {
                // Vector types are passed by value like structs
                Some(self.sizeof_type(&p.type_spec))
            } else if !decomposes_cld && matches!(ctype, CType::ComplexLongDouble) {
                Some(self.sizeof_type(&p.type_spec))
            } else if !decomposes_cd && matches!(ctype, CType::ComplexDouble) {
                Some(CType::ComplexDouble.size())
            } else if !decomposes_cf && matches!(ctype, CType::ComplexFloat) {
                Some(CType::ComplexFloat.size())
            } else {
                None
            }
        }).collect();

        // Compute per-eightbyte SysV ABI classification for struct params
        let param_struct_classes: Vec<Vec<crate::common::types::EightbyteClass>> = params.iter().enumerate().map(|(i, p)| {
            if param_struct_sizes.get(i).copied().flatten().is_some() {
                if let Some(layout) = self.get_struct_layout_for_type(&p.type_spec) {
                    layout.classify_sysv_eightbytes(&*self.types.borrow_struct_layouts())
                } else {
                    Vec::new()
                }
            } else {
                Vec::new()
            }
        }).collect();

        // Compute RISC-V LP64D float field classification for struct params
        let param_riscv_float_classes: Vec<Option<crate::common::types::RiscvFloatClass>> = params.iter().enumerate().map(|(i, p)| {
            if param_struct_sizes.get(i).copied().flatten().is_some() {
                let ctype = self.type_spec_to_ctype(&p.type_spec);
                if ctype.is_vector() {
                    // AArch64 short vectors: one d/q register.
                    self.hfa_class_of(&ctype)
                } else if let Some(layout) = self.get_struct_layout_for_type(&p.type_spec) {
                    self.fp_struct_class(&layout, &*self.types.borrow_struct_layouts())
                } else {
                    None
                }
            } else {
                None
            }
        }).collect();

        let sig = if !variadic || !param_tys.is_empty() {
            FuncSig {
                return_type: ret_ty,
                return_ctype,
                param_types: param_tys,
                param_ctypes,
                param_bool_flags,
                is_variadic: variadic,
                sret_size,
                two_reg_ret_size,
                ret_eightbyte_classes: ret_eightbyte_classes.clone(),
                ret_hfa,
                param_struct_sizes,
                param_struct_classes,
                param_riscv_float_classes,
            }
        } else {
            FuncSig {
                return_type: ret_ty,
                return_ctype,
                param_types: Vec::new(),
                param_ctypes: Vec::new(),
                param_bool_flags: Vec::new(),
                is_variadic: variadic,
                sret_size,
                two_reg_ret_size,
                ret_eightbyte_classes,
                ret_hfa,
                param_struct_sizes: Vec::new(),
                param_struct_classes: Vec::new(),
                param_riscv_float_classes: Vec::new(),
            }
        };
        self.func_meta.sigs.insert(name.to_string(), sig);
    }

    // --- IR emission helpers ---

    pub(super) fn fresh_value(&mut self) -> Value {
        let v = Value(self.func_mut().next_value);
        self.func_mut().next_value += 1;
        v
    }

    pub(super) fn fresh_label(&mut self) -> BlockId {
        let l = BlockId(self.next_label);
        self.next_label += 1;
        l
    }

    /// Intern a string literal: add it to the module's .rodata string table and
    /// return its unique label.
    pub(super) fn intern_string_literal(&mut self, s: &str) -> String {
        let label = format!(".Lstr{}", self.next_string);
        self.next_string += 1;
        self.module.string_literals.push((label.clone(), s.to_string()));
        label
    }

    /// Intern a wide string literal (L"...") and return its label.
    /// Each character is stored as a u32 (wchar_t), plus a null terminator.
    pub(super) fn intern_wide_string_literal(&mut self, s: &str) -> String {
        let label = format!(".Lwstr{}", self.next_string);
        self.next_string += 1;
        let mut chars: Vec<u32> = s.chars().map(|c| c as u32).collect();
        chars.push(0); // null terminator
        self.module.wide_string_literals.push((label.clone(), chars));
        label
    }

    /// Intern a char16_t string literal (u"...") and return its label.
    /// Each character is stored as a u16 (char16_t), plus a null terminator.
    pub(super) fn intern_char16_string_literal(&mut self, s: &str) -> String {
        let label = format!(".Lc16str{}", self.next_string);
        self.next_string += 1;
        let mut chars: Vec<u16> = s.chars().map(crate::common::encoding::char16_unit).collect();
        chars.push(0); // null terminator
        self.module.char16_string_literals.push((label.clone(), chars));
        label
    }

    /// Within one statement or declaration nothing is declared between two
    /// questions about the same expression; across them a declaration can
    /// change the answers.
    pub(super) fn forget_statement_memos(&self) {
        if !self.not_const_binops.borrow().is_empty() {
            self.not_const_binops.borrow_mut().clear();
        }
        if !self.binop_ir_types.borrow().is_empty() {
            self.binop_ir_types.borrow_mut().clear();
        }
    }

    pub(super) fn emit(&mut self, mut inst: Instruction) {
        // An alias class must describe the access made: one of another
        // width or kind (a scalar lvalue read in pieces) may alias anything.
        if let Instruction::Load { ty, alias, .. } | Instruction::Store { ty, alias, .. } = &mut inst {
            if !alias.fits(*ty) {
                *alias = AliasClass::ANY;
            }
        }
        let span = self.func_mut().current_span;
        self.func_mut().instrs.push(inst);
        self.func_mut().instr_spans.push(span);
    }

    /// Emit an alloca into the entry block buffer.
    /// Used for local variable declarations so that variables whose
    /// declarations are skipped by `goto` still have valid stack slots.
    pub(super) fn emit_entry_alloca(&mut self, ty: IrType, size: usize, align: usize, volatile: bool) -> Value {
        let dest = self.fresh_value();
        self.func_mut().entry_allocas.push(Instruction::Alloca {
            dest, ty, size, align, volatile,
        });
        dest
    }

    /// Emit a binary operation and return the result Value.
    pub(super) fn emit_binop_val(&mut self, op: IrBinOp, lhs: Operand, rhs: Operand, ty: IrType) -> Value {
        let dest = self.fresh_value();
        self.emit(Instruction::BinOp { dest, op, lhs, rhs, ty });
        dest
    }

    /// Emit a comparison and return the result Value (I32: 0 or 1).
    pub(super) fn emit_cmp_val(&mut self, op: IrCmpOp, lhs: Operand, rhs: Operand, ty: IrType) -> Value {
        let dest = self.fresh_value();
        self.emit(Instruction::Cmp { dest, op, lhs, rhs, ty });
        dest
    }

    /// Emit a type cast and return the result Value.
    pub(super) fn emit_cast_val(&mut self, src: Operand, from_ty: IrType, to_ty: IrType) -> Value {
        let dest = self.fresh_value();
        self.emit(Instruction::Cast { dest, src, from_ty, to_ty });
        dest
    }

    /// Emit a GEP + Store: store `val` at `base + byte_offset` with the given type.
    pub(super) fn emit_store_at_offset(&mut self, base: Value, byte_offset: usize, val: Operand, ty: IrType) {
        let addr = self.fresh_value();
        self.emit(Instruction::GetElementPtr {
            dest: addr,
            base,
            offset: Operand::Const(IrConst::ptr_int(byte_offset as i64)),
            ty,
        });
        self.emit(Instruction::Store { val, ptr: addr, ty , seg_override: AddressSpace::Default, volatile: false, alias: AliasClass::ANY });
    }

    /// Lower an expression, cast to target type, then store at base + byte_offset.
    /// When target_is_bool is true, normalizes the value (any nonzero -> 1) per C11 6.3.1.2.
    pub(super) fn emit_init_expr_to_offset_bool(&mut self, e: &Expr, base: Value, byte_offset: usize, target_ty: IrType, target_is_bool: bool) {
        let expr_ty = self.get_expr_type(e);
        let val = self.lower_expr(e);
        let val = if target_is_bool {
            self.emit_bool_normalize_typed(val, expr_ty)
        } else {
            self.emit_implicit_cast(val, expr_ty, target_ty)
        };
        self.emit_store_at_offset(base, byte_offset, val, target_ty);
    }

    /// Emit a GEP to compute base + byte_offset and return the address Value.
    pub(super) fn emit_gep_offset(&mut self, base: Value, byte_offset: usize, ty: IrType) -> Value {
        let addr = self.fresh_value();
        self.emit(Instruction::GetElementPtr {
            dest: addr,
            base,
            offset: Operand::Const(IrConst::ptr_int(byte_offset as i64)),
            ty,
        });
        addr
    }

    /// Emit memcpy from src to base + byte_offset.
    pub(super) fn emit_memcpy_at_offset(&mut self, base: Value, byte_offset: usize, src: Value, size: usize) {
        let dest = self.emit_gep_offset(base, byte_offset, IrType::Ptr);
        self.emit(Instruction::Memcpy { dest, src, size });
    }

    pub(super) fn terminate(&mut self, term: Terminator) {
        let block = BasicBlock {
            label: self.func_mut().current_label,
            instructions: std::mem::take(&mut self.func_mut().instrs),
            source_spans: std::mem::take(&mut self.func_mut().instr_spans),
            terminator: term,
        };
        self.func_mut().blocks.push(block);
    }

    pub(super) fn start_block(&mut self, label: BlockId) {
        self.func_mut().current_label = label;
        self.func_mut().instrs.clear();
        self.func_mut().instr_spans.clear();
    }

    // --- Enum and label helpers ---

    /// Collect enum constants from a type specifier.
    fn collect_enum_constants_impl(&mut self, ts: &TypeSpecifier, scoped: bool) {
        match ts {
            TypeSpecifier::Enum(name, Some(variants), is_packed, fixed) => {
                let mut next_val: i64 = 0;
                let mut variant_values = Vec::new();
                for variant in variants {
                    if let Some(ref expr) = variant.value {
                        if let Some(val) = self.eval_const_expr(expr) {
                            if let Some(v) = self.const_to_i64(&val) {
                                next_val = v;
                            }
                        }
                    }
                    if scoped {
                        self.insert_enum_scoped(variant.name.clone(), next_val);
                        // It hides a variable of the name from further out
                        // (`int F; { enum { F = 3 }; int a[F]; }`) until the
                        // block ends.
                        if let Some(shadows) = self.type_scope_local_shadows.last_mut() {
                            if let Some(fs) = self.func_state.as_mut() {
                                let old_local = fs.locals.remove(&variant.name);
                                let old_static = fs.static_local_names.remove(&variant.name);
                                if old_local.is_some() || old_static.is_some() {
                                    shadows.push((variant.name.clone(), old_local, old_static));
                                }
                            }
                        } else if let Some(fs) = self.func_state.as_mut() {
                            fs.shadow_local_for_scope(&variant.name);
                            fs.shadow_static_for_scope(&variant.name);
                        }
                    } else {
                        self.types.enum_constants.insert(variant.name.clone(), next_val);
                    }
                    variant_values.push((variant.name.clone(), next_val));
                    next_val += 1;
                }
                let fixed = fixed.as_ref().map(|t| self.type_spec_to_ctype(t));
                self.types.set_enumerator_types(&variant_values, *is_packed, fixed.as_ref());
                // Store packed enum info for forward-reference lookups
                if *is_packed {
                    if let Some(tag) = name {
                        self.types.packed_enum_types.insert(
                            tag.clone(),
                            crate::common::types::EnumType {
                                name: Some(tag.clone()),
                                variants: variant_values,
                                is_packed: true,
                            },
                        );
                    }
                }
            }
            TypeSpecifier::Struct(_, Some(fields), _, _, _, _) | TypeSpecifier::Union(_, Some(fields), _, _, _, _) => {
                for field in fields {
                    self.collect_enum_constants_impl(&field.type_spec, scoped);
                }
            }
            TypeSpecifier::Array(inner, _) | TypeSpecifier::Pointer(inner, _) => {
                self.collect_enum_constants_impl(inner, scoped);
            }
            _ => {}
        }
    }

    /// Collect enum constants from a type specifier (file-scope, direct insertion).
    pub(super) fn collect_enum_constants(&mut self, ts: &TypeSpecifier) {
        self.collect_enum_constants_impl(ts, false);
    }

    /// Collect enum constants from a type specifier, using scoped insertion.
    pub(super) fn collect_enum_constants_scoped(&mut self, ts: &TypeSpecifier) {
        self.collect_enum_constants_impl(ts, true);
    }

    /// Fast check whether a `TypeSpecifier` could possibly contain an inline
    /// `enum` definition (avoids walking scalar casts like `(int)` or `(void *)`).
    #[inline]
    fn type_spec_may_contain_enum(ts: &TypeSpecifier) -> bool {
        match ts {
            TypeSpecifier::Enum(_, Some(_), _, _) => true,
            TypeSpecifier::Struct(_, Some(_), _, _, _, _)
            | TypeSpecifier::Union(_, Some(_), _, _, _, _) => true,
            TypeSpecifier::Array(inner, _) | TypeSpecifier::Pointer(inner, _) => {
                Self::type_spec_may_contain_enum(inner)
            }
            _ => false,
        }
    }

    /// Collect enum constants from a type specifier in an expression context,
    /// respecting `suppress_expr_enum_collection` (used when re-visiting a `for`
    /// increment or pre-collected controlling expression).
    #[inline]
    pub(super) fn collect_expr_type_enums_scoped(&mut self, ts: &TypeSpecifier) {
        if !self.suppress_expr_enum_collection && Self::type_spec_may_contain_enum(ts) {
            self.collect_enum_constants_impl(ts, true);
        }
    }

    fn collect_init_enums_scoped(&mut self, init: &crate::frontend::parser::ast::Initializer) {
        match init {
            crate::frontend::parser::ast::Initializer::Expr(e) => self.collect_expr_enums_scoped(e),
            crate::frontend::parser::ast::Initializer::List(items) => {
                for item in items {
                    self.collect_init_enums_scoped(&item.init);
                }
            }
        }
    }

    /// Collect enum constants defined inside any type-name appearing in `expr`
    /// (e.g. `sizeof(enum { in = 1 })` in a `for` loop increment expression,
    /// which precedes the loop body in source order).
    pub(super) fn collect_expr_enums_scoped(&mut self, expr: &Expr) {
        if self.suppress_expr_enum_collection {
            return;
        }
        match expr {
            Expr::Sizeof(arg, _) => match arg.as_ref() {
                crate::frontend::parser::ast::SizeofArg::Type(ts) => self.collect_enum_constants_scoped(ts),
                crate::frontend::parser::ast::SizeofArg::Expr(e) => self.collect_expr_enums_scoped(e),
            },
            Expr::Alignof(ts, _) | Expr::GnuAlignof(ts, _) => self.collect_enum_constants_scoped(ts),
            Expr::AlignofExpr(e, _) | Expr::GnuAlignofExpr(e, _)
            | Expr::UnaryOp(_, e, _) | Expr::PostfixOp(_, e, _)
            | Expr::AddressOf(e, _) | Expr::Deref(e, _)
            | Expr::MemberAccess(e, _, _) | Expr::PointerMemberAccess(e, _, _) => {
                self.collect_expr_enums_scoped(e);
            }
            Expr::Cast(ts, e, _) => {
                self.collect_enum_constants_scoped(ts);
                self.collect_expr_enums_scoped(e);
            }
            Expr::CompoundLiteral(ts, init, _, _) => {
                self.collect_enum_constants_scoped(ts);
                self.collect_init_enums_scoped(init);
            }
            Expr::VaArg(e, ts, _) | Expr::ConvertVector(e, ts, _) => {
                self.collect_expr_enums_scoped(e);
                self.collect_enum_constants_scoped(ts);
            }
            Expr::BuiltinTypesCompatibleP(t1, t2, _, _) => {
                self.collect_enum_constants_scoped(t1);
                self.collect_enum_constants_scoped(t2);
            }
            Expr::BinaryOp(_, a, b, _) | Expr::Assign(a, b, _) | Expr::CompoundAssign(_, a, b, _)
            | Expr::ArraySubscript(a, b, _) | Expr::Comma(a, b, _) | Expr::GnuConditional(a, b, _) => {
                self.collect_expr_enums_scoped(a);
                self.collect_expr_enums_scoped(b);
            }
            Expr::Conditional(a, b, c, _) => {
                self.collect_expr_enums_scoped(a);
                self.collect_expr_enums_scoped(b);
                self.collect_expr_enums_scoped(c);
            }
            Expr::FunctionCall(callee, args, _) => {
                self.collect_expr_enums_scoped(callee);
                for a in args {
                    self.collect_expr_enums_scoped(a);
                }
            }
            Expr::GenericSelection(ctrl, assocs, _) => {
                self.collect_expr_enums_scoped(ctrl);
                for assoc in assocs {
                    if let Some(ref ts) = assoc.type_spec {
                        self.collect_enum_constants_scoped(ts);
                    }
                    self.collect_expr_enums_scoped(&assoc.expr);
                }
            }
            _ => {}
        }
    }

    /// Check if a TypeSpecifier refers to an enum type (directly or via typedef).
    pub(super) fn is_enum_type_spec(&self, ts: &TypeSpecifier) -> bool {
        match ts {
            // An enum with a fixed underlying type (enum E : T) is T, signedness
            // included: it is not an enum for the unsigned enum bit-field rule.
            TypeSpecifier::Enum(_, _, _, Some(_)) => false,
            TypeSpecifier::Enum(..) => true,
            TypeSpecifier::TypedefName(name) => self.types.enum_typedefs.contains(name),
            TypeSpecifier::TypeofType(inner) => self.is_enum_type_spec(inner),
            _ => false,
        }
    }

    /// Check if a user-defined goto label has already been defined (i.e., the
    /// label statement was already lowered). Used to determine backward vs forward gotos.
    /// This checks `defined_user_labels` (set when `label:` is lowered), NOT `user_labels`
    /// (which is also populated by forward `goto` statements creating placeholder blocks).
    pub(super) fn user_label_exists(&self, name: &str) -> bool {
        let resolved_name = self.resolve_local_label(name);
        let func_name = &self.func().name;
        let key = format!("{}::{}", func_name, resolved_name);
        self.func().defined_user_labels.contains(&key)
    }

    /// Get or create a unique IR label for a user-defined goto label.
    /// If the label name is declared via __label__ in a local scope,
    /// uses the scope-qualified name so that different invocations of
    /// a macro with __label__ don't collide.
    pub(super) fn get_or_create_user_label(&mut self, name: &str) -> BlockId {
        // Check local label scopes from innermost to outermost
        let resolved_name = self.resolve_local_label(name);
        let func_name = self.func_mut().name.clone();
        let key = format!("{}::{}", func_name, resolved_name);
        if let Some(&label) = self.func_mut().user_labels.get(&key) {
            label
        } else {
            let label = self.fresh_label();
            self.func_mut().user_labels.insert(key, label);
            label
        }
    }

    /// Resolve a label name through the local label scope stack.
    /// Returns a scope-qualified name if the label is declared via __label__,
    /// or the original name if not.
    pub(super) fn resolve_local_label(&self, name: &str) -> String {
        // Search scopes from innermost to outermost
        for scope in self.local_label_scopes.iter().rev() {
            if let Some(qualified) = scope.get(name) {
                return qualified.clone();
            }
        }
        name.to_string()
    }

    // --- String and array init helpers ---

    /// Copy a string literal's bytes into an alloca at a given byte offset,
    /// followed by a null terminator (if it fits within `max_bytes`).
    ///
    /// Per C11 6.7.9 p14, when a char array is initialized from a string literal
    /// that is exactly one byte longer than the array (due to the implicit NUL
    /// terminator), the trailing NUL is silently dropped. This function respects
    /// that rule by only writing up to `max_bytes` total bytes.
    pub(super) fn emit_string_to_alloca(&mut self, alloca: Value, s: &str, base_offset: usize, max_bytes: usize) {
        let str_bytes: Vec<u8> = s.chars().map(|c| c as u8).collect();
        let bytes_to_copy = str_bytes.len().min(max_bytes);
        for j in 0..bytes_to_copy {
            let byte = str_bytes[j];
            let val = Operand::Const(IrConst::I8(byte as i8));
            let offset = Operand::Const(IrConst::ptr_int((base_offset + j) as i64));
            let addr = self.fresh_value();
            self.emit(Instruction::GetElementPtr {
                dest: addr, base: alloca, offset, ty: IrType::I8,
            });
            self.emit(Instruction::Store { val, ptr: addr, ty: IrType::I8 , seg_override: AddressSpace::Default, volatile: false, alias: AliasClass::ANY });
        }
        // Null terminator -- only write if there's room within max_bytes
        let null_pos = str_bytes.len();
        if null_pos < max_bytes {
            let null_offset = Operand::Const(IrConst::ptr_int((base_offset + null_pos) as i64));
            let null_addr = self.fresh_value();
            self.emit(Instruction::GetElementPtr {
                dest: null_addr, base: alloca, offset: null_offset, ty: IrType::I8,
            });
            self.emit(Instruction::Store { val: Operand::Const(IrConst::I8(0)), ptr: null_addr, ty: IrType::I8,
             seg_override: AddressSpace::Default, volatile: false, alias: AliasClass::ANY });
        }
    }

    /// Emit a wide string (L"...") to a local alloca. Each character is stored as I32 (wchar_t).
    pub(super) fn emit_wide_string_to_alloca(&mut self, alloca: Value, s: &str, base_offset: usize, max_bytes: usize) {
        let units: Vec<i64> = s.chars().map(|c| c as i64).collect();
        self.emit_units_to_alloca(alloca, &units, 4, base_offset, max_bytes);
    }

    /// Emit a char16_t string (u"...") to a local alloca: its text holds
    /// UTF-16 code units (see common::encoding::char16_unit).
    pub(super) fn emit_char16_string_to_alloca(&mut self, alloca: Value, s: &str, base_offset: usize, max_bytes: usize) {
        let units: Vec<i64> = s.chars().map(|c| crate::common::encoding::char16_unit(c) as i64).collect();
        self.emit_units_to_alloca(alloca, &units, 2, base_offset, max_bytes);
    }

    /// Emit a string literal that initializes an array of `elem`, `max_bytes`
    /// long at `base_offset` (see string_init_units: a plain literal for a
    /// char array, a wide one for a wchar_t, char16_t or char32_t one);
    /// false, emitting nothing, if `expr` is no such literal.
    pub(super) fn emit_string_init_to_alloca(&mut self, alloca: Value, expr: &Expr, elem: &CType, base_offset: usize, max_bytes: usize) -> bool {
        let Some((units, unit)) = Self::string_init_units(expr, elem) else { return false };
        if let Expr::StringLiteral(s, _) = expr {
            self.emit_string_to_alloca(alloca, s, base_offset, max_bytes);
        } else {
            let units: Vec<i64> = units.into_iter().map(|u| u as i64).collect();
            self.emit_units_to_alloca(alloca, &units, unit, base_offset, max_bytes);
        }
        true
    }

    /// Whether `expr` is a string literal for a row of elements of IR type
    /// `base_ty`: a plain one for char, u"" for char16_t, L"" or U"" for
    /// wchar_t and char32_t.
    pub(super) fn is_string_row(expr: &Expr, base_ty: IrType) -> bool {
        matches!((expr, base_ty),
            (Expr::StringLiteral(..), IrType::I8 | IrType::U8)
            | (Expr::Char16StringLiteral(..), IrType::I16 | IrType::U16)
            | (Expr::WideStringLiteral(..), IrType::I32 | IrType::U32))
    }

    /// Emit a string literal filling a row of elements of IR type `base_ty`
    /// at `base_offset`, `max_bytes` long (see is_string_row); false,
    /// emitting nothing, if it is no literal for such a row.
    pub(super) fn emit_string_row_to_alloca(&mut self, alloca: Value, expr: &Expr, base_ty: IrType, base_offset: usize, max_bytes: usize) -> bool {
        match (expr, base_ty) {
            (Expr::StringLiteral(s, _), IrType::I8 | IrType::U8) => self.emit_string_to_alloca(alloca, s, base_offset, max_bytes),
            (Expr::Char16StringLiteral(s, _), IrType::I16 | IrType::U16) => self.emit_char16_string_to_alloca(alloca, s, base_offset, max_bytes),
            (Expr::WideStringLiteral(s, _), IrType::I32 | IrType::U32) => self.emit_wide_string_to_alloca(alloca, s, base_offset, max_bytes),
            _ => return false,
        }
        true
    }

    /// Store a string's code units of `unit` bytes, then its terminating
    /// zero and zero fill, writing at most `max_bytes` (the array's size):
    /// an exact-fit array (wchar_t w[2] = L"ab") gets no terminator, a
    /// longer one zeros after it (C11 6.7.9p14, p21).
    fn emit_units_to_alloca(&mut self, alloca: Value, units: &[i64], unit: usize, base_offset: usize, max_bytes: usize) {
        let ty = if unit == 4 { IrType::I32 } else { IrType::U16 };
        let n = max_bytes / unit;
        for j in 0..n {
            let v = units.get(j).copied().unwrap_or(0);
            let val = Operand::Const(if unit == 4 { IrConst::I32(v as i32) } else { IrConst::I16(v as u16 as i16) });
            let offset = Operand::Const(IrConst::ptr_int((base_offset + j * unit) as i64));
            let addr = self.fresh_value();
            self.emit(Instruction::GetElementPtr { dest: addr, base: alloca, offset, ty: IrType::I8 });
            self.emit(Instruction::Store { val, ptr: addr, ty, seg_override: AddressSpace::Default, volatile: false, alias: AliasClass::ANY });
        }
    }

    /// Emit a single element store at a given byte offset in an alloca.
    pub(super) fn emit_array_element_store(
        &mut self, alloca: Value, val: Operand, offset: usize, ty: IrType,
    ) {
        let offset_val = Operand::Const(IrConst::ptr_int(offset as i64));
        let elem_addr = self.fresh_value();
        self.emit(Instruction::GetElementPtr {
            dest: elem_addr, base: alloca, offset: offset_val, ty,
        });
        self.emit(Instruction::Store { val, ptr: elem_addr, ty , seg_override: AddressSpace::Default, volatile: false, alias: AliasClass::ANY });
    }

    /// Zero-initialize a region of memory within an alloca at the given byte offset.
    pub(super) fn zero_init_region(&mut self, alloca: Value, base_offset: usize, region_size: usize) {
        if region_size > MAX_ZEROED_BY_STORES {
            self.zero_init_with_memset(alloca, base_offset, region_size);
            return;
        }
        let mut offset = base_offset;
        let end = base_offset + region_size;
        while offset + 8 <= end {
            let addr = self.fresh_value();
            self.emit(Instruction::GetElementPtr {
                dest: addr,
                base: alloca,
                offset: Operand::Const(IrConst::ptr_int(offset as i64)),
                ty: IrType::I64,
            });
            self.emit(Instruction::Store { val: Operand::Const(IrConst::I64(0)), ptr: addr, ty: IrType::I64,
             seg_override: AddressSpace::Default, volatile: false, alias: AliasClass::ANY });
            offset += 8;
        }
        while offset < end {
            let addr = self.fresh_value();
            self.emit(Instruction::GetElementPtr {
                dest: addr,
                base: alloca,
                offset: Operand::Const(IrConst::ptr_int(offset as i64)),
                ty: IrType::I8,
            });
            self.emit(Instruction::Store { val: Operand::Const(IrConst::I8(0)), ptr: addr, ty: IrType::I8,
             seg_override: AddressSpace::Default, volatile: false, alias: AliasClass::ANY });
            offset += 1;
        }
    }

    /// Clear a region too big for a store per 8 bytes, 32,768 for a 256K struct.
    fn zero_init_with_memset(&mut self, alloca: Value, base_offset: usize, region_size: usize) {
        let dest = if base_offset == 0 {
            alloca
        } else {
            let addr = self.fresh_value();
            self.emit(Instruction::GetElementPtr {
                dest: addr,
                base: alloca,
                offset: Operand::Const(IrConst::ptr_int(base_offset as i64)),
                ty: IrType::I8,
            });
            addr
        };
        let result = self.fresh_value();
        self.emit(Instruction::Call {
            func: "memset".to_string(),
            info: CallInfo {
                dest: Some(result),
                args: vec![Operand::Value(dest), Operand::Const(IrConst::I32(0)), Operand::Const(IrConst::ptr_int(region_size as i64))],
                arg_types: vec![IrType::Ptr, IrType::I32, crate::common::types::target_int_ir_type()],
                return_type: IrType::Ptr,
                is_variadic: false,
                num_fixed_args: 3,
                struct_arg_sizes: vec![None; 3],
                struct_arg_aligns: vec![],
                struct_arg_classes: Vec::new(),
                struct_arg_riscv_float_classes: Vec::new(),
                is_sret: false,
                is_fastcall: false,
                ret_eightbyte_classes: Vec::new(),
            },
        });
    }

    /// Zero-initialize an entire alloca.
    pub(super) fn zero_init_alloca(&mut self, alloca: Value, total_size: usize) {
        self.zero_init_region(alloca, 0, total_size);
    }

}
