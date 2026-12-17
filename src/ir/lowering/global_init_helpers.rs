//! Shared helper functions for initialization code.
//!
//! This module extracts common patterns that were duplicated across
//! `global_init.rs`, `global_init_bytes.rs`, `global_init_compound.rs`, and `stmt.rs`.
//! These include designator inspection, field resolution, anonymous member
//! drilling, and init item classification utilities.

use crate::frontend::parser::ast::{
    Designator,
    Expr,
    Initializer,
    InitializerItem,
};
use crate::common::source::Span;
use crate::common::types::{CType, StructFieldLayout, StructLayout, StructLayoutProvider, RcLayout};
use crate::common::fx_hash::FxHashMap;

/// Extract the field name from the first designator of an initializer item.
/// Returns `None` if the item has no designators or the first is not a Field.
pub(super) fn first_field_designator(item: &InitializerItem) -> Option<&str> {
    match item.designators.first() {
        Some(Designator::Field(ref name)) => Some(name.as_str()),
        _ => None,
    }
}

/// Check if an initializer item has a nested field designator
/// (i.e., has 2+ designators with the first being a Field).
/// Used to detect patterns like `.field.subfield = val`.
pub(super) fn has_nested_field_designator(item: &InitializerItem) -> bool {
    item.designators.len() > 1
        && matches!(item.designators.first(), Some(Designator::Field(_)))
}

/// Check if a field is an anonymous struct/union member being targeted by a
/// field designator. This detects the case where a designator like `.x` resolves
/// to an anonymous member (empty name) that is itself a struct/union.
pub(super) fn is_anon_member_designator(
    desig_name: Option<&str>,
    field_name: &str,
    field_ty: &CType,
) -> bool {
    desig_name.is_some()
        && field_name.is_empty()
        && matches!(field_ty, CType::Struct(_) | CType::Union(_))
}

/// Check if any initializer items use the `[N].field` designator pattern
/// (e.g., `[0].name = "hello", [0].value = 42`).
pub(super) fn has_array_field_designators(items: &[InitializerItem]) -> bool {
    items.iter().any(|item| {
        item.designators.len() >= 2
            && matches!(item.designators[0], Designator::Index(_))
            && matches!(item.designators[1], Designator::Field(_))
    })
}

/// The expression of a scalar initializer, braced or not: e or { e }.
pub(super) fn scalar_init_expr(init: &Initializer) -> Option<&Expr> {
    match init {
        Initializer::Expr(expr) => Some(expr),
        Initializer::List(items) => match items.first().map(|item| &item.init) {
            Some(Initializer::Expr(expr)) => Some(expr),
            _ => None,
        },
    }
}

/// Check if an expression contains a string literal anywhere,
/// including through binary operations and casts (e.g., `"str" + N`).
pub(super) fn expr_contains_string_literal(expr: &Expr) -> bool {
    match expr {
        Expr::StringLiteral(_, _) | Expr::WideStringLiteral(_, _)
        | Expr::Char16StringLiteral(_, _) => true,
        Expr::BinaryOp(_, lhs, rhs, _) => {
            expr_contains_string_literal(lhs) || expr_contains_string_literal(rhs)
        }
        // &"str"[n] and &*"str" are addresses into the literal.
        Expr::Cast(_, inner, _) => expr_contains_string_literal(inner),
        Expr::AddressOf(inner, _) => match inner.as_ref() {
            Expr::ArraySubscript(base, index, _) => expr_contains_string_literal(base) || expr_contains_string_literal(index),
            Expr::Deref(ptr, _) => expr_contains_string_literal(ptr),
            _ => false,
        },
        _ => false,
    }
}

/// Check if an initializer item contains a string literal anywhere
/// (including nested lists).
pub(super) fn init_contains_string_literal(item: &InitializerItem) -> bool {
    match &item.init {
        Initializer::Expr(expr) => expr_contains_string_literal(expr),
        Initializer::List(sub_items) => {
            sub_items.iter().any(init_contains_string_literal)
        }
    }
}

