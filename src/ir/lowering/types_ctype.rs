//! CType conversion for the lowerer.
//!
//! Bidirectional conversion between TypeSpecifier and CType, function
//! pointer parameter handling, struct/union-to-CType conversion, and
//! the TypeConvertContext trait implementation.

use crate::common::type_builder;
use crate::frontend::parser::ast::{
    DerivedDeclarator,
    EnumVariant,
    Expr,
    ParamDecl,
    StructFieldDecl,
    TypeSpecifier,
};
use crate::common::types::{AccessQuals, StructField, StructLayout, CType};
use super::lower::Lowerer;

impl Lowerer {
    /// Convert a CType back to a TypeSpecifier (for typeof and __auto_type resolution).
    pub(super) fn ctype_to_type_spec(ctype: &CType) -> TypeSpecifier {
        match ctype {
            CType::Void => TypeSpecifier::Void,
            CType::Bool => TypeSpecifier::Bool,
            CType::Char => TypeSpecifier::Char,
            CType::SChar => TypeSpecifier::SignedChar,
            CType::UChar => TypeSpecifier::UnsignedChar,
            CType::Short => TypeSpecifier::Short,
            CType::UShort => TypeSpecifier::UnsignedShort,
            CType::Int => TypeSpecifier::Int,
            CType::UInt => TypeSpecifier::UnsignedInt,
            CType::Long => TypeSpecifier::Long,
            CType::ULong => TypeSpecifier::UnsignedLong,
            CType::LongLong => TypeSpecifier::LongLong,
            CType::ULongLong => TypeSpecifier::UnsignedLongLong,
            CType::Int128 => TypeSpecifier::Int128,
            CType::UInt128 => TypeSpecifier::UnsignedInt128,
            CType::Float => TypeSpecifier::Float,
            CType::Double => TypeSpecifier::Double,
            CType::LongDouble => TypeSpecifier::LongDouble,
            CType::ComplexFloat => TypeSpecifier::ComplexFloat,
            CType::ComplexDouble => TypeSpecifier::ComplexDouble,
            CType::ComplexLongDouble => TypeSpecifier::ComplexLongDouble,
            CType::Pointer(inner, quals) => {
                // Special case: Pointer(Function(...)) -> FunctionPointer TypeSpecifier
                // This preserves function pointer type info through the CType -> TypeSpecifier
                // roundtrip, which is critical for typeof on function pointer variables.
                // Without this, typeof(func_ptr_var) would lose the function type and produce
                // Pointer(Int), causing local variables to be misidentified as extern symbols.
                if let CType::Function(ft) = inner.as_ref() {
                    let ret_ts = Self::ctype_to_type_spec(&ft.return_type);
                    let param_decls: Vec<ParamDecl> = ft.params.iter().map(|(cty, name)| {
                        ParamDecl {
                            type_spec: Self::ctype_to_type_spec(cty),
                            name: name.clone(),
                            fptr_params: None,
                            is_const: false,
                            is_volatile: false,
                            vla_size_exprs: Vec::new(),
                            fptr_inner_ptr_depth: 0,
                            fptr_variadic: false,
                        }
                    }).collect();
                    if quals.pointer_const {
                        // FunctionPointer has no qualifiers of its own; a const
                        // one is a pointer to the bare function type.
                        TypeSpecifier::Pointer(
                            Box::new(TypeSpecifier::BareFunction(Box::new(ret_ts), param_decls, ft.variadic)),
                            *quals)
                    } else {
                        TypeSpecifier::FunctionPointer(Box::new(ret_ts), param_decls, ft.variadic)
                    }
                } else {
                    TypeSpecifier::Pointer(Box::new(Self::ctype_to_type_spec(inner)), *quals)
                }
            }
            CType::Array(elem, size) => TypeSpecifier::Array(
                Box::new(Self::ctype_to_type_spec(elem)),
                size.map(|s| Box::new(Expr::IntLiteral(s as i64, crate::common::source::Span::dummy()))),
            ),
            CType::Struct(key) => {
                // Extract tag name from key (e.g., "struct.Foo" -> "Foo")
                // For anonymous structs (key like "__anon_struct_N"), use the
                // full key as the tag so get_struct_layout_for_type can find it.
                if let Some(tag) = key.strip_prefix("struct.") {
                    TypeSpecifier::Struct(Some(tag.to_string()), None, false, None, None, false)
                } else {
                    TypeSpecifier::Struct(Some(key.to_string()), None, false, None, None, false)
                }
            }
            CType::Union(key) => {
                // Extract tag name from key (e.g., "union.Bar" -> "Bar")
                // For anonymous unions (key like "__anon_struct_N"), use the
                // full key as the tag so get_struct_layout_for_type can find it.
                if let Some(tag) = key.strip_prefix("union.") {
                    TypeSpecifier::Union(Some(tag.to_string()), None, false, None, None, false)
                } else {
                    TypeSpecifier::Union(Some(key.to_string()), None, false, None, None, false)
                }
            }
            CType::Enum(et) => {
                TypeSpecifier::Enum(et.name.clone(), None, et.is_packed, None)
            }
            CType::Function(ft) => {
                // Bare function type — NOT a pointer. Use BareFunction so that
                // typeof(func_name) preserves the function type without adding a
                // pointer level. FunctionPointer already includes a pointer wrapper.
                let ret_ts = Self::ctype_to_type_spec(&ft.return_type);
                let param_decls: Vec<ParamDecl> = ft.params.iter().map(|(cty, name)| {
                    ParamDecl {
                        type_spec: Self::ctype_to_type_spec(cty),
                        name: name.clone(),
                        fptr_params: None,
                        is_const: false,
                        is_volatile: false,
                        vla_size_exprs: Vec::new(),
                        fptr_inner_ptr_depth: 0,
                        fptr_variadic: false,
                    }
                }).collect();
                TypeSpecifier::BareFunction(Box::new(ret_ts), param_decls, ft.variadic)
            }
            // Vector types fall back to element type for type-spec conversion (used
            // by implicit cast logic). This is safe because vector operations are
            // lowered element-wise and never rely on this round-trip for sizing.
            // TODO: Vector subscript (v[i]) and unary ops (-v, ~v) not yet implemented
            CType::Vector(elem, _) => Self::ctype_to_type_spec(elem),
        }
    }

