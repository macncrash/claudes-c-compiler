use crate::frontend::parser::ast::{
    BlockItem,
    CompoundStmt,
    Declaration,
    DerivedDeclarator,
    Designator,
    Expr,
    InitDeclarator,
    Initializer,
    InitializerItem,
    Stmt,
    TypeSpecifier,
};
use crate::ir::reexports::{
    GlobalInit,
    Instruction,
    IrBinOp,
    IrConst,
    IrGlobal,
    Operand,
    Terminator,
    Value,
};
use crate::common::types::AliasClass;
use crate::common::types::{AddressSpace, IrType, CType, target_int_ir_type, const_reaches_base, mark_pointer_const};
use super::lower::Lowerer;
use super::definitions::{LocalInfo, GlobalInfo, DeclAnalysis, FuncSig};
use crate::frontend::sema::type_context::extract_fptr_typedef_info;

impl Lowerer {
    pub(super) fn lower_compound_stmt(&mut self, compound: &CompoundStmt) {
        // If this block has __label__ declarations, push a local label scope
        // that maps each declared name to a unique scope-qualified name.
        let has_local_labels = !compound.local_labels.is_empty();
        if has_local_labels {
            let scope_id = self.next_local_label_scope;
            self.next_local_label_scope += 1;
            let mut scope = crate::common::fx_hash::FxHashMap::default();
            for name in &compound.local_labels {
                scope.insert(name.clone(), format!("{}$ll{}", name, scope_id));
            }
            self.local_label_scopes.push(scope);
        }

        // Check if this block contains any declarations. If not, we can skip
        // scope tracking entirely since statements don't introduce new bindings.
        let has_declarations = compound.items.iter().any(|item| matches!(item, BlockItem::Declaration(_)));

        if has_declarations {
            // Push a scope frame to track additions/modifications in this block.
            // On scope exit, we undo changes instead of cloning entire HashMaps.
            self.push_scope();

            for item in &compound.items {
                match item {
                    BlockItem::Declaration(decl) => {
                        self.func_mut().current_span = decl.span;
                        self.collect_enum_constants_scoped(&decl.type_spec);
                        self.lower_local_decl(decl);
                    }
                    BlockItem::Statement(stmt) => self.lower_stmt(stmt),
                }
            }

            self.pop_scope();
        } else {
            // No declarations: push a lightweight type scope so inline enum/tag
            // definitions (e.g. `sizeof(enum { K = 1 })`) do not leak out of `{ ... }`,
            // without touching `func_state.scope_stack` / VLA / goto depth tracking.
            self.push_type_scope();
            for item in &compound.items {
                if let BlockItem::Statement(stmt) = item {
                    self.lower_stmt(stmt);
                }
            }
            self.pop_type_scope();
        }

        // Pop the local label scope if we pushed one
        if has_local_labels {
            self.local_label_scopes.pop();
        }
    }

    /// A declaration's type taken from an expression of variably modified
    /// type (`typeof(a)`, `typeof(b[0])`, `typeof(p)` for VLAs a, b and a
    /// pointer p to one; for `__auto_type` see lower_local_decl), which
    /// resolve_typeof's CType gives without its runtime sizes. An array type
    /// becomes a hidden VLA typedef with the expression's size and strides,
    /// so `T x`, `T x[2]`, `T *p` and `typedef T U` work as for a VLA
    /// typedef; a pointer type gives the strides of the declared pointer (see
    /// vla_strides_of_expr).
    fn typeof_vla(&mut self, decl: &Declaration) -> Option<TypeofVla> {
        let e = match &decl.type_spec {
            TypeSpecifier::Typeof(e) => e.as_ref(),
            // typeof(int (*)[n]) p, typeof(typeof(a) *) p.
            TypeSpecifier::TypeofType(inner) if matches!(**inner, TypeSpecifier::Pointer(..)) => {
                self.func_state.as_ref()?;
                return self.pointer_type_name_vla_strides(inner).map(TypeofVla::Pointer);
            }
            // typeof(Row), typeof(int[n][m]), typeof(Row[2]) of a VLA type name.
            TypeSpecifier::TypeofType(inner) => {
                self.func_state.as_ref()?;
                let (size, strides) = self.type_name_vla_layout(inner)?;
                let ctype = self.type_spec_to_ctype(inner);
                let is_const = self.base_is_const(inner, false);
                return Some(self.hidden_vla_typedef(ctype, is_const, size, strides));
            }
            _ => return None,
        };
        self.func_state.as_ref()?;
        let vm = |s: &Self| s.vla_array_layout(e).is_some() || s.vla_pointee_stride(e).is_some();
        if self.operand_has_vla_type(e, vm) {
            self.record_operand_cast_vla_strides(e);
        }
        match self.qualified_expr_ctype(e)? {
            ctype @ CType::Array(..) => {
                let (size, strides) = self.vla_array_layout(e)?;
                let is_const = self.expr_is_const_qualified(e);
                Some(self.hidden_vla_typedef(ctype, is_const, size, strides))
            }
            CType::Pointer(..) => self.vla_strides_of_expr(e).map(TypeofVla::Pointer),
            _ => None,
        }
    }

    /// A hidden scoped VLA typedef (`__typeof_vla.N`) of a type with these
    /// runtime size and strides (see typeof_vla).
    fn hidden_vla_typedef(&mut self, ctype: CType, is_const: bool, size: Value, strides: Vec<Option<Value>>) -> TypeofVla {
        let n = self.func().next_typeof_vla;
        self.func_mut().next_typeof_vla += 1;
        let name = format!("__typeof_vla.{n}");
        self.types.insert_typedef_scoped(name.clone(), ctype);
        self.types.set_typedef_const_scoped(&name, is_const);
        self.func_mut().insert_vla_typedef_size_scoped(name.clone(), size, strides);
        TypeofVla::Array(TypeSpecifier::TypedefName(name))
    }