/// Check if an initializer item contains an address expression or string literal.
/// Used when `is_multidim_char_array` is true to suppress treating string
/// literals as address expressions for multi-dim char arrays.
/// `enum_constants` is used to distinguish enum constant identifiers (which are
/// compile-time integer values) from variable/function identifiers (which are addresses).
pub(super) fn init_contains_addr_expr(
    item: &InitializerItem,
    is_multidim_char_array: bool,
    enum_constants: &FxHashMap<String, i64>,
) -> bool {
    match &item.init {
        Initializer::Expr(expr) => {
            if matches!(expr, Expr::StringLiteral(..) | Expr::WideStringLiteral(..) | Expr::Char16StringLiteral(..)) {
                !is_multidim_char_array
            } else {
                expr_might_be_addr(expr, enum_constants)
            }
        }
        Initializer::List(sub_items) => {
            sub_items.iter().any(|sub| init_contains_addr_expr(sub, is_multidim_char_array, enum_constants))
        }
    }
}

/// Check if an expression might produce an address that requires a relocation.
/// This is used to determine whether a global initializer needs the Compound path.
/// Conservative: false positives are safe (just use the slower Compound path).
/// `enum_constants` is used to exclude known enum constant identifiers, which are
/// compile-time integer values and not addresses.
fn expr_might_be_addr(expr: &Expr, enum_constants: &FxHashMap<String, i64>) -> bool {
    match expr {
        Expr::AddressOf(_, _) => true,
        Expr::LabelAddr(_, _) => true,
        // String literals produce addresses (pointers to .rodata entries), so they
        // require relocations in global initializers (e.g., "foo" + 1 in a static array).
        Expr::StringLiteral(_, _)
        | Expr::WideStringLiteral(_, _)
        | Expr::Char16StringLiteral(_, _) => true,
        // Identifiers that are enum constants are compile-time integer values, not addresses.
        // Only treat non-enum identifiers as potential addresses (array/function names).
        Expr::Identifier(name, _) => !enum_constants.contains_key(name),
        // Member access might be array-to-pointer decay (e.g., s.arr where arr is an array field)
        Expr::MemberAccess(_, _, _) => true,
        // Cast of an address expression
        // *f of a function designator is the function
        Expr::Cast(_, inner, _) | Expr::Deref(inner, _) => expr_might_be_addr(inner, enum_constants),
        // Binary ops on addresses (e.g., &x + offset, arr + n)
        Expr::BinaryOp(_, lhs, rhs, _) => expr_might_be_addr(lhs, enum_constants) || expr_might_be_addr(rhs, enum_constants),
        // Compound literals may contain addresses
        Expr::CompoundLiteral(_, _, _, _) => true,
        _ => false,
    }
}

/// Check if a CType contains pointer elements (directly or through arrays/structs),
/// counting pointer-sized integers, which can hold an address constant.
pub(super) fn type_has_pointer_elements(ty: &CType, ctx: &dyn StructLayoutProvider) -> bool {
    match ty {
        CType::Pointer(_, _) | CType::Function(_) => true,
        t if t.is_address_sized_integer() => true,
        CType::Array(inner, _) => type_has_pointer_elements(inner, ctx),
        CType::Struct(key) | CType::Union(key) => {
            if let Some(layout) = ctx.get_struct_layout(key) {
                layout.fields.iter().any(|f| type_has_pointer_elements(&f.ty, ctx))
            } else {
                false
            }
        }
        _ => false,
    }
}