    /// Build the CType for a function parameter, correctly handling function
    /// pointer parameters (both explicit syntax and typedef'd).
    ///
    /// For explicit function pointer params like `void (*callback)(int, int)`,
    /// the parser sets `fptr_params` to Some(...) and we build
    /// CType::Pointer(CType::Function(...)).
    ///
    /// For typedef'd function pointer params like `lua_Alloc f`, the parser
    /// doesn't set `fptr_params` (the function pointer nature is hidden in the
    /// typedef). We detect this by checking if the resolved type spec has
    /// DerivedDeclarator::FunctionPointer info stored in function_typedefs or
    /// by checking the original typedef declaration.
    pub(super) fn param_ctype(&self, param: &crate::frontend::parser::ast::ParamDecl) -> CType {
        // Case 1: explicit function pointer syntax - fptr_params is set
        if let Some(ref fptr_params) = param.fptr_params {
            let return_ctype = self.type_spec_to_ctype(&param.type_spec);
            // The parser's `is_func_ptr` flag adds exactly one Pointer layer for
            // the (*name) indirection. Peel that single layer; any remaining
            // Pointer layers belong to the actual return type.
            //
            // Examples (type_spec → peel 1 → return type):
            //   int (*f)(...)           → Pointer(Int) → Int
            //   int *(*f)(...)          → Pointer(Pointer(Int)) → Pointer(Int)
            //   struct Node *(*f)(...) → Pointer(Pointer(Struct)) → Pointer(Struct)
            //
            // For `int (**fpp)(...)` (fptr_inner_ptr_depth 2) the parser puts
            // the extra `*` beneath that layer; it is a pointer to the function
            // pointer, not part of the return type, so peel it too and wrap the
            // function pointer in it. Each layer keeps whether it is itself
            // const (`int (*const *fpp)(...)`).
            let (mut actual_return, fptr_quals) = if let CType::Pointer(inner, quals) = return_ctype {
                (*inner, AccessQuals { pointer_const: quals.pointer_const, ..AccessQuals::NONE })
            } else {
                (return_ctype, AccessQuals::NONE)
            };
            let mut extra_quals = Vec::new();
            for _ in 1..param.fptr_inner_ptr_depth {
                let CType::Pointer(inner, quals) = actual_return else { break };
                extra_quals.push(AccessQuals { pointer_const: quals.pointer_const, ..AccessQuals::NONE });
                actual_return = *inner;
            }

            let param_types: Vec<(CType, Option<String>)> = fptr_params.iter()
                .map(|p| (self.type_spec_to_ctype(&p.type_spec), p.name.clone()))
                .collect();
            let func_type = CType::Function(Box::new(crate::common::types::FunctionType {
                return_type: actual_return,
                params: param_types,
                variadic: param.fptr_variadic,
            }));
            let mut result = CType::Pointer(Box::new(func_type), fptr_quals);
            for quals in extra_quals.into_iter().rev() {
                result = CType::Pointer(Box::new(result), quals);
            }
            return result;
        }

        // Case 2: typedef'd function pointer (e.g., lua_Alloc f)
        // Check if the parameter's type resolves to a typedef that was
        // declared as a function pointer typedef
        if let TypeSpecifier::TypedefName(tname) = &param.type_spec {
            if self.is_typedef_function_pointer(tname) {
                // Build the full function pointer CType from the typedef info
                if let Some(fptr_ctype) = self.build_function_pointer_ctype_from_typedef(tname) {
                    return fptr_ctype;
                }
            }

            // Case 3: bare function typedef (e.g., `typedef int filler_t(void*, void*);`
            // used as parameter `filler_t filler`). Per C11 6.7.6.3p8, a parameter of
            // function type is adjusted to pointer-to-function type.
            if let Some(fti) = self.types.function_typedefs.get(tname).cloned() {
                let return_ctype = self.type_spec_to_ctype(&fti.return_type);
                let param_types: Vec<(CType, Option<String>)> = fti.params.iter()
                    .map(|p| (self.param_ctype(p), p.name.clone()))
                    .collect();
                let func_type = CType::Function(Box::new(crate::common::types::FunctionType {
                    return_type: return_ctype,
                    params: param_types,
                    variadic: fti.variadic,
                }));
                return CType::Pointer(Box::new(func_type), AccessQuals::NONE);
            }
        }

        // Default: use the standard type_spec_to_ctype, then apply parameter adjustments.
        let ctype = self.type_spec_to_ctype(&param.type_spec);
        // C11 6.7.6.3p7: "A declaration of a parameter as 'array of type' shall be
        // adjusted to 'qualified pointer to type'". This handles typedef'd array types
        // like `typedef struct S name[1]` used as function parameters.
        if let CType::Array(elem, _) = ctype {
            let quals = if param.is_volatile { AccessQuals::VOLATILE } else { AccessQuals::NONE };
            return CType::Pointer(elem, quals);
        }
        ctype
    }