    pub(super) fn lower_local_decl(&mut self, decl: &Declaration) {
        self.forget_statement_memos();
        let typeof_vla = self.typeof_vla(decl);
        let mut resolved_type_spec = None;
        let type_spec = match &typeof_vla {
            Some(TypeofVla::Array(ts)) => ts,
            _ => self.resolve_local_type_spec(decl, &mut resolved_type_spec),
        };
        let typeof_ptr_strides = match &typeof_vla {
            Some(TypeofVla::Pointer(s)) => Some(s.clone()),
            _ => None,
        };

        self.register_struct_type(type_spec);

        if decl.is_typedef() {
            self.lower_local_typedef(decl, type_spec);
            return;
        }

        for declarator in &decl.declarators {
            if declarator.name.is_empty() {
                continue;
            }
            if decl.is_extern() && self.lower_extern_decl(decl, declarator) {
                continue;
            }
            if self.try_lower_block_func_decl(decl, declarator) {
                continue;
            }

            let mut da = self.analyze_declaration(type_spec, &declarator.derived);
            let elem_size = da.c_type.as_ref().map_or(0, |ct| ct.size());
            if let Some(vs) = decl.resolve_vector_size(elem_size) {
                da.apply_vector_size(vs);
            }
            self.fixup_unsized_array(&mut da, type_spec, &declarator.derived, &declarator.init);

            let is_complex = !da.is_pointer && !da.is_array && self.is_type_complex(type_spec);
            let complex_elem_ctype = self.detect_complex_array_elem(type_spec, &da);

            if decl.is_static() {
                if da.is_array_of_pointers || da.is_array_of_func_ptrs {
                    da.struct_layout = None;
                    da.is_struct = false;
                }
                self.lower_local_static_decl(decl, declarator, &da, type_spec);
                continue;
            }

            self.func_mut().vla_dim_memo.clear();
            let vla_size = if da.is_array {
                self.compute_vla_runtime_size(type_spec, &declarator.derived)
            } else {
                None
            };

            let explicit_align = self.compute_explicit_alignment(decl, type_spec);

            // Incorporate the type's natural alignment (e.g., a struct with
            // __attribute__((aligned(16))) fields inherits 16-byte alignment).
            // Without this, `struct S x;` where S requires 16-byte alignment
            // would get align=0 (default platform alignment) instead of 16,
            // causing misaligned stack slots on i686.
            let type_align = self.alignof_type(type_spec);
            let alloca_align = if type_align > explicit_align { type_align } else { explicit_align };

            let alloca = if let Some(vla_size_val) = vla_size {
                self.emit_vla_alloca(vla_size_val, alloca_align)
            } else {
                self.emit_entry_alloca(
                    if da.is_array || da.is_struct || is_complex { IrType::Ptr } else { da.var_ty },
                    da.actual_alloc_size,
                    alloca_align,
                    decl.object_quals(declarator).volatile,
                )
            };

            self.register_local_var(decl, declarator, type_spec, &da, alloca, alloca_align, vla_size);
            if let (Some(strides), true) = (&typeof_ptr_strides, declarator.derived.is_empty()) {
                if let Some(local) = self.func_mut().locals.get_mut(&declarator.name) {
                    local.vla_strides = strides.clone();
                }
            }
            self.track_fptr_sig(declarator, type_spec);

            if let Some(ref init) = declarator.init {
                self.lower_local_var_init(init, decl, declarator, &da, alloca, is_complex, &complex_elem_ctype);
                // __auto_type p = a + 1 for a VLA a: p takes the strides of
                // its initializer, read after lowering it (a cast to a pointer
                // to a VLA type records them then).
                if let (TypeSpecifier::AutoType, Initializer::Expr(e)) = (&decl.type_spec, init) {
                    if let Some(strides) = self.vla_strides_of_expr(e) {
                        if let Some(local) = self.func_mut().locals.get_mut(&declarator.name) {
                            local.vla_strides = strides;
                        }
                    }
                }
            } else if !self.func().continue_labels.is_empty() && vla_size.is_none() && !da.is_array && !da.is_struct
                && !is_complex && !decl.object_quals(declarator).volatile
                && matches!(da.var_ty, IrType::I8 | IrType::U8 | IrType::I16 | IrType::U16 | IrType::I32 | IrType::U32
                    | IrType::I64 | IrType::U64 | IrType::Ptr)
            {
                // A scalar declared without an initializer in a loop body is a
                // new object each iteration, its value indeterminate. Starting
                // it at 0 (free once promoted) keeps mem2reg from carrying the
                // last iteration's value around the loop: `uint32_t v;` set
                // only on a lookup's found path stays local to the iteration.
                let ty = da.var_ty;
                self.emit(Instruction::Store { val: Operand::Const(IrConst::zero(ty)), ptr: alloca, ty,
                    seg_override: AddressSpace::Default, volatile: false, alias: AliasClass::ANY });
            }
        }
    }