/// Count the number of flat scalar initializer values needed to fully initialize
/// one instance of the given type. For scalars and pointers, this is 1. For arrays,
/// it's the array size times the count per element. For structs/unions, it's the
/// sum of counts across all fields (union: max of any field, but for flat init we
/// use the first/largest).
///
/// This is used to determine how many flat init items to consume when filling an
/// array-of-structs field without braces.
pub(super) fn count_flat_init_scalars(ty: &CType, ctx: &dyn StructLayoutProvider) -> usize {
    match ty {
        CType::Array(inner, Some(size)) => {
            size * count_flat_init_scalars(inner, ctx)
        }
        CType::Struct(key) | CType::Union(key) => {
            if let Some(layout) = ctx.get_struct_layout(key) {
                if layout.is_union {
                    // For unions, flat init fills the first field
                    if let Some(first) = layout.fields.first() {
                        count_flat_init_scalars(&first.ty, ctx)
                    } else {
                        1
                    }
                } else {
                    layout.fields.iter()
                        .filter(|f| f.bit_width != Some(0)) // skip zero-width bitfields
                        .map(|f| count_flat_init_scalars(&f.ty, ctx))
                        .sum::<usize>()
                        .max(1) // at least 1 for empty structs
                }
            } else {
                1
            }
        }
        _ => 1, // scalar, pointer, enum, etc.
    }
}

/// Append `count` zero bytes as `GlobalInit::Scalar(IrConst::I8(0))` to `elements`.
/// Used throughout global initialization for padding and zero-fill.
pub(super) fn push_zero_bytes(elements: &mut Vec<crate::ir::reexports::GlobalInit>, count: usize) {
    for _ in 0..count {
        elements.push(crate::ir::reexports::GlobalInit::Scalar(crate::ir::reexports::IrConst::I8(0)));
    }
}

/// A value stored to a _Bool converts to 0 or 1 (C11 6.3.1.2): a 1-bit
/// _Bool bit-field initialized with 32768 holds 1, not its low bit.
pub(super) fn bool_normalized(ty: &crate::common::types::CType, val: crate::ir::reexports::IrConst) -> crate::ir::reexports::IrConst {
    if *ty == crate::common::types::CType::Bool { val.bool_normalize() } else { val }
}

/// Convert a byte buffer to GlobalInit elements by pushing each byte as I8.
/// This is the standard bytes-to-compound conversion used throughout the
/// compound initialization path when a sub-structure has no address fields.
pub(super) fn push_bytes_as_elements(elements: &mut Vec<crate::ir::reexports::GlobalInit>, bytes: &[u8]) {
    for &b in bytes {
        elements.push(crate::ir::reexports::GlobalInit::Scalar(crate::ir::reexports::IrConst::I8(b as i8)));
    }
}

/// Convert a byte buffer to GlobalInit elements for a string literal in a char array.
/// Pushes each character as I8, followed by padding zeros up to `field_size`.
/// Characters are mapped via `char as u8` (the internal string representation uses
/// chars in U+0000..U+00FF to represent raw byte values from C string literals).
pub(super) fn push_string_as_elements(elements: &mut Vec<crate::ir::reexports::GlobalInit>, s: &str, field_size: usize) {
    let s_chars: Vec<u8> = s.chars().map(|c| c as u8).collect();
    for (i, &b) in s_chars.iter().enumerate() {
        if i >= field_size { break; }
        elements.push(crate::ir::reexports::GlobalInit::Scalar(crate::ir::reexports::IrConst::I8(b as i8)));
    }
    // null terminator + remaining zero fill
    for _ in s_chars.len()..field_size {
        elements.push(crate::ir::reexports::GlobalInit::Scalar(crate::ir::reexports::IrConst::I8(0)));
    }
}

/// Result of resolving an anonymous member for struct initialization.
/// Contains the sub-layout, the byte offset of the anonymous member, and
/// a synthetic initializer item that re-targets the inner field.
pub(super) struct AnonMemberResolution {
    pub sub_layout: RcLayout,
    pub anon_offset: usize,
    pub sub_item: InitializerItem,
}