    /// Check if a typedef name refers to a function pointer type.
    /// This handles typedefs like `typedef void *(*lua_Alloc)(void *, ...)`.
    fn is_typedef_function_pointer(&self, tname: &str) -> bool {
        // Check if the typedef's resolved type is a Pointer AND the original
        // typedef had a FunctionPointer derived declarator.
        // We track this via function_typedefs which stores function type info
        // for both bare function typedefs and function pointer typedefs.
        //
        // However, function_typedefs only stores bare function typedefs
        // (typedef int func_t(int)), not function pointer typedefs.
        // For function pointer typedefs, we check the resolved typedef: if it's
        // a Pointer type and the original declaration context implies function pointer.
        //
        // Heuristic: if the typedef resolves to Pointer(X) and there's also a
        // function_typedefs entry, it was a function pointer typedef. But this
        // isn't reliable. Instead, track function pointer typedefs explicitly.
        self.types.func_ptr_typedefs.contains(tname)
    }

    /// Build a CType::Pointer(CType::Function(...)) from a function pointer typedef.
    fn build_function_pointer_ctype_from_typedef(&self, tname: &str) -> Option<CType> {
        // Look up the stored function pointer typedef info
        if let Some(fti) = self.types.func_ptr_typedef_info.get(tname) {
            let return_ctype = self.type_spec_to_ctype(&fti.return_type);
            let param_types: Vec<(CType, Option<String>)> = fti.params.iter()
                .map(|p| (self.type_spec_to_ctype(&p.type_spec), p.name.clone()))
                .collect();
            let func_type = CType::Function(Box::new(crate::common::types::FunctionType {
                return_type: return_ctype,
                params: param_types,
                variadic: fti.variadic,
            }));
            // Keep whether the pointer is itself const
            // (`typedef int (*const cfp_t)(int);`), which the typedef's
            // resolved type records.
            let pointer_const = matches!(self.types.typedefs.get(tname),
                Some(CType::Pointer(_, quals)) if quals.pointer_const);
            return Some(CType::Pointer(Box::new(func_type), AccessQuals { pointer_const, ..AccessQuals::NONE }));
        }
        None
    }