    /// Resolve typeof/auto_type to a concrete TypeSpecifier, or return the original.
    fn resolve_local_type_spec<'a>(
        &mut self, decl: &'a Declaration, resolved: &'a mut Option<TypeSpecifier>,
    ) -> &'a TypeSpecifier {
        if !matches!(&decl.type_spec, TypeSpecifier::Typeof(_) | TypeSpecifier::TypeofType(_) | TypeSpecifier::AutoType) {
            return &decl.type_spec;
        }
        let ts = if matches!(&decl.type_spec, TypeSpecifier::AutoType) {
            if let Some(first) = decl.declarators.first() {
                if let Some(Initializer::Expr(ref init_expr)) = first.init {
                    if let Some(CType::Vector(elem, size)) = self.get_expr_ctype(init_expr) {
                        // As for typeof: ctype_to_type_spec gives the element.
                        TypeSpecifier::Vector(Box::new(Self::ctype_to_type_spec(&elem)), size)
                    } else if let Some(ctype) = self.get_expr_ctype(init_expr) {
                        Self::ctype_to_type_spec(&ctype)
                    } else {
                        self.emit_warning(
                            "could not infer type for '__auto_type'; defaulting to 'int'",
                            init_expr.span(),
                        );
                        TypeSpecifier::Int
                    }
                } else {
                    self.emit_warning(
                        "'__auto_type' requires an initializer; defaulting to 'int'",
                        decl.span,
                    );
                    TypeSpecifier::Int
                }
            } else {
                TypeSpecifier::Int
            }
        } else {
            self.resolve_typeof(&decl.type_spec)
        };
        *resolved = Some(ts);
        resolved.as_ref().expect("just assigned Some above")
    }

    fn lower_local_typedef(&mut self, decl: &Declaration, type_spec: &TypeSpecifier) {
        for declarator in &decl.declarators {
            if declarator.name.is_empty() {
                continue;
            }
            if let Some(fti) = extract_fptr_typedef_info(type_spec, &declarator.derived) {
                self.types.func_ptr_typedefs.insert(declarator.name.clone());
                self.types.func_ptr_typedef_info.insert(declarator.name.clone(), fti);
            }
            let mut resolved_ctype = self.build_full_ctype(type_spec, &declarator.derived);
            if let Some(vs) = decl.resolve_vector_size(resolved_ctype.size()) {
                resolved_ctype = CType::Vector(Box::new(resolved_ctype), vs);
            }
            // Preserve sema's anonymous struct key for consistency with _Generic
            // type matching (see corresponding fix in lower_typedef for globals).
            if let Some(existing) = self.types.typedefs.get(&declarator.name) {
                let is_new_anon = matches!(&resolved_ctype, CType::Struct(k) | CType::Union(k) if k.starts_with("__anon_"));
                let is_existing_anon = matches!(existing, CType::Struct(k) | CType::Union(k) if k.starts_with("__anon_"));
                if is_new_anon && is_existing_anon && resolved_ctype != *existing {
                    let new_key = match &resolved_ctype {
                        CType::Struct(k) | CType::Union(k) => k.to_string(),
                        _ => unreachable!(),
                    };
                    let old_key = match existing {
                        CType::Struct(k) | CType::Union(k) => k.to_string(),
                        _ => unreachable!(),
                    };
                    let layout_copy = self.types.borrow_struct_layouts()
                        .get(&new_key)
                        .map(|l| l.as_ref().clone());
                    if let Some(layout) = layout_copy {
                        self.types.insert_struct_layout_scoped_from_ref(&old_key, layout);
                    }
                    resolved_ctype = existing.clone();
                }
            }
            // `typedef const IP CIP;` of a pointer typedef makes the pointer const.
            let mut resolved_ctype = Some(resolved_ctype);
            self.mark_written_pointer_const(&mut resolved_ctype, &decl.type_spec, decl.is_const());
            self.types.insert_typedef_scoped(declarator.name.clone(), resolved_ctype.expect("typedef type"));
            let is_const = self.decl_is_const(decl);
            self.types.set_typedef_const_scoped(&declarator.name, is_const);

            let effective_alignment = {
                let mut align = decl.alignment;
                if let Some(ref sizeof_ts) = decl.alignment_sizeof_type {
                    let real_sizeof = self.sizeof_type(sizeof_ts);
                    align = Some(align.map_or(real_sizeof, |a| a.max(real_sizeof)));
                }
                align.or_else(|| {
                    decl.alignas_type.as_ref().map(|ts| self.alignof_type(ts))
                })
            };
            if let Some(align) = effective_alignment {
                self.types.insert_typedef_alignment_scoped(declarator.name.clone(), align);
            }
            if self.func_state.is_some() {
                self.func_mut().vla_dim_memo.clear();
                if let Some(vla_size) = self.compute_vla_runtime_size(type_spec, &declarator.derived) {
                    let strides = self.vla_strides_for_decl(type_spec, &declarator.derived);
                    self.func_mut().insert_vla_typedef_size_scoped(declarator.name.clone(), vla_size, strides);
                }
            }
        }
    }

    fn detect_complex_array_elem(&self, type_spec: &TypeSpecifier, da: &DeclAnalysis) -> Option<CType> {
        if da.is_array && !da.is_pointer {
            let ctype = self.type_spec_to_ctype(type_spec);
            match ctype {
                CType::ComplexFloat => Some(CType::ComplexFloat),
                CType::ComplexDouble => Some(CType::ComplexDouble),
                CType::ComplexLongDouble => Some(CType::ComplexLongDouble),
                _ => None,
            }
        } else {
            None
        }
    }

    fn compute_explicit_alignment(&self, decl: &Declaration, type_spec: &TypeSpecifier) -> usize {
        let mut ea = if let Some(ref alignas_ts) = decl.alignas_type {
            self.alignof_type(alignas_ts)
        } else {
            decl.alignment.unwrap_or(0)
        };
        if let Some(ref sizeof_ts) = decl.alignment_sizeof_type {
            ea = ea.max(self.sizeof_type(sizeof_ts));
        }
        if let Some(&td_align) = self.typedef_alignment_for_type_spec(type_spec) {
            ea = ea.max(td_align);
        }
        ea
    }

    /// Emit VLA dynamic alloca with stack save at function and scope level.
    fn emit_vla_alloca(&mut self, vla_size_val: Value, explicit_align: usize) -> Value {
        let alloca = self.fresh_value();
        if !self.func().has_vla {
            self.func_mut().has_vla = true;
            let save_val = self.fresh_value();
            self.emit(Instruction::StackSave { dest: save_val });
            self.func_mut().vla_stack_save = Some(save_val);
        }
        if let Some(frame) = self.func().scope_stack.last() {
            if frame.scope_stack_save.is_none() {
                let scope_save = self.fresh_value();
                self.emit(Instruction::StackSave { dest: scope_save });
                self.func_mut().scope_stack.last_mut().unwrap().scope_stack_save = Some(scope_save);
            }
        }
        let vla_align = explicit_align.max(16);
        self.emit(Instruction::DynAlloca {
            dest: alloca,
            size: Operand::Value(vla_size_val),
            align: vla_align,
        });
        alloca
    }

    /// Whether a declaration's base type is const: written so, taken from a
    /// const typedef (see TypeContext::type_spec_base_const), or taken by
    /// `typeof(expr)` from a const expression (`typeof(cp)` for a `const
    /// int *cp`).
    pub(super) fn base_is_const(&self, type_spec: &TypeSpecifier, written_const: bool) -> bool {
        match type_spec {
            TypeSpecifier::Typeof(e) => {
                // As for a typedef, `const typeof(p)` of a pointer makes the
                // pointer const (see mark_written_pointer_const).
                let reaches = self.get_expr_ctype(e).is_none_or(|ct| const_reaches_base(&ct));
                self.expr_is_const_qualified(e) || (written_const && reaches)
            }
            _ => self.types.type_spec_base_const(type_spec, written_const),
        }
    }

    /// `const` written on a typedef or `typeof` of pointer type (`const IP p`
    /// for `typedef int *IP;`) makes that pointer itself const: mark it in
    /// the declared type, beneath the pointers and arrays the declarator
    /// adds.
    pub(super) fn mark_written_pointer_const(&self, c_type: &mut Option<CType>, type_spec: &TypeSpecifier, written_const: bool) {
        fn layers(ct: &CType) -> usize {
            match ct {
                CType::Pointer(inner, _) | CType::Array(inner, _) => 1 + layers(inner),
                _ => 0,
            }
        }
        if !written_const {
            return;
        }
        let mut leaf = type_spec;
        while let TypeSpecifier::Pointer(inner, _) | TypeSpecifier::Array(inner, _) = leaf {
            leaf = inner;
        }
        if !matches!(leaf, TypeSpecifier::TypedefName(_) | TypeSpecifier::Typeof(_)) {
            return;
        }
        let Some(mut node) = c_type.as_mut() else { return };
        let leaf_layers = layers(&self.type_spec_to_ctype(leaf));
        for _ in leaf_layers..layers(node) {
            node = match node {
                CType::Pointer(inner, _) | CType::Array(inner, _) => inner,
                _ => return,
            };
        }
        mark_pointer_const(node);
    }

    fn decl_is_const(&self, decl: &Declaration) -> bool {
        self.base_is_const(&decl.type_spec, decl.is_const())
    }

    fn register_local_var(
        &mut self, decl: &Declaration, declarator: &InitDeclarator,
        type_spec: &TypeSpecifier, da: &DeclAnalysis, alloca: Value,
        explicit_align: usize, vla_size: Option<Value>,
    ) {
        let mut local_info = LocalInfo::from_analysis(da, alloca, self.decl_is_const(decl));
        self.mark_written_pointer_const(&mut local_info.var.c_type, &decl.type_spec, decl.is_const());
        local_info.var.quals = decl.object_quals(declarator);
        if explicit_align > 0 {
            local_info.var.explicit_alignment = Some(explicit_align);
        }
        local_info.vla_size = vla_size;
        if vla_size.is_some() {
            let strides = self.vla_strides_for_decl(type_spec, &declarator.derived);
            if !strides.is_empty() {
                local_info.vla_strides = strides;
            }
        } else if let Some(strides) = self.vla_pointer_strides(type_spec, &declarator.derived) {
            local_info.vla_strides = strides;
        }
        local_info.asm_register = declarator.attrs.asm_register.clone();
        local_info.asm_register_has_init = declarator.attrs.asm_register.is_some() && declarator.init.is_some();
        local_info.cleanup_fn = declarator.attrs.cleanup_fn.clone();
        if let Some(ref cleanup_fn_name) = declarator.attrs.cleanup_fn {
            if let Some(frame) = self.func_mut().scope_stack.last_mut() {
                frame.cleanup_vars.push((cleanup_fn_name.clone(), alloca));
            }
        }
        self.insert_local_scoped(declarator.name.clone(), local_info);
    }

    fn track_fptr_sig(&mut self, declarator: &InitDeclarator, type_spec: &TypeSpecifier) {
        for (i, d) in declarator.derived.iter().enumerate() {
            if let DerivedDeclarator::FunctionPointer(params, _) = d {
                // The derived layout is: [return_type_pointers..., syntax_marker_Pointer,
                // FunctionPointer, ...]. Pointers before the FunctionPointer include the
                // syntax marker (1) plus any return-type pointer indirections.
                // If there are return-type pointers, the return type is a pointer.
                let ptr_count_before = declarator.derived[..i].iter()
                    .filter(|d| matches!(d, DerivedDeclarator::Pointer(_) | DerivedDeclarator::Array(_)))
                    .count();
                // Subtract 1 for the syntax marker pointer
                let return_type_ptrs = ptr_count_before.saturating_sub(1);
                let ret_ty = if return_type_ptrs > 0 {
                    IrType::Ptr
                } else {
                    self.type_spec_to_ir(type_spec)
                };
                let param_tys: Vec<IrType> = params.iter().map(|p| {
                    self.type_spec_to_ir(&p.type_spec)
                }).collect();
                self.func_meta.ptr_sigs.insert(declarator.name.clone(), FuncSig::for_ptr(ret_ty, param_tys));
                break;
            }
        }
    }

    fn lower_local_var_init(
        &mut self, init: &Initializer, decl: &Declaration, declarator: &InitDeclarator,
        da: &DeclAnalysis, alloca: Value, is_complex: bool, complex_elem_ctype: &Option<CType>,
    ) {
        match init {
            Initializer::Expr(expr) => {
                if decl.is_const() && !da.is_pointer && !da.is_array && !da.is_struct && !is_complex {
                    if let Some(const_val) = self.eval_const_expr(expr) {
                        if let Some(ival) = self.const_to_i64(&const_val) {
                            self.insert_const_local_scoped(declarator.name.clone(), ival);
                        }
                    }
                }
                self.lower_local_init_expr(expr, alloca, da, is_complex, decl);
            }
            Initializer::List(items) => {
                self.lower_local_init_list(
                    items, alloca, da, is_complex, complex_elem_ctype,
                    decl, &declarator.name,
                );
            }
        }
    }

    /// Handle static local variable declarations: emit as globals with mangled names.
    /// Static locals are initialized once at program start (via .data/.bss),
    /// not at every function call.
    fn lower_local_static_decl(&mut self, decl: &Declaration, declarator: &InitDeclarator, da: &DeclAnalysis, type_spec: &TypeSpecifier) {
        let static_id = self.next_static_local;
        let static_name = format!("{}.{}.{}", self.func_mut().name, declarator.name, static_id);

        // Register the bare name -> mangled name mapping before processing the initializer
        // so that &x in another static's initializer can resolve to the mangled name.
        self.insert_static_local_scoped(declarator.name.clone(), static_name.clone());

        // Register the global before evaluating its initializer so that
        // self-referential initializers (e.g., static struct work w = { .entry = { &w.entry, &w.entry } })
        // can resolve &w.entry via resolve_chained_member_access -> self.globals.get().
        // This mirrors the same pattern used in lower_global_decl().
        let mut ginfo = GlobalInfo::from_analysis(da);
        ginfo.var.quals = decl.object_quals(declarator);
        ginfo.is_const = self.base_is_const(&decl.type_spec, decl.is_const());
        self.mark_written_pointer_const(&mut ginfo.var.c_type, &decl.type_spec, decl.is_const());
        self.globals.insert(static_name.clone(), ginfo);

        // Determine initializer (evaluated at compile time for static locals)
        // For pointer arrays and scalar pointers, use Ptr as the base type for
        // initializer coercion (matching file-scope global handling). Without this,
        // base_ty is the pointee type (e.g., I8 for char*), causing NULL pointer
        // entries in pointer arrays to be emitted as 1-byte .byte 0 instead of
        // 8-byte .quad 0, corrupting the array layout.
        let init = if let Some(ref initializer) = declarator.init {
            let init_base_ty = if da.is_pointer && !da.is_array {
                da.var_ty  // scalar pointer: var_ty = Ptr
            } else if da.is_array_of_pointers || da.is_array_of_func_ptrs {
                IrType::Ptr  // pointer array: each element is Ptr
            } else {
                da.base_ty
            };
            self.lower_global_init(
                initializer, type_spec, init_base_ty, da.is_array,
                da.elem_size, da.actual_alloc_size, &da.struct_layout, &da.array_dim_strides,
            )
        } else {
            GlobalInit::Zero
        };

        // Compute natural alignment from the type specifier. This picks up
        // struct/union __attribute__((aligned(N))) that is part of the type
        // definition rather than the variable declaration. Without this,
        // `static struct fxregs_state fxregs` would get da.var_ty.align() == 1
        // (IrType::I8) instead of the struct's required 16-byte alignment.
        let c_align = self.alignof_type(type_spec);
        let natural = if c_align > 0 { c_align.max(da.var_ty.align()) } else { da.var_ty.align() };

        // Respect explicit __attribute__((aligned(N))) / _Alignas(N) on static locals.
        // Resolve _Alignas(type) via the lowerer for accurate typedef resolution.
        let mut explicit_align = if let Some(ref alignas_ts) = decl.alignas_type {
            Some(self.alignof_type(alignas_ts))
        } else {
            decl.alignment
        };
        // Recompute sizeof for aligned(sizeof(type)) with full layout info
        if let Some(ref sizeof_ts) = decl.alignment_sizeof_type {
            let real_sizeof = self.sizeof_type(sizeof_ts);
            explicit_align = Some(explicit_align.map_or(real_sizeof, |a| a.max(real_sizeof)));
        }
        // Also incorporate alignment from typedef
        if let Some(&td_align) = self.typedef_alignment_for_type_spec(type_spec) {
            explicit_align = Some(explicit_align.map_or(td_align, |a: usize| a.max(td_align)));
        }
        let has_explicit_align = explicit_align.is_some();
        let align = if let Some(explicit) = explicit_align {
            natural.max(explicit)
        } else {
            natural
        };

        // For struct initializers emitted as byte arrays, set element type to I8
        let global_ty = da.resolve_global_ty(&init);

        // For pointer variables, decl.is_const refers to the pointee type, not the variable.
        let var_is_const = decl.is_const() && !da.is_pointer
            && !da.is_array_of_pointers && !da.is_array_of_func_ptrs;

        self.emitted_global_names.insert(static_name.clone());
        self.module.globals.push(IrGlobal {
            name: static_name.clone(),
            ty: global_ty,
            size: da.actual_alloc_size,
            align,
            init,
            is_static: true,
            is_extern: false,
            is_common: false,
            section: declarator.attrs.section.clone(),
            is_weak: false,
            visibility: None,
            has_explicit_align,
            is_const: var_is_const,
            is_used: declarator.attrs.is_used(),
            is_thread_local: decl.is_thread_local(),
        });

        // Update the pre-registered global info with explicit alignment if present
        if let Some(ea) = explicit_align {
            if let Some(ginfo) = self.globals.get_mut(&static_name) {
                ginfo.var.explicit_alignment = Some(ea);
            }
        }

        // Store type info in locals (with static_global_name set so each use site
        // emits a fresh GlobalAddr in its own basic block, avoiding unreachable-block issues).
        let mut local_info = LocalInfo::for_static(da, static_name, self.decl_is_const(decl));
        self.mark_written_pointer_const(&mut local_info.var.c_type, &decl.type_spec, decl.is_const());
        local_info.var.quals = decl.object_quals(declarator);
        if let Some(ea) = explicit_align {
            local_info.var.explicit_alignment = Some(ea);
        }
        self.insert_local_scoped(declarator.name.clone(), local_info);
        self.next_static_local += 1;

        // Track function pointer return and param types for static locals too,
        // so that calls through static function pointers apply correct argument
        // promotions (e.g. float->double for unprototyped `float (*sfp)()`).
        for (i, d) in declarator.derived.iter().enumerate() {
            if let DerivedDeclarator::FunctionPointer(params, _) = d {
                let ptr_count_before = declarator.derived[..i].iter()
                    .filter(|d| matches!(d, DerivedDeclarator::Pointer(_) | DerivedDeclarator::Array(_)))
                    .count();
                let return_type_ptrs = ptr_count_before.saturating_sub(1);
                let ret_ty = if return_type_ptrs > 0 {
                    IrType::Ptr
                } else {
                    self.type_spec_to_ir(type_spec)
                };
                let param_tys: Vec<IrType> = params.iter().map(|p| {
                    self.type_spec_to_ir(&p.type_spec)
                }).collect();
                self.func_meta.ptr_sigs.insert(declarator.name.clone(), FuncSig::for_ptr(ret_ty, param_tys));
                break;
            }
        }
    }

    /// Lower a {real, imag} list initializer for a complex field.
    /// Stores the real and imaginary parts at dest_addr and dest_addr+comp_size.
    ///
    /// Also handles "braces around scalar" (C11 6.7.9): when _Complex is initialized
    /// with extra braces like `{{expr}}`, the inner braces are unwrapped.
    /// If the single expression is itself complex-typed, it is stored as a whole
    /// complex value rather than being treated as just the real component.
    pub(super) fn lower_complex_list_init(
        &mut self,
        sub_items: &[InitializerItem],
        dest_addr: Value,
        complex_ctype: &CType,
    ) {
        // Handle "braces around scalar" for _Complex types (C11 6.7.9):
        // If the list has a single item that is itself a List, unwrap the extra braces.
        if sub_items.len() == 1 && sub_items[0].designators.is_empty() {
            if let Initializer::List(inner_items) = &sub_items[0].init {
                return self.lower_complex_list_init(inner_items, dest_addr, complex_ctype);
            }
        }

        // If the list has a single expression that is complex-typed, store it as a
        // whole complex value (not as just the real component).
        if sub_items.len() == 1 && sub_items[0].designators.is_empty() {
            if let Initializer::Expr(e) = &sub_items[0].init {
                let expr_ctype = self.expr_ctype(e);
                if expr_ctype.is_complex() {
                    let complex_size = complex_ctype.size();
                    let src = self.lower_expr_to_complex(e, complex_ctype);
                    self.emit(Instruction::Memcpy {
                        dest: dest_addr,
                        src,
                        size: complex_size,
                    });
                    return;
                }
            }
        }

        let comp_ty = Self::complex_component_ir_type(complex_ctype);
        let comp_size = Self::complex_component_size(complex_ctype);
        // Store real part
        if let Some(first) = sub_items.first() {
            if let Initializer::Expr(e) = &first.init {
                let val = self.lower_expr(e);
                let expr_ty = self.get_expr_type(e);
                let val = self.emit_implicit_cast(val, expr_ty, comp_ty);
                self.emit(Instruction::Store { val, ptr: dest_addr, ty: comp_ty , seg_override: AddressSpace::Default, volatile: false, alias: AliasClass::ANY });
            }
        } else {
            let zero = Self::complex_zero(comp_ty);
            self.emit(Instruction::Store { val: zero, ptr: dest_addr, ty: comp_ty , seg_override: AddressSpace::Default, volatile: false, alias: AliasClass::ANY });
        }
        // Store imag part
        let imag_ptr = self.emit_gep_offset(dest_addr, comp_size, IrType::I8);
        if let Some(item) = sub_items.get(1) {
            if let Initializer::Expr(e) = &item.init {
                let val = self.lower_expr(e);
                let expr_ty = self.get_expr_type(e);
                let val = self.emit_implicit_cast(val, expr_ty, comp_ty);
                self.emit(Instruction::Store { val, ptr: imag_ptr, ty: comp_ty , seg_override: AddressSpace::Default, volatile: false, alias: AliasClass::ANY });
            }
        } else {
            let zero = Self::complex_zero(comp_ty);
            self.emit(Instruction::Store { val: zero, ptr: imag_ptr, ty: comp_ty , seg_override: AddressSpace::Default, volatile: false, alias: AliasClass::ANY });
        }
    }

    /// Emit a complex expression to a memory location at the given offset.
    /// Handles integer-to-complex conversion properly by using lower_expr_to_complex
    /// and then memcpy-ing the result to the destination.
    pub(super) fn emit_complex_expr_to_offset(&mut self, expr: &Expr, base_alloca: Value, offset: usize, complex_ctype: &CType) {
        let complex_size = complex_ctype.size();
        let src = self.lower_expr_to_complex(expr, complex_ctype);
        let dest_addr = self.emit_gep_offset(base_alloca, offset, IrType::Ptr);
        self.emit(Instruction::Memcpy {
            dest: dest_addr,
            src,
            size: complex_size,
        });
    }

    /// Lower an expression to a complex value, converting if needed.
    /// Returns a Value (pointer to the complex {real, imag} pair).
    pub(super) fn lower_expr_to_complex(&mut self, expr: &Expr, target_ctype: &CType) -> Value {
        let expr_ctype = self.expr_ctype(expr);
        let val = self.lower_expr(expr);
        if expr_ctype.is_complex() {
            if expr_ctype != *target_ctype {
                let val_v = self.operand_to_value(val);
                let converted = self.complex_to_complex(val_v, &expr_ctype, target_ctype);
                self.operand_to_value(converted)
            } else {
                self.operand_to_value(val)
            }
        } else {
            let converted = self.real_to_complex(val, &expr_ctype, target_ctype);
            self.operand_to_value(converted)
        }
    }

    /// Unwrap nested `Initializer::List` items to find the innermost expression.
    /// Used for double-brace init like `{{expr}}` to extract the `expr`.
    pub(super) fn unwrap_nested_init_expr(items: &[InitializerItem]) -> Option<&Expr> {
        if let Some(first) = items.first() {
            match &first.init {
                Initializer::Expr(e) => Some(e),
                Initializer::List(sub_items) => Self::unwrap_nested_init_expr(sub_items),
            }
        } else {
            None
        }
    }

    /// The dimension level a braced initializer at leaf position `flat_index`
    /// initializes: the coarsest level (0 = an element of this list) whose
    /// element boundary the position is on. Level `strides.len() - 1` is a
    /// leaf (a braced scalar).
    pub(super) fn brace_level(strides: &[usize], leaf_size: usize, flat_index: usize) -> usize {
        if leaf_size == 0 {
            return 0;
        }
        (0..strides.len())
            .find(|&l| {
                let count = strides[l] / leaf_size;
                count == 0 || flat_index.is_multiple_of(count)
            })
            .unwrap_or(strides.len().saturating_sub(1))
    }

    /// Whether any item of an initializer list, at any depth, has a designator.
    fn init_has_designator(items: &[InitializerItem]) -> bool {
        items.iter().any(|item| {
            !item.designators.is_empty()
                || matches!(&item.init, Initializer::List(sub) if Self::init_has_designator(sub))
        })
    }

    /// A string row of a multi-dimensional character array. The whole row is
    /// what the string initializes, so where a designator may have come back
    /// to a row an earlier string filled ({ "abcd", [0] = "x" }) the bytes
    /// after a shorter string's NUL are zeroed; the wide paths store the
    /// whole row already, and without designators the array was zeroed first.
    fn emit_init_string_row(&mut self, alloca: Value, e: &Expr, base_ty: IrType, offset: usize, max_bytes: usize, may_override: bool) -> bool {
        if may_override {
            if let Expr::StringLiteral(s, _) = e {
                if matches!(base_ty, IrType::I8 | IrType::U8) {
                    let end = s.chars().count() + 1;
                    if end < max_bytes {
                        self.zero_init_region(alloca, offset + end, max_bytes - end);
                    }
                }
            }
        }
        self.emit_string_row_to_alloca(alloca, e, base_ty, offset, max_bytes)
    }

    /// Lower a multi-dimensional array initializer list.
    /// Handles nested braces like `{{1,2,3},{4,5,6}}` for `int a[2][3]`.
    pub(super) fn lower_array_init_list(
        &mut self,
        items: &[InitializerItem],
        alloca: Value,
        base_ty: IrType,
        array_dim_strides: &[usize],
    ) {
        let mut flat_index = 0usize;
        // A designator can move back over a row a string already filled; only
        // then must a shorter string zero the rest of it.
        let may_override = Self::init_has_designator(items);
        self.lower_array_init_recursive(items, alloca, base_ty, array_dim_strides, &mut flat_index, may_override);
    }

    /// Recursive helper for multi-dimensional array initialization.
    /// Processes each initializer item, recursing for nested braces and
    /// advancing the flat_index to track the current element position.
    fn lower_array_init_recursive(
        &mut self,
        items: &[InitializerItem],
        alloca: Value,
        base_ty: IrType,
        array_dim_strides: &[usize],
        flat_index: &mut usize,
        may_override: bool,
    ) {
        let elem_size = *array_dim_strides.last().unwrap_or(&1);
        let base_type_size = base_ty.size().max(1);
        let sub_elem_count = if array_dim_strides.len() > 1 && elem_size > 0 {
            array_dim_strides[0] / elem_size
        } else {
            1
        };

        // Designators in this list index the braced aggregate it initializes,
        // which starts where the list does: in { {1}, { [1] = 3 } } for
        // int[2][3][2], [1] is a[1][1], not a[0][1].
        let list_base = *flat_index;
        for item in items {
            // Check for multi-dimensional index designators: [i][j]...
            let index_designators: Vec<usize> = item.designators.iter().filter_map(|d| {
                if let Designator::Index(ref idx_expr) = d {
                    self.eval_const_expr_for_designator(idx_expr)
                } else {
                    None
                }
            }).collect();

            if !index_designators.is_empty() {
                // Compute flat scalar index from multi-dimensional indices
                let mut target_flat = list_base;
                for (i, &idx) in index_designators.iter().enumerate() {
                    let elems_per_entry = if i < array_dim_strides.len() && base_type_size > 0 {
                        array_dim_strides[i] / base_type_size
                    } else {
                        1
                    };
                    target_flat += idx * elems_per_entry;
                }

                match &item.init {
                    Initializer::List(sub_items) => {
                        // Set flat_index to designated position and recurse
                        *flat_index = target_flat;
                        let remaining_dims = array_dim_strides.len().saturating_sub(index_designators.len());
                        let sub_strides = &array_dim_strides[array_dim_strides.len() - remaining_dims..];
                        if remaining_dims > 0 {
                            // The braces initialize the whole sub-array: what
                            // an earlier initializer stored in the rest of it
                            // is zeroed ({ {1, 2, 3}, [0] = {7} } gives {7, 0, 0}).
                            let whole = array_dim_strides[index_designators.len() - 1];
                            self.zero_init_region(alloca, target_flat * elem_size, whole);
                            self.lower_array_init_recursive(sub_items, alloca, base_ty, sub_strides, flat_index, may_override);
                            // What follows starts at the next subobject: in
                            // { 1, 2, [1] = { 5 }, 6 } for int[2][3], 6 is a[2] (excess).
                            if let Some(n) = whole.checked_div(elem_size) {
                                *flat_index = target_flat + n;
                            }
                        } else {
                            for sub_item in sub_items {
                                if let Initializer::Expr(e) = &sub_item.init {
                                    let val = self.lower_and_cast_init_expr(e, base_ty);
                                    self.emit_array_element_store(alloca, val, *flat_index * elem_size, base_ty);
                                    *flat_index += 1;
                                }
                            }
                        }
                    }
                    Initializer::Expr(e) => {
                        if self.emit_init_string_row(alloca, e, base_ty, target_flat * elem_size, sub_elem_count * elem_size, may_override) {
                            *flat_index = target_flat + sub_elem_count;
                            continue;
                        }
                        let val = self.lower_and_cast_init_expr(e, base_ty);
                        self.emit_array_element_store(alloca, val, target_flat * elem_size, base_ty);
                        *flat_index = target_flat + 1;
                    }
                }
                continue;
            }

            let start_index = *flat_index;
            match &item.init {
                Initializer::List(sub_items) => {
                    // After elided items, a brace initializes the current
                    // subobject (C11 6.7.9p20): the coarsest level whose
                    // boundary the position is on. {1, 2, {3}} for
                    // int[][2][2] gives a[0][1] = {3}, not a[1].
                    let level = Self::brace_level(array_dim_strides, elem_size, *flat_index);
                    let braced_string = match sub_items.as_slice() {
                        [only] if only.designators.is_empty() => match &only.init {
                            Initializer::Expr(e) if Self::is_string_row(e, base_ty) => Some(e),
                            _ => None,
                        },
                        _ => None,
                    };
                    if let (true, Some(e)) = (level + 2 == array_dim_strides.len(), braced_string) {
                        // {"cd"} for a char (or wide character) row: a whole row, or one
                        // inside an elided element.
                        let level_count = array_dim_strides[level] / elem_size;
                        self.emit_init_string_row(alloca, e, base_ty, *flat_index * elem_size, level_count * elem_size, may_override);
                        *flat_index = start_index + level_count;
                    } else if level > 0 && level + 1 < array_dim_strides.len() {
                        let level_count = array_dim_strides[level] / elem_size;
                        self.lower_array_init_recursive(sub_items, alloca, base_ty, &array_dim_strides[level + 1..], flat_index, may_override);
                        let boundary = start_index + level_count;
                        if *flat_index < boundary {
                            *flat_index = boundary;
                        }
                    } else if level > 0 {
                        // A braced scalar inside an elided row.
                        if let Some(e) = Self::unwrap_nested_init_expr(sub_items) {
                            let val = self.lower_and_cast_init_expr(e, base_ty);
                            self.emit_array_element_store(alloca, val, *flat_index * elem_size, base_ty);
                        }
                        *flat_index = start_index + 1;
                    } else if array_dim_strides.len() > 1 {
                        self.lower_array_init_recursive(sub_items, alloca, base_ty, &array_dim_strides[1..], flat_index, may_override);
                    } else {
                        // Bottom level: treat as flat elements
                        for sub_item in sub_items {
                            if let Initializer::Expr(e) = &sub_item.init {
                                let val = self.lower_and_cast_init_expr(e, base_ty);
                                self.emit_array_element_store(alloca, val, *flat_index * elem_size, base_ty);
                                *flat_index += 1;
                            }
                        }
                    }
                    // Advance to next sub-array boundary after a braced sub-list
                    // This handles partial initialization: {{1,2},{3}} for int a[2][3]
                    // After {1,2} we advance to index 3 (next row), after {3} to index 6
                    if array_dim_strides.len() > 1 && level == 0 {
                        let boundary = start_index + sub_elem_count;
                        if *flat_index < boundary {
                            *flat_index = boundary;
                        }
                    }
                }
                Initializer::Expr(e) => {
                    // String literal fills a sub-array (a row) in char (or wide character) arrays
                    let max_str_bytes = sub_elem_count * elem_size;
                    if self.emit_init_string_row(alloca, e, base_ty, *flat_index * elem_size, max_str_bytes, may_override) {
                        let string_stride = if array_dim_strides.len() >= 2 {
                            array_dim_strides[array_dim_strides.len() - 2] / elem_size
                        } else {
                            sub_elem_count
                        };
                        *flat_index += string_stride;
                        continue;
                    }
                    // Bare scalar: fills one base element without sub-array padding
                    let val = self.lower_and_cast_init_expr(e, base_ty);
                    self.emit_array_element_store(alloca, val, *flat_index * elem_size, base_ty);
                    *flat_index += 1;
                }
            }
        }
    }

    /// Lower an expression and cast it to the target type (e.g., int to float).
    pub(super) fn lower_and_cast_init_expr(&mut self, expr: &Expr, target_ty: IrType) -> Operand {
        let val = self.lower_expr(expr);
        let expr_ty = self.get_expr_type(expr);
        self.emit_implicit_cast(val, expr_ty, target_ty)
    }

    /// Main statement lowering dispatcher. Delegates to per-statement-type methods.
    pub(super) fn lower_stmt(&mut self, stmt: &Stmt) {
        self.forget_statement_memos();
        // Set the current span for debug info tracking. All instructions emitted
        // while lowering this statement will inherit this source location.
        if let Some(span) = stmt.span() {
            self.func_mut().current_span = span;
        }
        match stmt {
            Stmt::Return(expr, _span) => {
                let op = expr.as_ref().map(|e| self.lower_return_expr(e));
                // Emit cleanup calls for all active scopes before returning
                let all_cleanups = self.collect_all_scope_cleanup_vars();
                self.emit_cleanup_calls(&all_cleanups);
                self.terminate(Terminator::Return(op));
                let label = self.fresh_label();
                self.start_block(label);
            }
            Stmt::Expr(Some(expr)) => {
                // For expression statements, use the expression's span for better precision
                self.func_mut().current_span = expr.span();
                self.lower_expr(expr);
            }
            Stmt::Expr(None) => {}
            Stmt::Compound(compound) => self.lower_compound_stmt(compound),
            Stmt::If(cond, then_stmt, else_stmt, _span) => self.lower_if_stmt(cond, then_stmt, else_stmt.as_deref()),
            Stmt::While(cond, body, _span) => self.lower_while_stmt(cond, body),
            Stmt::For(init, cond, inc, body, _span) => self.lower_for_stmt(init, cond, inc, body),
            Stmt::DoWhile(body, cond, _span) => self.lower_do_while_stmt(body, cond),
            Stmt::Break(_span) => self.lower_break_stmt(),
            Stmt::Continue(_span) => self.lower_continue_stmt(),
            Stmt::Switch(expr, body, _span) => self.lower_switch_stmt(expr, body),
            Stmt::Case(expr, stmt, _span) => self.lower_case_stmt(expr, stmt),
            Stmt::CaseRange(low_expr, high_expr, stmt, _span) => self.lower_case_range_stmt(low_expr, high_expr, stmt),
            Stmt::Default(stmt, _span) => self.lower_default_stmt(stmt),
            Stmt::Goto(label, _span) => self.lower_goto_stmt(label),
            Stmt::GotoIndirect(expr, _span) => self.lower_goto_indirect_stmt(expr),
            Stmt::Label(name, stmt, _span) => self.lower_label_stmt(name, stmt),
            Stmt::Declaration(decl) => {
                self.func_mut().current_span = decl.span;
                self.lower_local_decl(decl);
            }
            Stmt::InlineAsm { template, outputs, inputs, clobbers, goto_labels } => {
                self.lower_inline_asm_stmt(template, outputs, inputs, clobbers, goto_labels);
            }
        }
    }

    /// The value of a VLA dimension of the declarator being lowered,
    /// evaluated the first time it is asked for (`vla_dim_memo`).
    fn lower_vla_dim(&mut self, expr: &Expr) -> Value {
        let key = expr as *const Expr;
        if let Some(&(_, v)) = self.func().vla_dim_memo.iter().find(|(k, _)| *k == key) {
            return v;
        }
        let op = self.lower_expr(expr);
        let v = self.operand_to_value(op);
        self.func_mut().vla_dim_memo.push((key, v));
        v
    }

    /// Compute the runtime sizeof for a VLA local variable.
    /// Returns Some(Value) if any array dimension is a non-constant expression.
    /// The Value holds the total byte size (product of all dimensions * element_size).
    /// Returns None if all dimensions are compile-time constants.
    pub(super) fn compute_vla_runtime_size(
        &mut self,
        type_spec: &TypeSpecifier,
        derived: &[DerivedDeclarator],
    ) -> Option<Value> {
        // Collect array dimensions from derived declarators
        let array_dims: Vec<&Option<Box<Expr>>> = derived.iter().filter_map(|d| {
            if let DerivedDeclarator::Array(size) = d {
                Some(size)
            } else {
                None
            }
        }).collect();

        // A VLA typedef has its size evaluated once, at the typedef (C11
        // 6.7.8p3); an object declared with it, or an array of them, takes
        // that size, whatever the size expressions' variables hold now.
        if let TypeSpecifier::TypedefName(name) = type_spec {
            let only_arrays = derived.iter().all(|d| matches!(d, DerivedDeclarator::Array(_)));
            if only_arrays {
                if let Some(&td_size) = self.func().vla_typedef_sizes.get(name) {
                    let ptr_int_ty = target_int_ir_type();
                    let mut total = td_size;
                    for expr in array_dims.iter().copied().flatten() {
                        let dim = match self.expr_as_array_size(expr) {
                            Some(c) => Operand::Const(IrConst::ptr_int(c)),
                            None => Operand::Value(self.lower_vla_dim(expr)),
                        };
                        total =self.emit_binop_val(IrBinOp::Mul, Operand::Value(total), dim, ptr_int_ty);
                    }
                    return Some(total);
                }
            }
        }

        if array_dims.is_empty() {
            // Check if the type_spec itself is an Array (typedef'd VLA)
            return self.compute_vla_size_from_type_spec(type_spec);
        }

        // Check if any dimension is non-constant
        let mut has_vla = false;
        for expr in array_dims.iter().copied().flatten() {
            if self.expr_as_array_size(expr).is_none() {
                has_vla = true;
                break;
            }
        }

        if !has_vla {
            return None; // All dimensions are compile-time constants
        }

        // Compute element size, accounting for pointer/function-pointer derivations.
        // For `int *ap[n]`, derived = [Pointer, Array(n)] and type_spec = int.
        // The element type is actually `int*` (8 bytes), not `int` (4 bytes).
        // We detect this by checking if any Pointer/FunctionPointer derivation
        // appears before (or among) the array dimensions.
        let base_elem_size = self.vla_base_element_size(type_spec, derived);

        // Build runtime product: dim0 * dim1 * ... * base_elem_size
        let mut result: Option<Value> = None;
        let mut const_product: usize = base_elem_size;

        for expr in array_dims.iter().copied().flatten() {
            if let Some(const_val) = self.expr_as_array_size(expr) {
                // Constant dimension - accumulate
                const_product *= const_val as usize;
            } else {
                // Runtime dimension - emit multiplication
                let dim_value = self.lower_vla_dim(expr);

                let ptr_int_ty = target_int_ir_type();
                result = if let Some(prev) = result {
                    let mul = self.emit_binop_val(IrBinOp::Mul, Operand::Value(prev), Operand::Value(dim_value), ptr_int_ty);
                    Some(mul)
                } else {
                    // First runtime dim: multiply by accumulated constants
                    if const_product > 1 {
                        let mul = self.emit_binop_val(IrBinOp::Mul, Operand::Value(dim_value), Operand::Const(IrConst::ptr_int(const_product as i64)), ptr_int_ty);
                        const_product = 1;
                        Some(mul)
                    } else {
                        Some(dim_value)
                    }
                };
            }
        }

        // If we have remaining constant factors, multiply them in
        if let Some(prev) = result {
            if const_product > 1 {
                let ptr_int_ty = target_int_ir_type();
                let mul = self.emit_binop_val(IrBinOp::Mul, Operand::Value(prev), Operand::Const(IrConst::ptr_int(const_product as i64)), ptr_int_ty);
                return Some(mul);
            }
            return Some(prev);
        }

        None
    }

    /// Subscript strides for a pointer to a VLA type: `int (*p)[m]` (derived
    /// `[Array(m), Pointer]`) or `T *p` with `T` a VLA typedef. Entry 0 is
    /// the runtime pointee size, the step of `p + 1` and `p[i]`; the
    /// pointee's own strides follow. None when the pointee has a constant size.
    fn vla_pointer_strides(
        &mut self,
        type_spec: &TypeSpecifier,
        derived: &[DerivedDeclarator],
    ) -> Option<Vec<Option<Value>>> {
        let Some((DerivedDeclarator::Pointer(_), pointee)) = derived.split_last() else {
            return None;
        };
        if !pointee.iter().all(|d| matches!(d, DerivedDeclarator::Array(_))) {
            return None;
        }
        let is_vla_typedef = matches!(type_spec, TypeSpecifier::TypedefName(name)
            if self.func().vla_typedef_sizes.contains_key(name));
        let has_vla_dim = pointee.iter().any(|d| matches!(d,
            DerivedDeclarator::Array(Some(e)) if self.expr_as_array_size(e).is_none()));
        if !is_vla_typedef && !has_vla_dim {
            return None;
        }
        let size = self.compute_vla_runtime_size(type_spec, pointee)?;
        let mut strides = vec![Some(size)];
        let inner = self.vla_strides_for_decl(type_spec, pointee);
        if inner.is_empty() {
            strides.push(None);
        } else {
            strides.extend(inner);
        }
        Some(strides)
    }

    /// Subscript strides for a declaration whose type is a VLA typedef name,
    /// possibly with more array dimensions in front (`Row a[n]`): the outer
    /// levels step by (inner outer dims) * sizeof(typedef), then the typedef's
    /// own strides follow. Any other declaration uses compute_vla_local_strides.
    pub(super) fn vla_strides_for_decl(
        &mut self,
        type_spec: &TypeSpecifier,
        derived: &[DerivedDeclarator],
    ) -> Vec<Option<Value>> {
        if let TypeSpecifier::TypedefName(name) = type_spec {
            let only_arrays = derived.iter().all(|d| matches!(d, DerivedDeclarator::Array(_)));
            let td = self.func().vla_typedef_sizes.get(name).copied();
            if let (true, Some(td_size)) = (only_arrays, td) {
                let td_strides = self.func().vla_typedef_strides.get(name).cloned().unwrap_or_default();
                let outer: Vec<Option<Box<Expr>>> = derived.iter().filter_map(|d| match d {
                    DerivedDeclarator::Array(e) => Some(e.clone()),
                    _ => None,
                }).collect();
                if outer.is_empty() {
                    return td_strides;
                }
                let k = outer.len();
                let ptr_int_ty = target_int_ir_type();
                let mut outer_strides: Vec<Option<Value>> = vec![None; k];
                let mut cur = td_size;
                outer_strides[k - 1] = Some(cur);
                for i in (0..k - 1).rev() {
                    let dim = match outer[i + 1].as_deref() {
                        Some(e) => match self.expr_as_array_size(e) {
                            Some(c) => Operand::Const(IrConst::ptr_int(c)),
                            None => Operand::Value(self.lower_vla_dim(e)),
                        },
                        None => Operand::Const(IrConst::ptr_int(0)),
                    };
                    cur = self.emit_binop_val(IrBinOp::Mul, Operand::Value(cur), dim, ptr_int_ty);
                    outer_strides[i] = Some(cur);
                }
                // The typedef's own levels: its saved strides, or (1-D typedef)
                // a constant element size and the terminating entry.
                if td_strides.is_empty() {
                    outer_strides.extend([None, None]);
                } else {
                    outer_strides.extend(td_strides);
                }
                return outer_strides;
            }
        }
        self.compute_vla_local_strides(type_spec, derived)
    }

    /// Compute VLA strides for a local VLA variable declaration.
    ///
    /// For `double a[n][m]`, we need strides:
    ///   stride[0] = m * sizeof(double)   (stride for first dimension = row stride)
    ///   stride[1] = sizeof(double)       (stride for second dimension = element stride)
    ///
    /// The strides array has one entry per array dimension. Each entry is
    /// `Some(Value)` if the stride requires a runtime computation, or `None`
    /// if it's a compile-time constant (handled by the fallback path).
    ///
    /// We process dimensions from innermost to outermost, accumulating the
    /// product of inner dimensions * base element size.
    pub(super) fn compute_vla_local_strides(
        &mut self,
        type_spec: &TypeSpecifier,
        derived: &[DerivedDeclarator],
    ) -> Vec<Option<Value>> {
        // Collect array dimensions from derived declarators
        let array_dims: Vec<&Option<Box<Expr>>> = derived.iter().filter_map(|d| {
            if let DerivedDeclarator::Array(size) = d {
                Some(size)
            } else {
                None
            }
        }).collect();

        if array_dims.len() < 2 {
            // For 1D VLAs, no stride info needed (the element size is known at compile time)
            return vec![];
        }

        // Check if any dimension is a VLA
        let mut has_vla = false;
        for expr in array_dims.iter().copied().flatten() {
            if self.expr_as_array_size(expr).is_none() {
                has_vla = true;
                break;
            }
        }
        if !has_vla {
            return vec![];
        }

        // Account for pointer derivations in element size (same as compute_vla_runtime_size)
        let base_elem_size = self.vla_base_element_size(type_spec, derived);
        let num_dims = array_dims.len();
        let num_strides = num_dims + 1; // +1 for base element size level
        let mut vla_strides: Vec<Option<Value>> = vec![None; num_strides];

        // Process dimensions from innermost (last) to outermost (first).
        // Each stride[i] = product of all inner dimension sizes * base_elem_size.
        // stride[num_dims-1] is always base_elem_size (the innermost element stride).
        // stride[i] = array_dims[i+1] * stride[i+1] for i < num_dims-1.
        let mut current_stride: Option<Value> = None;
        let mut current_const_stride: usize = base_elem_size;

        for i in (0..num_dims).rev() {
            if i == num_dims - 1 {
                // Innermost dimension: stride is base_elem_size (compile-time constant)
                // No need to set vla_strides[i] since the fallback handles constants.
                // But we need to track it for computing outer strides.
                continue;
            }

            // The stride for dimension i = dimension_size[i+1] * stride[i+1]
            // We need to compute this from the (i+1)th dimension.
            let inner_dim = &array_dims[i + 1];
            if let Some(expr) = inner_dim {
                if let Some(const_val) = self.expr_as_array_size(expr) {
                    // Inner dimension is a compile-time constant
                    current_const_stride *= const_val as usize;
                    if current_stride.is_some() {
                        // Previous stride was runtime, multiply by constant
                        let ptr_int_ty = target_int_ir_type();
                        let stride_val = self.emit_binop_val(
                            IrBinOp::Mul,
                            Operand::Value(current_stride.unwrap()),
                            Operand::Const(IrConst::ptr_int(const_val)),
                            ptr_int_ty,
                        );
                        current_stride = Some(stride_val);
                        vla_strides[i] = Some(stride_val);
                    }
                    // else: purely const, fallback handles it
                } else {
                    // Inner dimension is a runtime VLA dimension
                    let dim_value = self.lower_vla_dim(expr);

                    let stride_val = if let Some(prev) = current_stride {
                        let ptr_int_ty = target_int_ir_type();
                        self.emit_binop_val(
                            IrBinOp::Mul,
                            Operand::Value(dim_value),
                            Operand::Value(prev),
                            ptr_int_ty,
                        )
                    } else {
                        // First runtime dimension: multiply by accumulated const
                        if current_const_stride > 1 {
                            let ptr_int_ty = crate::common::types::target_int_ir_type();
                            self.emit_binop_val(
                                IrBinOp::Mul,
                                Operand::Value(dim_value),
                                Operand::Const(IrConst::ptr_int(current_const_stride as i64)),
                                ptr_int_ty,
                            )
                        } else {
                            dim_value
                        }
                    };
                    current_stride = Some(stride_val);
                    current_const_stride = 0;
                    vla_strides[i] = Some(stride_val);
                }
            }
        }

        vla_strides
    }

    /// Compute the base element size for a VLA declaration, accounting for
    /// pointer/function-pointer derivations in the declarator.
    ///
    /// For `int *ap[n]`, derived = [Pointer, Array(n)] and type_spec = int.
    /// The element type is `int*` (pointer, 8 bytes), not `int` (4 bytes).
    /// We detect this by checking whether any Pointer or FunctionPointer
    /// derivation appears in the derived list alongside Array entries.
    /// If the outermost (last) derivation is an Array and there's a Pointer
    /// before it, the array elements are pointers (8 bytes on 64-bit).
    fn vla_base_element_size(&self, type_spec: &TypeSpecifier, derived: &[DerivedDeclarator]) -> usize {
        let has_pointer = derived.iter().any(|d| matches!(d, DerivedDeclarator::Pointer(_)));
        let has_func_ptr = derived.iter().any(|d| matches!(d,
            DerivedDeclarator::FunctionPointer(_, _) | DerivedDeclarator::Function(_, _)));
        let has_array = derived.iter().any(|d| matches!(d, DerivedDeclarator::Array(_)));
        let last_is_array = matches!(derived.last(), Some(DerivedDeclarator::Array(_)));

        if has_array && (has_pointer || has_func_ptr) && last_is_array {
            // Array of pointers (e.g., int *ap[n], void (*fns[n])(int))
            // Each element is a pointer.
            crate::common::types::target_ptr_size()
        } else {
            // Plain array of the base type (e.g., int a[n], double b[n][m])
            self.sizeof_type(type_spec)
        }
    }

    /// Compute VLA size from a typedef'd array type (e.g., typedef char buf[n]).
    fn compute_vla_size_from_type_spec(&mut self, type_spec: &TypeSpecifier) -> Option<Value> {
        let resolved = self.resolve_type_spec(type_spec).clone();
        match &resolved {
            TypeSpecifier::Array(elem, Some(size_expr)) => {
                if self.expr_as_array_size(size_expr).is_some() {
                    return None; // Constant size
                }
                // Clone what we need before mutable borrow
                let size_expr_clone = size_expr.clone();
                let elem_size = self.sizeof_type(elem);
                // Runtime size expression
                let dim_val = self.lower_expr(&size_expr_clone);
                let dim_value = self.operand_to_value(dim_val);
                if elem_size > 1 {
                    let ptr_int_ty = crate::common::types::target_int_ir_type();
                    let mul = self.emit_binop_val(IrBinOp::Mul, Operand::Value(dim_value), Operand::Const(IrConst::ptr_int(elem_size as i64)), ptr_int_ty);
                    Some(mul)
                } else {
                    Some(dim_value)
                }
            }
            _ => None,
        }
    }
}

/// A declaration type taken from an expression of variably modified type
/// (see Lowerer::typeof_vla).
enum TypeofVla {
    /// The hidden VLA typedef standing for the array type.
    Array(TypeSpecifier),
    /// The subscript strides of a pointer to a VLA type.
    Pointer(Vec<Option<Value>>),
}