/// Resolve an anonymous member during struct initialization.
///
/// When a designator like `.x` targets a field inside an anonymous struct/union
/// member, this function looks up the sub-layout and creates a synthetic
/// initializer item that re-targets the inner field name.
///
/// `extra_designators` contains any remaining designators from the original item
/// beyond the first one (e.g., for `.base.cra_name`, extra_designators would be
/// `[Field("cra_name")]`). These are appended to preserve nested designator chains.
///
/// Returns `None` if the anonymous field's type is not a struct/union or
/// if the layout cannot be found.
pub(super) fn resolve_anonymous_member(
    layout: &StructLayout,
    anon_field_idx: usize,
    inner_name: &str,
    init: &Initializer,
    extra_designators: &[Designator],
    layouts: &crate::common::fx_hash::FxHashMap<String, RcLayout>,
) -> Option<AnonMemberResolution> {
    let anon_field = &layout.fields[anon_field_idx];
    let anon_offset = anon_field.offset;
    let key = match &anon_field.ty {
        CType::Struct(key) | CType::Union(key) => key,
        _ => return None,
    };
    let sub_layout = layouts.get(key.as_ref())?.clone(); // Rc::clone, not deep clone
    let mut synth_desigs = vec![Designator::Field(inner_name.to_string())];
    synth_desigs.extend(extra_designators.iter().cloned());
    let sub_item = InitializerItem {
        designators: synth_desigs,
        init: init.clone(),
    };
    Some(AnonMemberResolution {
        sub_layout,
        anon_offset,
        sub_item,
    })
}

// =============================================================================
// Explicit designator chains
// =============================================================================
//
// C11 6.7.9p17: after a designator the "current object" is the subobject
// that follows the designated one, so in
//
//     struct S { struct { int a, b; } x[3]; };
//     struct S g[] = { [1].x[0].b = 5, 6, 7 };
//
// 6 and 7 initialize g[1].x[1].a and g[1].x[1].b. The initializer lowering
// handles an item whose position is spelled out by its own designators, but
// not an undesignated item that continues from inside a nested chain. The
// functions below walk an initializer list against the type it initializes,
// tracking the current object, and rewrite such a list so that every item
// carries the full chain of the object it initializes:
//
//     { [1].x[0].b = 5, [1].x[1].a = 6, [1].x[1].b = 7 }
//
// The rewritten list goes to the unchanged lowering and to the code that
// infers the length of an unsized array. A list without the pattern is left
// alone (`explicit_designator_chains` returns None).

/// What the walk needs from the compiler stage that uses it (sema or the
/// lowerer).
pub(crate) trait InitChainCtx {
    /// The layout of the struct or union with this key.
    fn record_layout(&self, key: &str) -> Option<RcLayout>;
    /// The value of an array designator's index expression.
    fn designator_index(&self, expr: &Expr) -> Option<usize>;
    /// The size of the struct or union value `expr` evaluates to, if it is
    /// one: such an expression initializes a whole struct, not its first
    /// member.
    fn record_value_size(&self, expr: &Expr) -> Option<usize>;
}

/// The object an initializer list initializes: a type, or what a caller
/// knows in place of one (a struct layout, an array of them).
#[derive(Clone)]
pub(crate) enum InitObject {
    Type(CType),
    Record(RcLayout),
    Array(Box<InitObject>, Option<usize>),
}