    /// Convert a TypeSpecifier to CType (for struct layout computation).
    /// Delegates to the shared `TypeConvertContext::resolve_type_spec_to_ctype` default
    /// method, which handles all 22 primitive types and delegates struct/union/enum/typedef
    /// to lowering-specific trait methods.
    pub(super) fn type_spec_to_ctype(&self, ts: &TypeSpecifier) -> CType {
        use crate::common::type_builder::TypeConvertContext;
        self.resolve_type_spec_to_ctype(ts)
    }

    /// Convert a struct or union TypeSpecifier to CType.
    /// `is_union` selects between struct and union semantics.
    /// `is_packed` indicates __attribute__((packed)).
    /// `pragma_pack` is the #pragma pack(N) alignment, if any.
    #[allow(clippy::too_many_arguments)]
    fn struct_or_union_to_ctype(
        &self,
        name: &Option<String>,
        fields: &Option<Vec<StructFieldDecl>>,
        is_union: bool,
        is_packed: bool,
        pragma_pack: Option<usize>,
        struct_aligned: Option<usize>,
        is_ms_struct: bool,
    ) -> CType {
        let prefix = if is_union { "union" } else { "struct" };
        let wrap = |key: String| -> CType {
            if is_union { CType::Union(key.into()) } else { CType::Struct(key.into()) }
        };
        // __attribute__((packed)) forces alignment 1; #pragma pack(N) caps to N.
        let max_field_align = if is_packed { Some(1) } else { pragma_pack };

        if let Some(fs) = fields {
            // Inline definition with fields: check if register_struct_type already
            // inserted the definitive layout for this named struct/union.
            // If so, skip re-computing and re-inserting (which would corrupt the
            // scope undo-log with a redundant shadow entry).
            // Only skip when the existing layout has fields (not a forward-declaration stub).
            if let Some(tag) = name {
                let cache_key = format!("{}.{}", prefix, tag);
                if let Some(existing) = self.types.borrow_struct_layouts().get(&cache_key) {
                    if !existing.fields.is_empty() {
                        let result = wrap(cache_key.clone());
                        self.types.ctype_cache.borrow_mut().insert(cache_key, result.clone());
                        return result;
                    }
                }
            }
            let struct_fields: Vec<StructField> = fs.iter().map(|f| {
                let bit_width = f.bit_width.as_ref().and_then(|bw| {
                    self.eval_const_expr(bw).and_then(|c| c.to_u32())
                });
                let mut ty = self.struct_field_ctype(f);
                // GCC treats enum bitfields as unsigned: values are zero-extended
                // on load, not sign-extended. Check both direct enum type specs
                // and typedef'd enum types (e.g., typedef enum EFoo EFoo).
                if bit_width.is_some()
                    && self.is_enum_type_spec(&f.type_spec)
                        && ty == CType::Int {
                            ty = CType::UInt;
                        }
                StructField {
                    name: f.name.clone().unwrap_or_default(),
                    ty,
                    bit_width,
                    alignment: f.alignment,
                    is_packed: f.is_packed,
                    is_volatile: f.is_volatile,
                    is_const: self.types.type_spec_base_const(&f.type_spec, f.is_const),
                }
            }).collect();
            let mut layout = if is_union {
                StructLayout::for_union_with_packing(&struct_fields, max_field_align, &*self.types.borrow_struct_layouts())
            } else {
                StructLayout::for_struct_with_options(&struct_fields, is_packed, pragma_pack, is_ms_struct, &*self.types.borrow_struct_layouts())
            };
            // Apply struct-level __attribute__((aligned(N))): sets minimum alignment
            if let Some(a) = struct_aligned {
                if a > layout.align {
                    layout.align = a;
                    let mask = layout.align - 1;
                    layout.size = (layout.size + mask) & !mask;
                }
            }
            let key = if let Some(tag) = name {
                format!("{}.{}", prefix, tag)
            } else {
                let id = self.types.next_anon_struct_id();
                format!("__anon_struct_{}", id)
            };
            self.types.insert_struct_layout_scoped_from_ref(&key, layout);
            self.types.invalidate_ctype_cache_scoped_from_ref(&key);
            let result = wrap(key.clone());
            self.types.ctype_cache.borrow_mut().insert(key, result.clone());
            result
        } else if let Some(tag) = name {
            // If the tag is already an anonymous struct/union key (e.g. from
            // typeof resolution via ctype_to_type_spec), use it directly instead
            // of prepending the struct/union prefix. This avoids creating a
            // mismatched key like "struct.__anon_struct_N" when the real layout
            // is stored at "__anon_struct_N".
            let key = if tag.starts_with("__anon_struct_") || tag.starts_with("__anon_union_") {
                tag.clone()
            } else {
                format!("{}.{}", prefix, tag)
            };
            // Check cache first
            if let Some(cached) = self.types.ctype_cache.borrow().get(&key) {
                return cached.clone();
            }
            // Forward declaration: insert an empty layout if not already present
            if self.types.borrow_struct_layouts().get(&key).is_none() {
                let empty_layout = StructLayout {
                    fields: Vec::new(),
                    size: 0,
                    align: 1,
                    natural_align: 1,
                    is_union,
                    is_transparent_union: false,
                };
                self.types.insert_struct_layout_from_ref(&key, empty_layout);
            }
            let result = wrap(key.clone());
            self.types.ctype_cache.borrow_mut().insert(key, result.clone());
            result
        } else {
            // Anonymous forward declaration (no name, no fields)
            let id = self.types.next_anon_struct_id();
            let key = format!("__anon_struct_{}", id);
            let empty_layout = StructLayout {
                fields: Vec::new(),
                size: 0,
                align: 1,
                natural_align: 1,
                is_union,
                is_transparent_union: false,
            };
            self.types.insert_struct_layout_from_ref(&key, empty_layout);
            wrap(key)
        }
    }