enum InitShape {
    Leaf,
    Array(InitObject, Option<usize>),
    Record(RcLayout),
    /// A vector, a complex number, or a struct with no known layout: the
    /// walk gives up and the list is left as written.
    Unsupported,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum InitSel {
    Index(usize),
    Field(usize),
}

/// One step from an aggregate to a subobject. `name` is the field's name,
/// empty for an array element and for an anonymous struct or union member.
#[derive(Clone)]
struct InitStep {
    sel: InitSel,
    name: String,
    obj: InitObject,
}

fn init_shape(ctx: &dyn InitChainCtx, obj: &InitObject) -> InitShape {
    match obj {
        InitObject::Record(layout) => InitShape::Record(layout.clone()),
        InitObject::Array(elem, n) => InitShape::Array((**elem).clone(), *n),
        InitObject::Type(CType::Array(elem, n)) => InitShape::Array(InitObject::Type((**elem).clone()), *n),
        InitObject::Type(CType::Struct(key) | CType::Union(key)) => match ctx.record_layout(key) {
            Some(layout) => InitShape::Record(layout),
            None => InitShape::Unsupported,
        },
        InitObject::Type(
            CType::Vector(..) | CType::ComplexFloat | CType::ComplexDouble | CType::ComplexLongDouble
            | CType::Function(_) | CType::Void,
        ) => InitShape::Unsupported,
        InitObject::Type(_) => InitShape::Leaf,
    }
}

/// Whether an undesignated initializer can land on this field: not an
/// unnamed bit-field, and not a flexible array member.
fn is_positional_field(field: &StructFieldLayout) -> bool {
    !(field.name.is_empty() && field.bit_width.is_some()) && !matches!(field.ty, CType::Array(_, None))
}

fn init_field_step(layout: &StructLayout, idx: usize) -> InitStep {
    let field = &layout.fields[idx];
    InitStep { sel: InitSel::Field(idx), name: field.name.clone(), obj: InitObject::Type(field.ty.clone()) }
}

/// The step to an aggregate's first subobject.
fn first_init_step(shape: &InitShape) -> Option<InitStep> {
    match shape {
        InitShape::Array(_, Some(0)) => None,
        InitShape::Array(elem, _) => Some(InitStep { sel: InitSel::Index(0), name: String::new(), obj: elem.clone() }),
        InitShape::Record(layout) => {
            let idx = layout.fields.iter().position(is_positional_field)?;
            Some(init_field_step(layout, idx))
        }
        _ => None,
    }
}

/// The path of the subobject after the one at `path`: the next element or
/// member of the innermost aggregate that has one left. None when the
/// initialized object is used up.
fn next_init_object(ctx: &dyn InitChainCtx, root: &InitObject, mut path: Vec<InitStep>) -> Option<Vec<InitStep>> {
    while let Some(last) = path.pop() {
        let parent = init_shape(ctx, path.last().map_or(root, |step| &step.obj));
        match (parent, last.sel) {
            (InitShape::Array(elem, n), InitSel::Index(i)) => {
                let has_next = match n {
                    Some(n) => i + 1 < n,
                    None => true,
                };
                if has_next {
                    path.push(InitStep { sel: InitSel::Index(i + 1), name: String::new(), obj: elem });
                    return Some(path);
                }
            }
            (InitShape::Record(layout), InitSel::Field(idx)) => {
                if !layout.is_union {
                    let next = (idx + 1..layout.fields.len()).find(|&j| is_positional_field(&layout.fields[j]));
                    if let Some(next) = next {
                        path.push(init_field_step(&layout, next));
                        return Some(path);
                    }
                }
            }
            _ => return None,
        }
    }
    None
}

/// Append the step(s) to the field `name` of `layout`, going through
/// anonymous struct and union members when it is not a direct member.
fn push_named_field(ctx: &dyn InitChainCtx, layout: &StructLayout, name: &str, path: &mut Vec<InitStep>, depth: usize) -> bool {
    if let Some(idx) = layout.fields.iter().position(|f| !f.name.is_empty() && f.name == name) {
        path.push(init_field_step(layout, idx));
        return true;
    }
    if depth > 16 {
        return false;
    }
    for (idx, field) in layout.fields.iter().enumerate() {
        if !field.name.is_empty() || field.bit_width.is_some() {
            continue;
        }
        let inner = match &field.ty {
            CType::Struct(key) | CType::Union(key) => ctx.record_layout(key),
            _ => None,
        };
        let Some(inner) = inner else { continue };
        path.push(init_field_step(layout, idx));
        if push_named_field(ctx, &inner, name, path, depth + 1) {
            return true;
        }
        path.pop();
    }
    false
}

/// The path a designator list names, from `root`. None for a range
/// designator, an index that is not constant or out of bounds, or a
/// designator that does not fit the type.
fn resolve_init_designators(ctx: &dyn InitChainCtx, root: &InitObject, designators: &[Designator]) -> Option<Vec<InitStep>> {
    let mut path: Vec<InitStep> = Vec::with_capacity(designators.len());
    for designator in designators {
        let shape = init_shape(ctx, path.last().map_or(root, |step| &step.obj));
        match (designator, shape) {
            (Designator::Index(expr), InitShape::Array(elem, n)) => {
                let i = ctx.designator_index(expr)?;
                if n.is_some_and(|n| i >= n) {
                    return None;
                }
                path.push(InitStep { sel: InitSel::Index(i), name: String::new(), obj: elem });
            }
            (Designator::Field(name), InitShape::Record(layout)) => {
                if !push_named_field(ctx, &layout, name, &mut path, 0) {
                    return None;
                }
            }
            _ => return None,
        }
    }
    if path.is_empty() { None } else { Some(path) }
}

/// The designators that spell a path. Anonymous members are left out: a
/// field designator finds its way through them.
fn init_chain_designators(path: &[InitStep]) -> Vec<Designator> {
    path.iter()
        .filter_map(|step| match step.sel {
            InitSel::Index(i) => Some(Designator::Index(Expr::IntLiteral(i as i64, Span::dummy()))),
            InitSel::Field(_) if step.name.is_empty() => None,
            InitSel::Field(_) => Some(Designator::Field(step.name.clone())),
        })
        .collect()
}

fn is_string_literal_expr(expr: &Expr) -> bool {
    matches!(expr, Expr::StringLiteral(..) | Expr::WideStringLiteral(..) | Expr::Char16StringLiteral(..))
}

/// Whether `expr` initializes the whole aggregate of this shape, rather than
/// its first member by brace elision: a string for an array of integers, a
/// struct value for a struct of its size.
fn expr_fills_init_shape(ctx: &dyn InitChainCtx, expr: &Expr, shape: &InitShape) -> bool {
    match shape {
        InitShape::Array(InitObject::Type(elem), _) => elem.is_integer() && is_string_literal_expr(expr),
        InitShape::Record(layout) => ctx.record_value_size(expr) == Some(layout.size),
        _ => false,
    }
}

/// `{ "abc" }` for an array of integers: a string in braces, not a list of
/// elements.
fn is_braced_string_for(shape: &InitShape, sub: &[InitializerItem]) -> bool {
    match (shape, sub) {
        (InitShape::Array(InitObject::Type(elem), _), [only]) => {
            elem.is_integer()
                && only.designators.is_empty()
                && matches!(&only.init, Initializer::Expr(expr) if is_string_literal_expr(expr))
        }
        _ => false,
    }
}

/// Whether, somewhere in the list, an undesignated item follows a designated
/// one. Only such a list can need `explicit_designator_chains`; this scan
/// allocates nothing, so large tables pay nothing for the check.
pub(crate) fn init_list_needs_chain_walk(items: &[InitializerItem]) -> bool {
    let mut designated = false;
    for item in items {
        if item.designators.is_empty() {
            if designated {
                return true;
            }
        } else {
            designated = true;
        }
        if let Initializer::List(sub) = &item.init {
            if init_list_needs_chain_walk(sub) {
                return true;
            }
        }
    }
    false
}

/// Global-initializer variant of `init_list_needs_chain_walk`: also triggers
/// when a deep designator (`len >= 2`) initializes a braced list (e.g.
/// `[1].x[1] = { 8, 9 }`), which the legacy global struct-array path drops
/// the inner index on.
pub(crate) fn init_list_needs_global_chain_walk(items: &[InitializerItem]) -> bool {
    let mut designated = false;
    for item in items {
        if item.designators.is_empty() {
            if designated {
                return true;
            }
        } else {
            if item.designators.len() >= 2 && matches!(item.init, Initializer::List(_)) {
                return true;
            }
            designated = true;
        }
        if let Initializer::List(sub) = &item.init {
            if init_list_needs_global_chain_walk(sub) {
                return true;
            }
        }
    }
    false
}

/// Rewrite an initializer list for `root` so that items which continue
/// after a nested designator carry explicit designator chains (see the
/// section comment). Returns None when the list has no such item, here or in
/// a nested list, or when the walk meets something it does not model (a
/// range designator, a vector or complex member, more initializers than the
/// object has room for): the caller then uses the list as written.
pub(crate) fn explicit_designator_chains(
    ctx: &dyn InitChainCtx,
    items: &[InitializerItem],
    root: &InitObject,
) -> Option<Vec<InitializerItem>> {
    if !init_list_needs_chain_walk(items) {
        return None;
    }
    walk_init_list(ctx, items, root, false, false).map(|v| v.into_iter().map(|(_, it)| it).collect())
}

/// Global-initializer variant: also flattens deep-designated braced sublists
/// and drops earlier constant-init items overridden by a later braced list
/// (preserving C11 6.7.9p19 zero-reset on re-initialized subobjects/unions).
pub(crate) fn explicit_global_designator_chains(
    ctx: &dyn InitChainCtx,
    items: &[InitializerItem],
    root: &InitObject,
) -> Option<Vec<InitializerItem>> {
    if !init_list_needs_global_chain_walk(items) {
        return None;
    }
    walk_init_list(ctx, items, root, false, true).map(|v| v.into_iter().map(|(_, it)| it).collect())
}

/// Whether `earlier` initializes a subobject inside `target` (or another
/// member of a union shared on the path to `target`), so a later braced
/// initializer for `target` overrides and resets `earlier` per C11 6.7.9p19.
fn path_overridden_by(ctx: &dyn InitChainCtx, root: &InitObject, earlier: &[InitStep], target: &[InitStep]) -> bool {
    let mut parent_obj = root;
    for (idx, t_step) in target.iter().enumerate() {
        let Some(e_step) = earlier.get(idx) else {
            return false;
        };
        if e_step.sel != t_step.sel {
            // Different member of the same union: initializing a new union
            // member overrides all earlier initializers of that union.
            return matches!(init_shape(ctx, parent_obj), InitShape::Record(ref l) if l.is_union);
        }
        parent_obj = &t_step.obj;
    }
    true
}

/// The walk behind `explicit_designator_chains`.
///
/// With `flat` unset the result is: the fully explicit list, if an
/// undesignated item follows a designator that reached two or more levels
/// deep; otherwise the list as written with nested lists replaced by their
/// own rewrites, if any changed; otherwise None.
///
/// With `flat` set the result is always the explicit list, with nested lists
/// of aggregates dissolved into their items. That is how a braced item deep
/// in a chain (`[1].x[1] = { 8, 9 }`) is written out, as
/// `[1].x[1].a = 8, [1].x[1].b = 9`.
fn walk_init_list(
    ctx: &dyn InitChainCtx,
    items: &[InitializerItem],
    root: &InitObject,
    flat: bool,
    global_mode: bool,
) -> Option<Vec<(Vec<InitStep>, InitializerItem)>> {
    struct Plan {
        path: Vec<InitStep>,
        /// The item's own designators already name `path`.
        keep_designators: bool,
        /// The item is a braced list for an aggregate (not a braced string).
        is_nested_list: bool,
        /// The item is a scalar in braces, `{ e }`.
        is_braced_scalar: bool,
        /// That list's rewrite, when it has one.
        nested: Option<Vec<InitializerItem>>,
    }

    let mut cursor = first_init_step(&init_shape(ctx, root)).map(|step| vec![step]);
    let mut plans: Vec<Plan> = Vec::with_capacity(items.len());
    let mut explicit = flat;
    let mut nested_changed = false;
    let mut after_deep_designator = false;

    for item in items {
        let designated = !item.designators.is_empty();
        let mut path = if designated {
            let path = resolve_init_designators(ctx, root, &item.designators)?;
            after_deep_designator = path.len() >= 2;
            if global_mode && path.len() >= 2 && matches!(item.init, Initializer::List(_)) {
                explicit = true;
            }
            path
        } else {
            explicit |= after_deep_designator;
            cursor.take()?
        };
        let resolved_len = path.len();
        let mut is_nested_list = false;
        let mut is_braced_scalar = false;
        let mut nested = None;
        match &item.init {
            Initializer::List(sub) => {
                let obj = &path[resolved_len - 1].obj;
                let shape = init_shape(ctx, obj);
                match shape {
                    InitShape::Unsupported => return None,
                    InitShape::Leaf => {
                        is_braced_scalar = matches!(
                            sub.as_slice(),
                            [only] if only.designators.is_empty() && matches!(only.init, Initializer::Expr(_))
                        );
                    }
                    _ if is_braced_string_for(&shape, sub) => {}
                    _ => {
                        is_nested_list = true;
                        if !flat {
                            nested = walk_init_list(ctx, sub, obj, false, global_mode)
                                .map(|v| v.into_iter().map(|(_, it)| it).collect());
                            nested_changed |= nested.is_some();
                        }
                    }
                }
            }
            Initializer::Expr(expr) => loop {
                // Brace elision: an expression for an aggregate initializes
                // its first scalar, unless it is a value for the whole of it.
                let shape = init_shape(ctx, &path[path.len() - 1].obj);
                match shape {
                    InitShape::Leaf => break,
                    InitShape::Unsupported => return None,
                    _ => {
                        if expr_fills_init_shape(ctx, expr, &shape) {
                            break;
                        }
                        path.push(first_init_step(&shape)?);
                    }
                }
            },
        }
        let keep_designators = designated && path.len() == resolved_len;
        cursor = next_init_object(ctx, root, path.clone());
        plans.push(Plan { path, keep_designators, is_nested_list, is_braced_scalar, nested });
    }

    if !explicit {
        if !nested_changed {
            return None;
        }
        return Some(
            items.iter().zip(plans)
                .map(|(item, plan)| {
                    let it = InitializerItem {
                        designators: item.designators.clone(),
                        init: plan.nested.map_or_else(|| item.init.clone(), Initializer::List),
                    };
                    (plan.path, it)
                })
                .collect(),
        );
    }

    let mut out: Vec<(Vec<InitStep>, InitializerItem)> = Vec::with_capacity(items.len());
    for (item, plan) in items.iter().zip(plans) {
        let last = &plan.path[plan.path.len() - 1];
        let designators = if plan.keep_designators {
            item.designators.clone()
        } else {
            // No designator can name an anonymous member itself.
            if matches!(last.sel, InitSel::Field(_)) && last.name.is_empty() {
                return None;
            }
            init_chain_designators(&plan.path)
        };
        match &item.init {
            Initializer::List(sub) if plan.is_nested_list => {
                if flat || global_mode || plan.path.len() >= 2 {
                    match walk_init_list(ctx, sub, &last.obj, true, global_mode) {
                        Some(leaves) => {
                            if global_mode {
                                // C11 6.7.9p19: a later braced initializer for a
                                // subobject (or union member) replaces and zero-resets
                                // any earlier initializers for that subobject/union.
                                out.retain(|(prev_path, _)| !path_overridden_by(ctx, root, prev_path, &plan.path));
                            }
                            for (leaf_path, leaf) in leaves {
                                let mut full_path = plan.path.clone();
                                full_path.extend(leaf_path);
                                let mut chain = designators.clone();
                                chain.extend(leaf.designators);
                                out.push((full_path, InitializerItem { designators: chain, init: leaf.init }));
                            }
                            continue;
                        }
                        None if flat => return None,
                        None => {}
                    }
                }
                let init = plan.nested.map_or_else(|| item.init.clone(), Initializer::List);
                out.push((plan.path, InitializerItem { designators, init }));
            }
            // Braces around a scalar are dropped whenever the list is rewritten:
            // `[1].x[0].b = 5`, not `[1].x[0].b = { 5 }`.
            Initializer::List(sub) if plan.is_braced_scalar => {
                out.push((plan.path, InitializerItem { designators, init: sub[0].init.clone() }));
            }
            _ => out.push((plan.path, InitializerItem { designators, init: item.init.clone() })),
        }
    }
    Some(out)
}