    /// Get the CType for a struct field declaration, accounting for derived declarators.
    /// For simple fields (derived is empty), just converts type_spec.
    /// For complex fields (function pointers, etc.), uses build_full_ctype.
    pub(super) fn struct_field_ctype(&self, f: &StructFieldDecl) -> CType {
        if f.derived.is_empty() {
            self.type_spec_to_ctype(&f.type_spec)
        } else {
            self.build_full_ctype(&f.type_spec, &f.derived)
        }
    }

    /// Build a full CType from a TypeSpecifier and DerivedDeclarator chain.
    /// Delegates to the shared type_builder module for canonical inside-out
    /// declarator application logic.
    pub(super) fn build_full_ctype(&self, type_spec: &TypeSpecifier, derived: &[DerivedDeclarator]) -> CType {
        type_builder::build_full_ctype(self, type_spec, derived)
    }
}

/// Implement TypeConvertContext so shared type_builder functions can call back
/// into the lowerer for type resolution and constant expression evaluation.
///
/// The 4 divergent methods handle lowering-specific behavior:
/// - typedef: also checks function pointer typedefs for richer type info
/// - struct/union: has caching, forward-declaration handling, enum bitfield fixup
/// - enum: returns CType::Int (enums are plain ints at IR level)
/// - typeof: evaluates the expression's actual type
impl type_builder::TypeConvertContext for Lowerer {
    fn resolve_typedef(&self, name: &str) -> CType {
        // Check function pointer typedefs first (they carry richer type info)
        if let Some(fptr_ctype) = self.build_function_pointer_ctype_from_typedef(name) {
            return fptr_ctype;
        }
        // Direct CType lookup from typedef map
        if let Some(ctype) = self.types.typedefs.get(name) {
            return ctype.clone();
        }
        CType::Int // fallback for unresolved typedef
    }

    #[allow(clippy::too_many_arguments)]
    fn resolve_struct_or_union(
        &self,
        name: &Option<String>,
        fields: &Option<Vec<StructFieldDecl>>,
        is_union: bool,
        is_packed: bool,
        pragma_pack: Option<usize>,
        struct_aligned: Option<usize>,
        is_ms_struct: bool,
    ) -> CType {
        self.struct_or_union_to_ctype(name, fields, is_union, is_packed, pragma_pack, struct_aligned, is_ms_struct)
    }

    fn resolve_enum(&self, name: &Option<String>, variants: &Option<Vec<EnumVariant>>, is_packed: bool) -> CType {
        // Check if this is a forward reference to a known packed enum
        let effective_packed = is_packed || name.as_ref()
            .and_then(|n| self.types.packed_enum_types.get(n))
            .is_some();
        if !effective_packed {
            // Non-packed enum: unsigned int (4 bytes) unless some value is
            // negative, then int, as in GCC and Clang; if the values need
            // more than 32 bits, long or unsigned long (GCC extension,
            // matching EnumType::packed_size). With no values known, int.
            // A tag reference uses the values sema recorded for the definition.
            let values: Vec<i64> = if let Some(vars) = variants {
                let mut values = Vec::new();
                let mut next_val: i64 = 0;
                for v in vars {
                    if let Some(ref expr) = v.value {
                        if let Some(val) = self.eval_const_expr(expr) {
                            if let Some(v) = self.const_to_i64(&val) {
                                next_val = v;
                            }
                        }
                    }
                    values.push(next_val);
                    next_val += 1;
                }
                values
            } else {
                name.as_ref()
                    .and_then(|n| self.types.enum_types.get(n))
                    .map(|et| et.variants.iter().map(|(_, v)| *v).collect())
                    .unwrap_or_default()
            };
            let negative = values.iter().any(|v| *v < 0);
            if crate::common::types::enum_needs_64_bits(values.iter().copied()) {
                return if negative { CType::Long } else { CType::ULong };
            }
            return if negative || values.is_empty() { CType::Int } else { CType::UInt };
        }
        // For packed enums, compute the minimum integer type from variant values
        let variant_values: Vec<i64> = if let Some(vars) = variants {
            let mut values = Vec::new();
            let mut next_val: i64 = 0;
            for v in vars {
                if let Some(ref expr) = v.value {
                    if let Some(val) = self.eval_const_expr(expr) {
                        if let Some(v) = self.const_to_i64(&val) {
                            next_val = v;
                        }
                    }
                }
                values.push(next_val);
                next_val += 1;
            }
            values
        } else if let Some(n) = name {
            // Forward reference: look up stored packed enum info
            if let Some(et) = self.types.packed_enum_types.get(n) {
                et.variants.iter().map(|(_, v)| *v).collect()
            } else {
                return CType::Char; // packed enum with no known variants, default 1 byte
            }
        } else {
            return CType::Char; // anonymous packed enum with no body
        };

        if variant_values.is_empty() {
            return CType::Char;
        }
        let min_val = *variant_values.iter().min().unwrap();
        let max_val = *variant_values.iter().max().unwrap();
        if min_val >= 0 {
            if max_val <= 0xFF { CType::UChar }
            else if max_val <= 0xFFFF { CType::UShort }
            else { CType::UInt }
        } else if min_val >= -128 && max_val <= 127 { CType::signed_byte() }
        else if min_val >= -32768 && max_val <= 32767 { CType::Short }
        else { CType::Int }
    }

    fn resolve_typeof_expr(&self, expr: &Expr) -> CType {
        // For _Generic selections inside typeof(), resolve directly to avoid
        // stale cached None results from get_expr_ctype's memoization cache.
        // The cache can hold None when the same _Generic AST node was
        // first evaluated before local variable types were fully available
        // (e.g., during earlier type resolution passes). By calling
        // resolve_generic_selection_ctype directly we bypass the cache.
        if let Expr::GenericSelection(controlling, associations, _) = expr {
            if let Some(ctype) = self.resolve_generic_selection_ctype(controlling, associations) {
                return ctype;
            }
        }
        self.qualified_expr_ctype(expr).unwrap_or(CType::Int)
    }

    fn eval_const_expr_as_usize(&self, expr: &Expr) -> Option<usize> {
        self.expr_as_array_size(expr).and_then(|n| {
            if n < 0 {
                None // Negative array sizes are rejected by sema
            } else {
                Some(n as usize)
            }
        })
    }
}
