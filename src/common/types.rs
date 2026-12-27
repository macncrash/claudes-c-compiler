use std::rc::Rc;
use std::cell::Cell;

use crate::common::fx_hash::FxHashMap;

// ── Target data model thread-local ───────────────────────────────────────────
//
// The pointer/long size depends on the target architecture (8 for LP64, 4 for ILP32).
// We use a thread-local because CType::size_ctx() and IrType::size() are called from
// many places that don't have access to a Target parameter. The driver sets this at
// the start of compilation based on the selected target.

thread_local! {
    static TARGET_PTR_SIZE: Cell<usize> = const { Cell::new(8) }; // default: LP64
    /// Whether long double is IEEE binary128 (f128). True for AArch64/RISC-V,
    /// false for x86/i686 where long double is x87 80-bit.
    static TARGET_LONG_DOUBLE_IS_F128: Cell<bool> = const { Cell::new(false) };
    /// Whether the target OS is Darwin (macOS). Selects the Apple arm64 ABI
    /// (long double == double, char* va_list, variadic args on the stack) and
    /// Mach-O assembly syntax.
    static TARGET_IS_DARWIN: Cell<bool> = const { Cell::new(false) };
    /// Whether plain `char` is unsigned: by default on AArch64 Linux (AAPCS64),
    /// or as -funsigned-char / -fsigned-char say.
    static TARGET_CHAR_IS_UNSIGNED: Cell<bool> = const { Cell::new(false) };
    /// Whether unnamed and zero-width bit-fields align the struct or union
    /// they are in, as AAPCS64 has it (AArch64 Linux, not Darwin).
    static TARGET_UNNAMED_BITFIELDS_ALIGN: Cell<bool> = const { Cell::new(false) };
    /// Whether this is a Linux kernel build, with its small stacks.
    static BUILDING_KERNEL: Cell<bool> = const { Cell::new(false) };
}

/// Set whether this is a kernel build (-D__KERNEL__ or -mcmodel=kernel).
pub fn set_building_kernel(kernel: bool) {
    BUILDING_KERNEL.with(|c| c.set(kernel));
}

pub fn building_kernel() -> bool {
    BUILDING_KERNEL.with(|c| c.get())
}

/// Set whether the target OS is Darwin (Apple arm64 ABI, Mach-O output).
pub fn set_target_is_darwin(is_darwin: bool) {
    TARGET_IS_DARWIN.with(|c| c.set(is_darwin));
}

/// Whether the target OS is Darwin (Apple arm64 ABI, Mach-O output).
pub fn target_is_darwin() -> bool {
    TARGET_IS_DARWIN.with(|c| c.get())
}

/// The value of an unprefixed one-character constant whose byte is `byte`:
/// it has type int but the value a plain `char` of that byte converts to,
/// so '\xEF' is -17 where char is signed and 239 where it is not.
pub fn char_constant_value(byte: u8) -> i32 {
    if target_char_is_unsigned() { byte as i32 } else { byte as i8 as i32 }
}

/// Set whether plain `char` is unsigned.
pub fn set_target_char_is_unsigned(is_unsigned: bool) {
    TARGET_CHAR_IS_UNSIGNED.with(|c| c.set(is_unsigned));
}

/// Whether plain `char` is unsigned. It stays a type of its own either way
/// (for `_Generic`, `__builtin_types_compatible_p`, diagnostics).
pub fn target_char_is_unsigned() -> bool {
    TARGET_CHAR_IS_UNSIGNED.with(|c| c.get())
}

/// Set whether unnamed and zero-width bit-fields align their struct or union.
pub fn set_target_unnamed_bitfields_align(align: bool) {
    TARGET_UNNAMED_BITFIELDS_ALIGN.with(|c| c.set(align));
}

/// Whether unnamed and zero-width bit-fields align their struct or union
/// (AAPCS64, but not Apple's variant of it).
pub fn target_unnamed_bitfields_align() -> bool {
    TARGET_UNNAMED_BITFIELDS_ALIGN.with(|c| c.get())
}

/// Whether `wchar_t` is `unsigned int` (Linux AArch64 AAPCS64) rather than `int`.
pub fn target_wchar_is_unsigned() -> bool {
    target_unnamed_bitfields_align()
}

/// Set the target pointer size for the current thread (4 for i686/ILP32, 8 for LP64).
/// Must be called before any type size queries.
pub fn set_target_ptr_size(size: usize) {
    TARGET_PTR_SIZE.with(|c| c.set(size));
}

/// Get the target pointer size for the current thread.
pub fn target_ptr_size() -> usize {
    TARGET_PTR_SIZE.with(|c| c.get())
}

/// Whether the current target is 32-bit (ILP32).
pub fn target_is_32bit() -> bool {
    target_ptr_size() == 4
}

/// Set whether the target uses IEEE binary128 for long double (AArch64/RISC-V).
pub fn set_target_long_double_is_f128(is_f128: bool) {
    TARGET_LONG_DOUBLE_IS_F128.with(|c| c.set(is_f128));
}

/// Whether the target uses IEEE binary128 for long double.
/// True for AArch64/RISC-V, false for x86/i686 (x87 80-bit).
pub fn target_long_double_is_f128() -> bool {
    TARGET_LONG_DOUBLE_IS_F128.with(|c| c.get())
}

/// Whether `long double` is stored and computed as IEEE double (Apple arm64).
/// It stays a distinct C type (for `_Generic`, `__builtin_types_compatible_p`,
/// diagnostics); only its size, alignment, IR type and constants are those
/// of `double`.
pub fn long_double_is_f64() -> bool {
    target_is_darwin()
}

/// Return the IR type used for pointer-width integers (I64 on LP64, I32 on ILP32).
/// This is the natural "word" type for the target: the size of `long`, `size_t`,
/// and pointer arithmetic results. On 64-bit targets this is I64; on 32-bit (i686)
/// it is I32. Use this instead of hardcoding `IrType::I64` for comparison results,
/// logical operation results, and other values that represent C `int`-class results.
pub fn target_int_ir_type() -> IrType {
    if target_is_32bit() { IrType::I32 } else { IrType::I64 }
}

/// Return the operation type for widened integer arithmetic.
/// On LP64 (64-bit), all integer operations are widened to I64 (the machine word).
/// On ILP32 (i686), operations stay at their C type's natural width:
/// - I32/U32 and smaller → I32 (machine word)
/// - I64/U64 (long long) → I64 (requires register pairs)
/// - I128/U128 → I128
///   This replaces hardcoded `IrType::I64` in arithmetic lowering so that i686
///   doesn't needlessly generate 64-bit operations for 32-bit C types.
pub fn widened_op_type(common_ty: IrType) -> IrType {
    // Float and 128-bit types are never widened; return them unchanged.
    if common_ty.is_float() || common_ty == IrType::I128 || common_ty == IrType::U128
       || common_ty == IrType::Void {
        return common_ty;
    }
    if target_is_32bit() {
        // On 32-bit: use the actual type width.
        // I64/U64 stay I64; everything else uses I32 (machine word).
        if common_ty == IrType::I64 || common_ty == IrType::U64 {
            IrType::I64
        } else {
            IrType::I32
        }
    } else {
        // On 64-bit: widen everything to I64 (machine word).
        IrType::I64
    }
}

/// Reference-counted string used for struct/union layout keys in CType.
/// Cloning is a cheap reference count increment instead of a heap allocation.
pub type RcStr = Rc<str>;

/// Reference-counted struct layout. Cloning is a cheap reference count
/// increment instead of deep-copying all field names, types, and offsets.
/// This eliminates the most expensive cloning in the lowering phase.
pub type RcLayout = Rc<StructLayout>;

/// Trait for looking up struct/union layout information.
/// TypeContext implements this trait, allowing CType methods in common/
/// to resolve struct/union sizes and alignments without depending on
/// the lowering module directly.
pub trait StructLayoutProvider {
    fn get_struct_layout(&self, key: &str) -> Option<&StructLayout>;
}

/// A HashMap-based provider for struct layouts (used by TypeContext and sema).
impl StructLayoutProvider for FxHashMap<String, RcLayout> {
    fn get_struct_layout(&self, key: &str) -> Option<&StructLayout> {
        self.get(key).map(|rc| rc.as_ref())
    }
}

/// System V AMD64 ABI classification for a single 8-byte "eightbyte" of a struct.
/// Used to determine whether a struct field group should be passed in GP or SSE registers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EightbyteClass {
    /// No fields occupy this eightbyte yet (initial state during classification).
    NoClass,
    /// All fields in this eightbyte are float/double -> pass in xmm register.
    Sse,
    /// At least one non-float field in this eightbyte -> pass in GP register.
    Integer,
}

impl EightbyteClass {
    /// Merge two eightbyte classifications per SysV ABI rules:
    /// - NoClass + X = X
    /// - Integer + anything = Integer
    /// - SSE + SSE = SSE
    pub fn merge(self, other: EightbyteClass) -> EightbyteClass {
        match (self, other) {
            (EightbyteClass::NoClass, x) | (x, EightbyteClass::NoClass) => x,
            (EightbyteClass::Integer, _) | (_, EightbyteClass::Integer) => EightbyteClass::Integer,
            (EightbyteClass::Sse, EightbyteClass::Sse) => EightbyteClass::Sse,
        }
    }
}

/// Classification of a struct for RISC-V LP64D hardware floating-point calling convention.
///
/// The psABI specifies that small structs with specific field patterns should be
/// passed in FP registers rather than GP registers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiscvFloatClass {
    /// Struct with exactly one float/double member, no other data members.
    /// Passed in a single FP register (fa0-fa7).
    OneFloat { is_double: bool },
    /// Struct with exactly two float/double members, no other data members.
    /// Passed in two FP registers (fa0-fa7).
    TwoFloats { lo_is_double: bool, hi_is_double: bool },
    /// Struct with one float/double + one integer, float comes first in memory.
    /// Float in FP register, integer in GP register.
    FloatAndInt {
        float_is_double: bool,
        float_offset: usize,
        int_offset: usize,
        int_size: usize,
    },
    /// Struct with one integer + one float/double, integer comes first in memory.
    /// Integer in GP register, float in FP register.
    IntAndFloat {
        float_is_double: bool,
        int_offset: usize,
        int_size: usize,
        float_offset: usize,
    },
    /// AArch64 homogeneous floating-point aggregate: 1-4 members, all float
    /// or all double (arrays and nested structs flattened), or a short vector
    /// (one 8- or 16-byte member). `elem_size` (4, 8 or 16) selects s, d or
    /// q registers. Passed in consecutive FP/SIMD registers and returned in
    /// v0-v3. Produced only for AArch64 targets, by `classify_hfa` and
    /// `Lowerer::hfa_class_of`.
    Hfa { count: usize, elem_size: usize },
}

/// Address space for pointer types (GCC named address space extension).
/// Used for x86 segment-relative memory access (%gs: / %fs: prefix).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AddressSpace {
    #[default]
    Default,
    /// __seg_gs: x86 GS segment (used for per-CPU variables in Linux kernel)
    SegGs,
    /// __seg_fs: x86 FS segment (used for TLS on some platforms)
    SegFs,
}

/// The type-based alias class of a memory access (C11 6.5p7): with strict
/// aliasing, accesses of two different known classes never touch the same
/// bytes in a program without undefined behaviour. Classes go by the
/// accessed scalar type with signedness and same-size integer types merged
/// (`int` and `unsigned`, `long` and `long long`); `ANY` (character types,
/// aggregates, unions, bitfields, and accesses the compiler makes itself)
/// may alias everything.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct AliasClass(pub u8);

impl AliasClass {
    pub const ANY: AliasClass = AliasClass(0);
    pub const I16: AliasClass = AliasClass(1);
    pub const I32: AliasClass = AliasClass(2);
    pub const I64: AliasClass = AliasClass(3);
    pub const I128: AliasClass = AliasClass(4);
    pub const F32: AliasClass = AliasClass(5);
    pub const F64: AliasClass = AliasClass(6);
    pub const F128: AliasClass = AliasClass(7);
    pub const PTR: AliasClass = AliasClass(8);

    /// Whether this class describes an access of IR type ty (ANY fits all).
    pub fn fits(self, ty: IrType) -> bool {
        match self {
            AliasClass::ANY => true,
            AliasClass::F32 => ty == IrType::F32,
            AliasClass::F64 => ty == IrType::F64,
            AliasClass::F128 => ty == IrType::F128,
            AliasClass::PTR => ty == IrType::Ptr,
            AliasClass::I16 => ty.is_integer() && ty.size() == 2,
            AliasClass::I32 => ty.is_integer() && ty.size() == 4,
            AliasClass::I64 => ty.is_integer() && ty.size() == 8,
            AliasClass::I128 => ty.is_integer() && ty.size() == 16,
            _ => false,
        }
    }

    /// Whether accesses of classes `self` and `other` may overlap.
    pub fn may_alias(self, other: AliasClass) -> bool {
        self == AliasClass::ANY || other == AliasClass::ANY || self == other
    }
}

/// The type qualifiers that change how an object is accessed: its named
/// address space and `volatile`. On a pointer type they qualify the
/// pointed-to type; on an lvalue, the object itself.
///
/// `volatile` is tracked conservatively: a `volatile` anywhere in a
/// declaration or type name marks every pointer level in it.
///
/// `pointer_const` is different: on a pointer type it says the pointer
/// itself is const (`int *const p`). Only `_Generic` and `__typeof__` look
/// at it, so equality and hashing ignore it and types compare as before.
///
/// `pointee_const` says what the pointer points to is const. Only a type
/// name in a cast or compound literal sets it, on its innermost pointer
/// (`(const int **)p`), where no declaration records that const; like
/// `pointer_const` it is for `_Generic` and `__typeof__`, and equality and
/// hashing ignore it.
///
/// `alias` is set only on an lvalue's qualifiers, to the class of the
/// scalar it designates (see AliasClass); types carry ANY, and equality
/// and hashing ignore it too.
#[derive(Debug, Clone, Copy, Default)]
pub struct AccessQuals {
    pub space: AddressSpace,
    pub volatile: bool,
    pub pointer_const: bool,
    pub pointee_const: bool,
    pub alias: AliasClass,
}

impl PartialEq for AccessQuals {
    fn eq(&self, other: &Self) -> bool {
        self.space == other.space && self.volatile == other.volatile
    }
}

impl Eq for AccessQuals {}

impl std::hash::Hash for AccessQuals {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.space.hash(state);
        self.volatile.hash(state);
    }
}

impl AccessQuals {
    pub const NONE: AccessQuals = AccessQuals { space: AddressSpace::Default, volatile: false, pointer_const: false, pointee_const: false, alias: AliasClass::ANY };
    pub const VOLATILE: AccessQuals = AccessQuals { space: AddressSpace::Default, volatile: true, pointer_const: false, pointee_const: false, alias: AliasClass::ANY };

    pub fn in_space(space: AddressSpace) -> Self {
        AccessQuals { space, ..AccessQuals::NONE }
    }

    /// The qualifiers of an object reached through both `self` and `other`,
    /// e.g. a volatile field of a struct in a named address space.
    pub fn union(self, other: AccessQuals) -> AccessQuals {
        AccessQuals {
            space: if self.space == AddressSpace::Default { other.space } else { self.space },
            volatile: self.volatile || other.volatile,
            pointer_const: self.pointer_const || other.pointer_const,
            pointee_const: self.pointee_const || other.pointee_const,
            alias: AliasClass::ANY,
        }
    }
}

/// Represents C types in the compiler.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CType {
    Void,
    Bool,
    Char,
    /// `signed char`: represented as `char` but a distinct type (see
    /// TypeSpecifier::SignedChar).
    SChar,
    UChar,
    Short,
    UShort,
    Int,
    UInt,
    Long,
    ULong,
    LongLong,
    ULongLong,
    Int128,
    UInt128,
    Float,
    Double,
    LongDouble,
    /// C99 _Complex float: two f32 values (real, imag)
    ComplexFloat,
    /// C99 _Complex double: two f64 values (real, imag)
    ComplexDouble,
    /// C99 _Complex long double: two f128 values (real, imag) - uses F128 storage per component
    ComplexLongDouble,
    /// The qualifiers are the pointed-to type's.
    Pointer(Box<CType>, AccessQuals),
    Array(Box<CType>, Option<usize>),
    Function(Box<FunctionType>),
    /// Struct type, identified by key (e.g., "struct.Foo" or "__anon_struct_7").
    /// The actual layout is stored in TypeContext's struct_layouts map.
    /// Uses Rc<str> for cheap cloning (reference count bump vs heap allocation).
    Struct(RcStr),
    /// Union type, identified by key (e.g., "union.Bar" or "__anon_struct_7").
    /// The actual layout is stored in TypeContext's struct_layouts map.
    /// Uses Rc<str> for cheap cloning (reference count bump vs heap allocation).
    Union(RcStr),
    Enum(EnumType),
    /// GCC vector extension type: __attribute__((vector_size(N))).
    /// Stores (element_type, total_size_in_bytes).
    /// E.g., `typedef int v4si __attribute__((vector_size(16)))` -> Vector(Int, 16)
    /// has 4 elements of type int, total size 16 bytes.
    Vector(Box<CType>, usize),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FunctionType {
    pub return_type: CType,
    pub params: Vec<(CType, Option<String>)>,
    pub variadic: bool,
}

/// StructField describes a single field in a struct or union declaration.
/// Used during construction of StructLayout.

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct StructField {
    pub name: String,
    pub ty: CType,
    pub bit_width: Option<u32>,
    /// Per-field alignment override from _Alignas(N) or __attribute__((aligned(N))).
    /// When set, this overrides the natural alignment of the field's type.
    pub alignment: Option<usize>,
    /// Per-field __attribute__((packed)) - forces this field's alignment to 1.
    pub is_packed: bool,
    /// Whether the field was declared volatile.
    pub is_volatile: bool,
    /// Whether the field's base type is const (see StructFieldDecl::is_const).
    pub is_const: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EnumType {
    pub name: Option<String>,
    pub variants: Vec<(String, i64)>,
    /// When true (__attribute__((packed))), the enum uses the smallest
    /// integer type that can represent all variant values.
    pub is_packed: bool,
}

/// Type compatibility for `__builtin_types_compatible_p`, after top-level
/// qualifiers are stripped (CType carries none). Two distinct enum types are
/// incompatible, but an enum is compatible with `int`; an array of unknown
/// size is compatible with any array of a compatible element type.
pub fn builtin_types_compatible(a: &CType, b: &CType) -> bool {
    match (a, b) {
        (CType::Enum(e1), CType::Enum(e2)) => e1 == e2,
        (CType::Enum(e), _) => builtin_types_compatible(&e.underlying_type(), b),
        (_, CType::Enum(e)) => builtin_types_compatible(a, &e.underlying_type()),
        (CType::Pointer(p1, _), CType::Pointer(p2, _)) => builtin_types_compatible(p1, p2),
        (CType::Array(e1, s1), CType::Array(e2, s2)) => {
            builtin_types_compatible(e1, e2) && (s1.is_none() || s2.is_none() || s1 == s2)
        }
        _ => a == b,
    }
}

/// Whether a qualifier on the base type of `t` would sit under a pointer
/// (`const char *`, `const int *[4]`) rather than at the top level.
pub fn has_pointer_level(t: &CType) -> bool {
    match t {
        CType::Pointer(..) => true,
        CType::Array(elem, _) => has_pointer_level(elem),
        _ => false,
    }
}

/// Make an object of this type const where that const is a pointer's own:
/// mark the pointer (an array's element pointers) const. For other types
/// the const reaches the base type (see const_reaches_base), which CType
/// does not record.
pub fn mark_pointer_const(ty: &mut CType) {
    let mut ty = ty;
    while let CType::Array(elem, _) = ty {
        ty = elem;
    }
    if let CType::Pointer(_, quals) = ty {
        quals.pointer_const = true;
    }
}

/// Whether `const` on an object of this type makes its base type const:
/// yes unless it is a pointer (or an array of them), which the const
/// qualifies itself, leaving what it points to as it was.
pub fn const_reaches_base(ty: &CType) -> bool {
    let mut ty = ty;
    while let CType::Array(elem, _) = ty {
        ty = elem;
    }
    !matches!(ty, CType::Pointer(..))
}

/// Whether a non-packed enum with these values needs 64 bits: some value
/// fits neither int nor unsigned int, or the values need both a negative
/// value and one above INT_MAX.
pub fn enum_needs_64_bits(values: impl Iterator<Item = i64> + Clone) -> bool {
    let negative = values.clone().any(|v| v < 0);
    values.clone().any(|v| v > u32::MAX as i64 || v < i32::MIN as i64 || negative && v > i32::MAX as i64)
}

impl EnumType {
    /// The type of an enumerator with value `v` once the enum is complete
    /// (as Clang and GCC): int when the value fits int, else the enum's
    /// underlying type.
    pub fn enumerator_type(&self, v: i64) -> CType {
        if i32::try_from(v).is_ok() { CType::Int } else { self.underlying_type() }
    }

    /// The integer type the enum is compatible with (GCC/Clang): unsigned
    /// unless some value is negative, of the enum's size.
    pub fn underlying_type(&self) -> CType {
        let signed = self.variants.iter().any(|(_, v)| *v < 0);
        match (self.packed_size(), signed) {
            (1, true) => CType::signed_byte(),
            (1, false) => CType::UChar,
            (2, true) => CType::Short,
            (2, false) => CType::UShort,
            (8, true) => CType::Long,
            (8, false) => CType::ULong,
            (_, true) => CType::Int,
            (_, false) => CType::UInt,
        }
    }

    /// Returns the size (and alignment) in bytes for this enum.
    /// Non-packed enums are always 4 bytes (int). Packed enums use the
    /// smallest integer type that can represent all variant values.
    pub fn packed_size(&self) -> usize {
        if !self.is_packed {
            // Non-packed enum: 4 bytes if all values fit in int or unsigned int,
            // otherwise 8 bytes (GCC extension for values exceeding 32-bit range).
            // Values like `1U << 31` (0x80000000) fit in unsigned int (u32) even
            // though they exceed signed int (i32) range, but not alongside a
            // negative value.
            let values = || self.variants.iter().map(|(_, v)| *v);
            return if enum_needs_64_bits(values()) { 8 } else { 4 };
        }
        // Find the range of variant values to determine the minimum size
        if self.variants.is_empty() {
            // Packed enum with no known variants -- default to 1 byte
            return 1;
        }
        let min_val = self.variants.iter().map(|(_, v)| *v).min().unwrap();
        let max_val = self.variants.iter().map(|(_, v)| *v).max().unwrap();
        if min_val >= 0 {
            // Unsigned range
            if max_val <= 0xFF { 1 }
            else if max_val <= 0xFFFF { 2 }
            else if max_val <= 0xFFFF_FFFF { 4 }
            else { 8 }
        } else {
            // Signed range
            if min_val >= -128 && max_val <= 127 { 1 }
            else if min_val >= -32768 && max_val <= 32767 { 2 }
            else if min_val >= i32::MIN as i64 && max_val <= i32::MAX as i64 { 4 }
            else { 8 }
        }
    }
}

/// Computed layout for a struct or union, with field offsets and total size.
#[derive(Debug, Clone)]
pub struct StructLayout {
    /// Each field's (name, byte offset, CType).
    pub fields: Vec<StructFieldLayout>,
    /// Total size of the struct in bytes (including trailing padding).
    pub size: usize,
    /// Required alignment of the struct.
    pub align: usize,
    /// Natural alignment from members before any struct-level `__attribute__((aligned(N)))`.
    /// Used by AAPCS64 C.10 / C.14, which ignores `aligned(N)` on the composite itself.
    pub natural_align: usize,
    /// Whether this is a union (all fields at offset 0).
    pub is_union: bool,
    /// Whether this union has `__attribute__((transparent_union))`.
    /// A transparent union parameter is passed using the ABI of its first member.
    pub is_transparent_union: bool,
}

/// Builder for struct layout computation with bitfield state tracking.
struct StructLayoutBuilder {
    offset: usize,
    max_align: usize,
    field_layouts: Vec<StructFieldLayout>,
    bf_unit_offset: usize,
    bf_bit_pos: u32,
    bf_unit_size: usize,
    in_bitfield: bool,
    /// Bit-fields are laid out back to back, with no padding to a storage
    /// unit boundary: in a packed struct and under any #pragma pack (as
    /// clang, whose padding needs no maximum field alignment, and GCC do).
    contiguous_bf: bool,
    struct_packed: bool,
    pragma: Option<usize>,
    ms_struct: bool,
    /// Furthest byte any ms_struct bit-field storage unit has reached. A
    /// zero-width bit-field can move the layout cursor back inside the
    /// previous unit (see layout_ms_zero_width_bitfield), but the struct
    /// still has to cover that unit.
    ms_max_end: usize,
}

impl StructLayoutBuilder {
    fn new(field_count: usize, struct_packed: bool, pragma: Option<usize>, ms_struct: bool) -> Self {
        Self {
            offset: 0,
            max_align: 1,
            field_layouts: Vec::with_capacity(field_count),
            bf_unit_offset: 0,
            bf_bit_pos: 0,
            bf_unit_size: 0,
            in_bitfield: false,
            contiguous_bf: !ms_struct && (struct_packed || pragma.is_some()),
            struct_packed,
            pragma,
            ms_struct,
            ms_max_end: 0,
        }
    }

    /// Compute the effective alignment and size for a field, as clang and
    /// GCC do: a packed field (by its own attribute or the struct's) starts
    /// from alignment 1, otherwise from its type's; an aligned attribute
    /// raises that (so `long x __attribute__((aligned(2)))` in a packed
    /// struct is 2-aligned); `#pragma pack(N)` then caps the result, even
    /// an explicit alignment. Under a pragma a named bit-field raises the
    /// struct's alignment to min(its type's, N), packed or not.
    fn compute_field_alignment(&mut self, field: &StructField, ctx: &dyn StructLayoutProvider) -> (usize, usize) {
        let natural_align = field.ty.align_ctx(ctx);
        let base = if field.is_packed || self.struct_packed { 1 } else { natural_align };
        let mut field_align = field.alignment.map_or(base, |explicit| base.max(explicit));
        if let Some(n) = self.pragma {
            field_align = field_align.min(n);
        }
        let field_size = field.ty.size_ctx(ctx);
        let mut struct_align = field_align;
        if let (Some(n), Some(w)) = (self.pragma, field.bit_width) {
            if w > 0 {
                struct_align = struct_align.max(natural_align.min(n));
            }
        }
        self.max_align = self.max_align.max(struct_align);
        (field_align, field_size)
    }

    /// Handle zero-width bitfield: force alignment to next storage unit boundary.
    fn layout_zero_width_bitfield(&mut self, field_align: usize) {
        // The next field starts at the next boundary of the zero-width type
        // after the bits used, not after the previous field's storage unit:
        // in { short a : 4; char : 0; long b : 14; } b is at byte 1, not 2.
        if self.in_bitfield {
            let total_bits = (self.bf_unit_offset * 8) as u32 + self.bf_bit_pos;
            self.offset = (total_bits as usize).div_ceil(8);
        }
        self.offset = align_up(self.offset, field_align);
        self.in_bitfield = false;
        self.bf_bit_pos = 0;
    }

    /// Layout a bitfield with pack(1) — contiguous bit stream, may span storage units.
    fn layout_packed_bitfield(&mut self, field: &StructField, bw: u32, field_size: usize) {
        let unit_bits = (field_size * 8) as u32;
        if !self.in_bitfield {
            self.bf_unit_offset = self.offset;
            self.bf_bit_pos = 0;
            self.bf_unit_size = field_size;
            self.in_bitfield = true;
        }
        let total_bit_offset = (self.bf_unit_offset * 8) as u32 + self.bf_bit_pos;
        let storage_offset = (total_bit_offset / 8) as usize;
        let bit_offset_in_storage = total_bit_offset % 8;

        // Widen storage type if bitfield spans beyond declared type.
        let needed_bits = bit_offset_in_storage + bw;
        let storage_ty = if needed_bits > unit_bits {
            let needed_bytes = needed_bits.div_ceil(8) as usize;
            let is_signed = field.ty.is_signed();
            StructLayout::smallest_int_ctype_for_bytes(needed_bytes, is_signed)
        } else {
            field.ty.clone()
        };

        self.field_layouts.push(StructFieldLayout {
            name: field.name.clone(),
            offset: storage_offset,
            ty: storage_ty,
            bit_offset: Some(bit_offset_in_storage),
            bit_width: Some(bw),
            is_volatile: field.is_volatile,
            is_const: field.is_const,
        });
        self.bf_bit_pos += bw;
    }

    /// Layout a standard (non-packed) bitfield — SysV ABI compatible.
    fn layout_standard_bitfield(&mut self, field: &StructField, bw: u32,
                                field_size: usize, field_align: usize) {
        let unit_bits = (field_size * 8) as u32;

        // Compute absolute bit position of the cursor
        let abs_bit_pos: u64 = if self.in_bitfield {
            (self.bf_unit_offset as u64) * 8 + self.bf_bit_pos as u64
        } else {
            (self.offset as u64) * 8
        };

        // Check if the bitfield would straddle a boundary of its own type
        let type_bits = unit_bits as u64;
        let straddles = if type_bits > 0 && bw > 0 {
            abs_bit_pos / type_bits != (abs_bit_pos + bw as u64 - 1) / type_bits
        } else {
            true
        };

        // A field that would straddle moves to the next boundary of its own
        // alignment, not past the previous field's storage unit: in
        // { long a : 14; short b : 16; } b is at byte 2, not 8.
        let placed_abs_bit = if straddles {
            let align_bits = (field_align.max(1) as u64) * 8;
            abs_bit_pos.div_ceil(align_bits) * align_bits
        } else {
            abs_bit_pos
        };

        // Compute storage unit offset.
        // New placement uses ABI alignment; continuation uses sizeof.
        let storage_mask = if !self.in_bitfield || straddles {
            if field_align > 0 { field_align } else { 1 }
        } else if field_size > 0 { field_size } else { 1 };
        let field_storage_offset = ((placed_abs_bit / 8) as usize) & !(storage_mask - 1);
        let field_bit_in_storage = (placed_abs_bit - (field_storage_offset as u64) * 8) as u32;

        self.field_layouts.push(StructFieldLayout {
            name: field.name.clone(),
            offset: field_storage_offset,
            ty: field.ty.clone(),
            bit_offset: Some(field_bit_in_storage),
            bit_width: Some(bw),
            is_volatile: field.is_volatile,
            is_const: field.is_const,
        });

        // Update bitfield tracking state
        let field_end_byte = field_storage_offset + field_size;
        if !self.in_bitfield || straddles {
            self.bf_unit_offset = field_storage_offset;
            self.bf_unit_size = field_size;
        } else if field_end_byte > self.bf_unit_offset + self.bf_unit_size {
            self.bf_unit_size = field_end_byte - self.bf_unit_offset;
        }
        let new_bf_bit_pos = placed_abs_bit + bw as u64 - (self.bf_unit_offset as u64) * 8;
        debug_assert!(new_bf_bit_pos <= u32::MAX as u64, "bitfield bit position overflow");
        self.bf_bit_pos = new_bf_bit_pos as u32;
        self.in_bitfield = true;
    }

    /// Alignment of a bit-field under ms_struct, as clang computes it: the
    /// size of the declared type, whatever __attribute__((packed)) says (on
    /// the field or the struct); an aligned attribute raises it; #pragma
    /// pack(N) caps it, but only for a field of nonzero width. A zero-width
    /// bit-field that does not follow a bit-field starts from 1, so it has
    /// no effect. The result also raises the struct's alignment: under
    /// #pragma pack(1), { unsigned x : 5; unsigned : 0; unsigned z : 5; }
    /// is 4-aligned.
    fn ms_bitfield_alignment(&mut self, field: &StructField, bw: u32, field_size: usize) -> usize {
        let mut align = if bw == 0 && !self.in_bitfield { 1 } else { field_size.max(1) };
        if let Some(explicit) = field.alignment {
            align = align.max(explicit);
        }
        if bw > 0 {
            if let Some(n) = self.pragma {
                align = align.min(n).max(1);
            }
        }
        self.max_align = self.max_align.max(align);
        align
    }

    /// Handle a zero-width bit-field under ms_struct, as clang does. After a
    /// bit-field of a different storage size it closes that unit and aligns
    /// its end. After one of the same size the unit is still open, and the
    /// boundary is taken from the bits used so far: with an unaligned unit
    /// (#pragma pack) that can be inside the unit, where the next field then
    /// starts, as in { char c; int x : 12; int : 0; int z : 3; } under
    /// pack(1), which puts z at byte 4. Anywhere else `field_align` is 1 (or
    /// an explicit alignment) and nothing moves.
    fn layout_ms_zero_width_bitfield(&mut self, field_size: usize, field_align: usize) {
        let mut end = self.offset;
        if self.in_bitfield {
            let unit_end = self.bf_unit_offset + self.bf_unit_size;
            self.ms_max_end = self.ms_max_end.max(unit_end);
            end = if self.bf_unit_size == field_size {
                self.bf_unit_offset + (self.bf_bit_pos as usize).div_ceil(8)
            } else {
                unit_end
            };
        }
        self.offset = align_up(end, field_align);
        self.in_bitfield = false;
        self.bf_bit_pos = 0;
    }

    /// Layout a bitfield under MS struct rules (__attribute__((ms_struct)) / #pragma ms_struct on):
    /// adjacent bitfields share a storage unit only if their declared types have the same size
    /// and the new field fits in the remaining bits; otherwise the prior storage unit closes at
    /// its full declared size and a new unit begins aligned to field_align.
    fn layout_ms_struct_bitfield(&mut self, field: &StructField, bw: u32,
                                 field_size: usize, field_align: usize) {
        let unit_bits = (field_size * 8) as u32;
        let can_share = self.in_bitfield
            && self.bf_unit_size == field_size
            && self.bf_bit_pos + bw <= unit_bits;
        if can_share {
            let bit_off = self.bf_bit_pos;
            self.field_layouts.push(StructFieldLayout {
                name: field.name.clone(),
                offset: self.bf_unit_offset,
                ty: field.ty.clone(),
                bit_offset: Some(bit_off),
                bit_width: Some(bw),
                is_volatile: field.is_volatile,
                is_const: field.is_const,
            });
            self.bf_bit_pos += bw;
        } else {
            if self.in_bitfield {
                self.offset = self.bf_unit_offset + self.bf_unit_size;
            }
            self.offset = align_up(self.offset, field_align);
            self.bf_unit_offset = self.offset;
            self.bf_unit_size = field_size;
            self.bf_bit_pos = bw;
            self.in_bitfield = true;
            self.field_layouts.push(StructFieldLayout {
                name: field.name.clone(),
                offset: self.bf_unit_offset,
                ty: field.ty.clone(),
                bit_offset: Some(0),
                bit_width: Some(bw),
                is_volatile: field.is_volatile,
                is_const: field.is_const,
            });
        }
    }

    /// Layout a regular (non-bitfield) field.
    fn layout_regular_field(&mut self, field: &StructField, field_size: usize, field_align: usize) {
        if self.in_bitfield {
            if self.ms_struct {
                self.offset = self.bf_unit_offset + self.bf_unit_size;
            } else {
                let total_bits = (self.bf_unit_offset * 8) as u32 + self.bf_bit_pos;
                self.offset = (total_bits as usize).div_ceil(8);
            }
            self.in_bitfield = false;
        }

        self.offset = align_up(self.offset, field_align);

        self.field_layouts.push(StructFieldLayout {
            name: field.name.clone(),
            offset: self.offset,
            ty: field.ty.clone(),
            bit_offset: None,
            bit_width: None,
            is_volatile: field.is_volatile,
            is_const: field.is_const,
        });

        let is_flexible_array = matches!(&field.ty, CType::Array(_, None));
        if !is_flexible_array {
            self.offset += field_size;
        }
    }

    /// Finalize the layout: account for trailing bitfield and padding.
    fn finalize(mut self) -> StructLayout {
        // The size is the bits used, rounded to the struct's alignment, not
        // the end of the last storage unit: under #pragma pack(2),
        // { int a : 4; } is 2 bytes. Under ms_struct, the full storage unit
        // of the trailing bitfield is always reserved.
        if self.in_bitfield {
            if self.ms_struct {
                self.offset = self.bf_unit_offset + self.bf_unit_size;
            } else {
                let total_bits = (self.bf_unit_offset * 8) as u32 + self.bf_bit_pos;
                self.offset = (total_bits as usize).div_ceil(8);
            }
        }

        let size = align_up(self.offset.max(self.ms_max_end), self.max_align);
        StructLayout {
            fields: self.field_layouts,
            size,
            align: self.max_align,
            natural_align: self.max_align,
            is_union: false,
            is_transparent_union: false,
        }
    }
}

impl StructLayout {
    /// Create an empty StructLayout (zero-size, no fields).
    /// Used as a fallback when a struct/union layout is not found.
    pub fn empty() -> Self {
        StructLayout {
            fields: Vec::new(),
            size: 0,
            align: 1,
            natural_align: 1,
            is_union: false,
            is_transparent_union: false,
        }
    }

    /// Create an empty union StructLayout (zero-size, no fields, is_union=true).
    pub fn empty_union() -> Self {
        StructLayout {
            fields: Vec::new(),
            size: 0,
            align: 1,
            natural_align: 1,
            is_union: true,
            is_transparent_union: false,
        }
    }

    /// Create an Rc-wrapped empty StructLayout.
    pub fn empty_rc() -> RcLayout {
        Rc::new(Self::empty())
    }

    /// Create an Rc-wrapped empty union StructLayout.
    pub fn empty_union_rc() -> RcLayout {
        Rc::new(Self::empty_union())
    }
}

/// Result of resolving a designated initializer field name.
#[derive(Debug, Clone)]
pub enum InitFieldResolution {
    /// Found as a direct field at this index.
    Direct(usize),
    /// Found inside an anonymous struct/union member at the given index.
    /// The String is the original designator name to use when drilling into
    /// the anonymous member.
    AnonymousMember { anon_field_idx: usize, inner_name: String },
}

/// Layout info for a single field.
#[derive(Debug, Clone)]
pub struct StructFieldLayout {
    pub name: String,
    pub offset: usize,
    pub ty: CType,
    /// For bitfields: bit offset within the storage unit at `offset`.
    pub bit_offset: Option<u32>,
    /// For bitfields: width in bits.
    pub bit_width: Option<u32>,
    /// Whether the field was declared volatile.
    pub is_volatile: bool,
    /// Whether the field's base type is const (see StructFieldDecl::is_const).
    pub is_const: bool,
}

impl StructLayout {
    /// Return the smallest integer CType that can hold at least `needed_bytes` bytes.
    /// Preserves signedness.
    /// Uses LongLong (always 8 bytes) instead of Long for >4 bytes, because on
    /// i686 (ILP32) Long is only 4 bytes and would truncate 64-bit bitfields.
    fn smallest_int_ctype_for_bytes(needed_bytes: usize, is_signed: bool) -> CType {
        if is_signed {
            match needed_bytes {
                0..=1 => CType::signed_byte(),
                2 => CType::Short,
                3..=4 => CType::Int,
                _ => CType::LongLong,
            }
        } else {
            match needed_bytes {
                0..=1 => CType::UChar,
                2 => CType::UShort,
                3..=4 => CType::UInt,
                _ => CType::ULongLong,
            }
        }
    }

    /// Compute the layout for a struct (fields laid out sequentially with alignment padding).
    /// Supports bitfield packing: adjacent bitfields share storage units.
    /// `struct_packed`: the struct has __attribute__((packed)) (each member is packed).
    /// `pragma`: the #pragma pack(N) in effect at its definition, capping every
    ///   member's alignment (an explicit aligned attribute too).
    /// `ctx`: provides struct/union layout lookup for nested struct/union field types.
    pub fn for_struct_with_options(fields: &[StructField], struct_packed: bool, pragma: Option<usize>, is_ms_struct: bool, ctx: &dyn StructLayoutProvider) -> Self {
        let mut b = StructLayoutBuilder::new(fields.len(), struct_packed, pragma, is_ms_struct);
        for field in fields {
            if is_ms_struct {
                // Under ms_struct a bit-field's alignment follows its own
                // rules (ms_bitfield_alignment): the packed attribute does
                // not apply to it and #pragma pack does not cap a zero-width
                // one. A zero-width bit-field has an effect only right after
                // a nonzero-width bit-field. Other members are aligned as in
                // any struct.
                if let Some(bw) = field.bit_width {
                    let field_size = field.ty.size_ctx(ctx);
                    let field_align = b.ms_bitfield_alignment(field, bw, field_size);
                    if bw == 0 {
                        b.layout_ms_zero_width_bitfield(field_size, field_align);
                    } else {
                        b.layout_ms_struct_bitfield(field, bw, field_size, field_align);
                    }
                } else {
                    let (field_align, field_size) = b.compute_field_alignment(field, ctx);
                    b.layout_regular_field(field, field_size, field_align);
                }
                continue;
            }
            // On Darwin a zero-width bit-field aligns what follows to its
            // type's natural alignment, even in a packed struct, and does not
            // raise the struct's: { long long : 0; int x; } is 4 bytes.
            if field.bit_width == Some(0) && target_is_darwin() {
                b.layout_zero_width_bitfield(field.ty.align_ctx(ctx));
                continue;
            }
            // Under AAPCS64 it also raises the struct's alignment, and neither
            // the packed attribute nor #pragma pack applies to it (as clang
            // and GCC): { long long : 0; int x; } is 8 bytes.
            if field.bit_width == Some(0) && target_unnamed_bitfields_align() {
                let align = field.ty.align_ctx(ctx).max(field.alignment.unwrap_or(1));
                b.max_align = b.max_align.max(align);
                b.layout_zero_width_bitfield(align);
                continue;
            }
            // An unnamed bit-field's type places it but does not align the
            // struct (SysV psABI): { unsigned a : 10; long long : 10; } is 4.
            // Under AAPCS64 it aligns the struct as a named one does: 8.
            let struct_align = b.max_align;
            let (field_align, field_size) = b.compute_field_alignment(field, ctx);
            if field.name.is_empty() && field.bit_width.is_some_and(|w| w > 0) && !target_unnamed_bitfields_align() {
                b.max_align = struct_align;
            }

            if let Some(bw) = field.bit_width {
                if bw == 0 {
                    b.layout_zero_width_bitfield(field_align);
                } else if b.contiguous_bf || field.is_packed {
                    b.layout_packed_bitfield(field, bw, field_size);
                } else {
                    b.layout_standard_bitfield(field, bw, field_size, field_align);
                }
            } else {
                b.layout_regular_field(field, field_size, field_align);
            }
        }

        b.finalize()
    }

    /// Compute the layout for a union with optional packing.
    /// `max_field_align`: if Some(N), cap each field's alignment to min(natural, N).
    ///   For __attribute__((packed)), pass Some(1).
    ///   For #pragma pack(N), pass Some(N).
    ///   For normal unions, pass None.
    pub fn for_union_with_packing(fields: &[StructField], max_field_align: Option<usize>, ctx: &dyn StructLayoutProvider) -> Self {
        let mut max_size = 0usize;
        let mut max_align = 1usize;
        let mut field_layouts = Vec::with_capacity(fields.len());

        for field in fields {
            let natural_align = field.ty.align_ctx(ctx);
            // Per-field alignment handling
            let field_align = if field.bit_width == Some(0) && target_unnamed_bitfields_align() {
                // AAPCS64: packing does not apply to a zero-width bit-field
                natural_align.max(field.alignment.unwrap_or(1))
            } else if field.is_packed {
                // Per-field __attribute__((packed)) forces alignment to 1
                1
            } else if let Some(explicit) = field.alignment {
                // Explicit alignment attribute overrides packing
                natural_align.max(explicit)
            } else if let Some(max_a) = max_field_align {
                natural_align.min(max_a)
            } else {
                natural_align
            };
            let field_size = field.ty.size_ctx(ctx);
            max_align = max_align.max(field_align);
            max_size = max_size.max(field_size);

            // For union bitfield members, set bit_offset to 0 (all fields start at byte 0)
            // and propagate bit_width so extraction is performed on read.
            // Zero-width bitfields get Some(0) for both bit_offset and bit_width so that
            // resolve_init_field() correctly identifies them as unnamed bitfields to skip
            // during positional initialization (the skip check tests bit_width.is_some()).
            let (bf_offset, bf_width) = if let Some(bw) = field.bit_width {
                (Some(0u32), Some(bw))
            } else {
                (None, None)
            };

            field_layouts.push(StructFieldLayout {
                name: field.name.clone(),
                offset: 0, // All union fields start at offset 0
                ty: field.ty.clone(),
                bit_offset: bf_offset,
                bit_width: bf_width,
                is_volatile: field.is_volatile,
                is_const: field.is_const,
            });
        }

        let size = align_up(max_size, max_align);

        StructLayout {
            fields: field_layouts,
            size,
            align: max_align,
            natural_align: max_align,
            is_union: true,
            is_transparent_union: false,
        }
    }

    /// Check if any field in this layout is or contains a pointer/function type,
    /// or a pointer-sized integer, which a static initializer can fill with an
    /// address (unsigned long start = (unsigned long)&x).
    /// Recursively checks array element types and nested struct/union fields.
    pub fn has_pointer_fields(&self, ctx: &dyn StructLayoutProvider) -> bool {
        self.fields.iter().any(|f| Self::field_type_has_pointers(&f.ty, ctx))
    }

    /// Check if a type is or contains pointer/function types (recursive).
    fn field_type_has_pointers(ty: &CType, ctx: &dyn StructLayoutProvider) -> bool {
        match ty {
            CType::Pointer(_, _) | CType::Function(_) => true,
            t if t.is_address_sized_integer() => true,
            CType::Array(inner, _) => Self::field_type_has_pointers(inner, ctx),
            CType::Struct(key) | CType::Union(key) => {
                if let Some(layout) = ctx.get_struct_layout(key) {
                    layout.fields.iter().any(|f| Self::field_type_has_pointers(&f.ty, ctx))
                } else {
                    false
                }
            }
            _ => false,
        }
    }

    /// Classify each 8-byte "eightbyte" of this struct/union per the System V AMD64 ABI.
    ///
    /// Returns a vector with one entry per eightbyte (so 1 entry for size <= 8, 2 for size <= 16).
    /// Each entry is `EightbyteClass::Sse` if all fields in that eightbyte are float/double,
    /// or `EightbyteClass::Integer` otherwise.
    ///
    /// Structs > 16 bytes get MEMORY class (empty vec, meaning pass on stack).
    /// Structs containing unaligned fields or bitfields spanning eightbyte boundaries
    /// are conservatively classified as INTEGER.
    pub fn classify_sysv_eightbytes(&self, ctx: &dyn StructLayoutProvider) -> Vec<EightbyteClass> {
        // Structs > 16 bytes -> MEMORY class
        if self.size > 16 || self.size == 0 {
            return Vec::new();
        }

        let n_eightbytes = if self.size <= 8 { 1 } else { 2 };
        // Start with NO_CLASS (uninitialized), then merge field classifications
        let mut classes = vec![EightbyteClass::NoClass; n_eightbytes];

        for field in &self.fields {
            // Skip zero-width bitfields (padding only)
            if field.bit_width == Some(0) {
                continue;
            }
            // Bitfields complicate classification -- conservatively treat as INTEGER
            if field.bit_width.is_some() {
                let eb_idx = field.offset / 8;
                if eb_idx < n_eightbytes {
                    classes[eb_idx] = classes[eb_idx].merge(EightbyteClass::Integer);
                }
                continue;
            }

            Self::classify_field_type(&field.ty, field.offset, &mut classes, n_eightbytes, ctx);
        }

        // Replace any remaining NoClass with Integer (e.g., padding-only eightbytes)
        for c in &mut classes {
            if *c == EightbyteClass::NoClass {
                *c = EightbyteClass::Integer;
            }
        }

        classes
    }

    /// Recursively classify a field's type into the eightbyte slots it occupies.
    fn classify_field_type(
        ty: &CType,
        base_offset: usize,
        classes: &mut [EightbyteClass],
        n_eightbytes: usize,
        ctx: &dyn StructLayoutProvider,
    ) {
        match ty {
            CType::Float => {
                let eb_idx = base_offset / 8;
                if eb_idx < n_eightbytes {
                    classes[eb_idx] = classes[eb_idx].merge(EightbyteClass::Sse);
                }
            }
            CType::Double => {
                let eb_idx = base_offset / 8;
                if eb_idx < n_eightbytes {
                    classes[eb_idx] = classes[eb_idx].merge(EightbyteClass::Sse);
                }
            }
            // Array: classify each element
            CType::Array(elem_ty, Some(count)) => {
                let elem_size = elem_ty.size();
                if elem_size > 0 {
                    for i in 0..*count {
                        Self::classify_field_type(elem_ty, base_offset + i * elem_size, classes, n_eightbytes, ctx);
                    }
                }
            }
            // Nested struct/union: classify each of its fields
            CType::Struct(key) | CType::Union(key) => {
                if let Some(layout) = ctx.get_struct_layout(key) {
                    for inner_field in &layout.fields {
                        if inner_field.bit_width == Some(0) {
                            continue;
                        }
                        if inner_field.bit_width.is_some() {
                            let eb_idx = (base_offset + inner_field.offset) / 8;
                            if eb_idx < n_eightbytes {
                                classes[eb_idx] = classes[eb_idx].merge(EightbyteClass::Integer);
                            }
                            continue;
                        }
                        Self::classify_field_type(
                            &inner_field.ty,
                            base_offset + inner_field.offset,
                            classes,
                            n_eightbytes,
                            ctx,
                        );
                    }
                } else {
                    // Unknown layout: treat conservatively as INTEGER
                    let eb_idx = base_offset / 8;
                    if eb_idx < n_eightbytes {
                        classes[eb_idx] = classes[eb_idx].merge(EightbyteClass::Integer);
                    }
                }
            }
            // Vector types: classify element-wise according to the element type.
            // float/double vectors -> SSE, integer vectors -> INTEGER.
            CType::Vector(elem_ty, total_size) => {
                let elem_size = elem_ty.size();
                if elem_size > 0 {
                    let num_elems = total_size / elem_size;
                    for i in 0..num_elems {
                        Self::classify_field_type(elem_ty, base_offset + i * elem_size, classes, n_eightbytes, ctx);
                    }
                } else {
                    let eb_idx = base_offset / 8;
                    if eb_idx < n_eightbytes {
                        classes[eb_idx] = classes[eb_idx].merge(EightbyteClass::Integer);
                    }
                }
            }
            // All other types (integers, pointers, enums, etc.) -> INTEGER
            _ => {
                let eb_idx = base_offset / 8;
                if eb_idx < n_eightbytes {
                    classes[eb_idx] = classes[eb_idx].merge(EightbyteClass::Integer);
                }
            }
        }
    }

    /// Classify this struct for the RISC-V LP64D hardware floating-point calling convention.
    ///
    /// The RISC-V psABI specifies that small structs (≤ 2×XLEN = 16 bytes on RV64)
    /// with floating-point members should be passed in FP registers:
    /// - Struct with exactly 1 float/double member (no other data): 1 FP register
    /// - Struct with exactly 2 float/double members (no other data): 2 FP registers
    /// - Struct with 1 float/double + 1 integer (≤ XLEN): FP reg + GP reg (or GP + FP)
    /// - All other structs: use integer calling convention (GP registers)
    ///
    /// Returns `None` if the struct does not qualify for FP register passing.
    /// Returns `Some(RiscvFloatClass)` describing the FP register assignment.
    pub fn classify_riscv_float_fields(&self, ctx: &dyn StructLayoutProvider) -> Option<RiscvFloatClass> {
        // Only for small structs (≤ 16 bytes on RV64, ≤ 8 bytes on RV32)
        let xlen = target_ptr_size();
        if self.size > 2 * xlen || self.size == 0 {
            return None;
        }

        // Unions cannot be classified as float aggregates per the psABI
        if self.is_union {
            return None;
        }

        // Flatten all scalar fields (recursing into nested structs/arrays)
        let mut float_fields: Vec<(usize, usize)> = Vec::new(); // (offset, size_bytes: 4=float, 8=double)
        let mut int_fields: Vec<(usize, usize)> = Vec::new(); // (offset, size_bytes)
        if !Self::collect_riscv_fields(&self.fields, 0, &mut float_fields, &mut int_fields, 2, false, ctx) {
            return None;
        }

        // Apply RISC-V psABI rules:
        match (float_fields.len(), int_fields.len()) {
            // 1 float, no int: pass float in 1 FP reg
            (1, 0) => {
                let is_double = float_fields[0].1 == 8;
                Some(RiscvFloatClass::OneFloat { is_double })
            }
            // 2 floats, no int: pass both in FP regs
            (2, 0) => {
                let lo_is_double = float_fields[0].1 == 8;
                let hi_is_double = float_fields[1].1 == 8;
                Some(RiscvFloatClass::TwoFloats { lo_is_double, hi_is_double })
            }
            // 1 float + 1 int: pass float in FP reg, int in GP reg
            (1, 1) => {
                let float_is_double = float_fields[0].1 == 8;
                let int_size = int_fields[0].1;
                // Integer field must fit in one XLEN register
                if int_size > xlen {
                    return None;
                }
                // Determine which comes first in memory layout
                if float_fields[0].0 < int_fields[0].0 {
                    Some(RiscvFloatClass::FloatAndInt {
                        float_is_double,
                        float_offset: float_fields[0].0,
                        int_offset: int_fields[0].0,
                        int_size,
                    })
                } else {
                    Some(RiscvFloatClass::IntAndFloat {
                        float_is_double,
                        int_offset: int_fields[0].0,
                        int_size,
                        float_offset: float_fields[0].0,
                    })
                }
            }
            _ => None,
        }
    }

    /// AAPCS64 homogeneous floating-point aggregate classification: a struct
    /// whose flattened members are 1-4 values of one float type (all float, all
    /// double or all long double) and nothing else. Returns `RiscvFloatClass::Hfa`.
    ///
    /// A union is homogeneous when every member is, with one base type, and
    /// counts as many members as its largest (AAPCS64 5.9.5, as clang's
    /// isHomogeneousAggregate): union { float a[2]; float b; } is an HFA of
    /// two floats, and so is a struct holding it. Packing does not matter,
    /// only that the size is exactly count * base (no padding).
    pub fn classify_hfa(&self, ctx: &dyn StructLayoutProvider) -> Option<RiscvFloatClass> {
        if self.size == 0 {
            return None;
        }
        let mut base = 0usize;
        let count = Self::hfa_members(&self.fields, self.is_union, &mut base, ctx)?;
        if !(1..=4).contains(&count) || self.size != count * base {
            return None;
        }
        Some(RiscvFloatClass::Hfa { count, elem_size: base })
    }

    /// The number of base-type members in a struct's or union's fields for
    /// the AAPCS64 homogeneous-aggregate rule, setting `base` to the base
    /// type's size the first time one is seen; None if not homogeneous.
    fn hfa_members(fields: &[StructFieldLayout], is_union: bool, base: &mut usize, ctx: &dyn StructLayoutProvider) -> Option<usize> {
        let mut total = 0usize;
        for field in fields {
            // Zero-width bitfields are padding only; any other is an integer.
            match field.bit_width {
                Some(0) => continue,
                Some(_) => return None,
                None => {}
            }
            let n = Self::hfa_type_members(&field.ty, base, ctx)?;
            total = if is_union { total.max(n) } else { total + n };
            if total > 4 {
                return None;
            }
        }
        Some(total)
    }

    fn hfa_type_members(ty: &CType, base: &mut usize, ctx: &dyn StructLayoutProvider) -> Option<usize> {
        let mut scalar = |size: usize, n: usize| {
            if *base == 0 {
                *base = size;
            }
            (*base == size).then_some(n)
        };
        match ty {
            CType::Float => scalar(4, 1),
            CType::Double => scalar(8, 1),
            // Binary128 on Linux: a base type of its own, in q registers.
            CType::LongDouble => scalar(if long_double_is_f64() { 8 } else { 16 }, 1),
            // A complex member counts as two members of its part type (AAPCS64 4.3.5).
            CType::ComplexFloat => scalar(4, 2),
            CType::ComplexDouble => scalar(8, 2),
            CType::ComplexLongDouble => scalar(if long_double_is_f64() { 8 } else { 16 }, 2),
            CType::Struct(key) | CType::Union(key) => {
                let layout = ctx.get_struct_layout(key)?;
                Self::hfa_members(&layout.fields, layout.is_union, base, ctx)
            }
            // Zero-length arrays (FAMs) are ignored.
            CType::Array(_, Some(0)) => Some(0),
            CType::Array(elem, Some(n)) => {
                let per = Self::hfa_type_members(elem, base, ctx)?;
                per.checked_mul(*n).filter(|&t| t <= 4)
            }
            _ => None,
        }
    }

    /// Recursively collect scalar float and int fields from a struct.
    /// Returns false if the struct contains unsupported field types (e.g., bitfields,
    /// empty arrays, complex types) that prevent FP classification.
    fn collect_riscv_fields(
        fields: &[StructFieldLayout],
        base_offset: usize,
        float_fields: &mut Vec<(usize, usize)>,
        int_fields: &mut Vec<(usize, usize)>,
        max_fields: usize,
        split_complex: bool,
        ctx: &dyn StructLayoutProvider,
    ) -> bool {
        // The float part size of a complex type taken as two members, if so.
        let complex_part = |ty: &CType| match ty {
            CType::ComplexFloat if split_complex => Some(4),
            CType::ComplexDouble if split_complex => Some(8),
            CType::ComplexLongDouble if split_complex && long_double_is_f64() => Some(8),
            _ => None,
        };
        for field in fields {
            // Skip zero-width bitfields (padding only)
            if field.bit_width == Some(0) {
                continue;
            }
            // Any bitfield prevents FP classification
            if field.bit_width.is_some() {
                return false;
            }
            let offset = base_offset + field.offset;
            match &field.ty {
                ty if complex_part(ty).is_some() => {
                    let part = complex_part(ty).unwrap_or(0);
                    float_fields.push((offset, part));
                    float_fields.push((offset + part, part));
                }
                CType::Float => {
                    float_fields.push((offset, 4));
                }
                CType::Double => {
                    float_fields.push((offset, 8));
                }
                CType::LongDouble if long_double_is_f64() => {
                    float_fields.push((offset, 8));
                }
                // Nested struct: recurse
                CType::Struct(key) | CType::Union(key) => {
                    if let Some(layout) = ctx.get_struct_layout(key) {
                        if layout.is_union {
                            // Unions break FP classification
                            return false;
                        }
                        if !Self::collect_riscv_fields(&layout.fields, offset, float_fields, int_fields, max_fields, split_complex, ctx) {
                            return false;
                        }
                    } else {
                        return false;
                    }
                }
                // Array: unroll elements
                CType::Array(elem_ty, Some(count)) => {
                    let elem_size = elem_ty.size();
                    if elem_size == 0 {
                        continue; // zero-size arrays (FAMs) are ignored
                    }
                    for i in 0..*count {
                        let elem_offset = offset + i * elem_size;
                        match elem_ty.as_ref() {
                            ty if complex_part(ty).is_some() => {
                                let part = complex_part(ty).unwrap_or(0);
                                float_fields.push((elem_offset, part));
                                float_fields.push((elem_offset + part, part));
                            }
                            CType::Float => float_fields.push((elem_offset, 4)),
                            CType::Double => float_fields.push((elem_offset, 8)),
                            CType::LongDouble if long_double_is_f64() => float_fields.push((elem_offset, 8)),
                            CType::Struct(key) | CType::Union(key) => {
                                if let Some(layout) = ctx.get_struct_layout(key) {
                                    if layout.is_union {
                                        return false;
                                    }
                                    if !Self::collect_riscv_fields(&layout.fields, elem_offset, float_fields, int_fields, max_fields, split_complex, ctx) {
                                        return false;
                                    }
                                } else {
                                    return false;
                                }
                            }
                            _ => {
                                let size = elem_ty.size();
                                if size > 0 {
                                    int_fields.push((elem_offset, size));
                                }
                            }
                        }
                    }
                }
                // Zero-size arrays or VLAs don't contribute
                CType::Array(_, None) => {}
                // All other scalar types: integer-class
                _ => {
                    let size = field.ty.size();
                    if size > 0 {
                        int_fields.push((offset, size));
                    }
                }
            }

            // Too many fields to classify (2 for RISC-V, 4 for an HFA)
            if float_fields.len() + int_fields.len() > max_fields {
                return false;
            }
            // If we have more than 1 int field, can't classify as FP
            if int_fields.len() > 1 {
                return false;
            }
        }
        true
    }

    /// Resolve which field index an initializer targets, given either a field designator
    /// or a positional index that skips unnamed bitfield fields.
    ///
    /// `designator_name`: If Some, look up the field by name.
    /// `current_idx`: The current positional index (used when no designator).
    ///
    /// Per C11 6.7.9p9, unnamed members of structure types do not participate in
    /// initialization. Anonymous struct/union members (empty name, no bit_width) DO
    /// participate. Unnamed bitfields (empty name, has bit_width) do NOT.
    ///
    /// Returns the resolved field index, or `None` if no valid field found.
    pub fn resolve_init_field_idx(&self, designator_name: Option<&str>, current_idx: usize, ctx: &dyn StructLayoutProvider) -> Option<usize> {
        match self.resolve_init_field(designator_name, current_idx, ctx) {
            Some(InitFieldResolution::Direct(idx)) => Some(idx),
            Some(InitFieldResolution::AnonymousMember { anon_field_idx, .. }) => Some(anon_field_idx),
            None => None,
        }
    }

    /// Resolve which field an initializer targets, with full info about anonymous members.
    ///
    /// When a designator name is found inside an anonymous struct/union member,
    /// returns `AnonymousMember` with the anonymous field's index and the inner name,
    /// allowing callers to drill into the anonymous member for proper initialization.
    pub fn resolve_init_field(&self, designator_name: Option<&str>, current_idx: usize, ctx: &dyn StructLayoutProvider) -> Option<InitFieldResolution> {
        if let Some(name) = designator_name {
            // First try direct field lookup
            if let Some(idx) = self.fields.iter().position(|f| f.name == name) {
                return Some(InitFieldResolution::Direct(idx));
            }
            // Search inside anonymous struct/union members
            for (idx, f) in self.fields.iter().enumerate() {
                // Anonymous members have empty name and no bit_width
                if !f.name.is_empty() || f.bit_width.is_some() {
                    continue;
                }
                match &f.ty {
                    CType::Struct(key) | CType::Union(key) => {
                        if Self::anon_member_contains_field_ctx(key, name, ctx) {
                            return Some(InitFieldResolution::AnonymousMember {
                                anon_field_idx: idx,
                                inner_name: name.to_string(),
                            });
                        }
                    }
                    _ => {}
                }
            }
            None
        } else {
            // Positional init: skip unnamed bitfields (empty name + has bit_width).
            // Anonymous struct/union members (empty name, no bit_width) still participate.
            let mut idx = current_idx;
            while idx < self.fields.len() {
                let f = &self.fields[idx];
                if f.name.is_empty() && f.bit_width.is_some() {
                    // Unnamed bitfield: skip it
                    idx += 1;
                } else {
                    return Some(InitFieldResolution::Direct(idx));
                }
            }
            None
        }
    }

    /// Check if an anonymous struct/union member (identified by layout key) contains
    /// a field with the given name, including recursively through nested anonymous members.
    fn anon_member_contains_field_ctx(key: &str, name: &str, ctx: &dyn StructLayoutProvider) -> bool {
        if let Some(layout) = ctx.get_struct_layout(key) {
            for f in &layout.fields {
                if f.name == name {
                    return true;
                }
                // Recurse into nested anonymous members
                if f.name.is_empty() {
                    match &f.ty {
                        CType::Struct(inner_key) | CType::Union(inner_key) => {
                            if Self::anon_member_contains_field_ctx(inner_key, name, ctx) {
                                return true;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        false
    }

    /// Look up a field by name, returning its offset and a clone of its type.
    /// Recursively searches anonymous struct/union members.
    pub fn field_offset(&self, name: &str, ctx: &dyn StructLayoutProvider) -> Option<(usize, CType)> {
        // First, try direct field lookup
        if let Some(f) = self.fields.iter().find(|f| f.name == name) {
            return Some((f.offset, f.ty.clone()));
        }
        // Then, search anonymous (unnamed) struct/union members recursively
        for f in &self.fields {
            if !f.name.is_empty() {
                continue;
            }
            let anon_key = match &f.ty {
                CType::Struct(key) | CType::Union(key) => key.clone(),
                _ => continue,
            };
            let anon_layout = match ctx.get_struct_layout(&anon_key) {
                Some(layout) => layout.clone(),
                None => continue,
            };
            // Check if the target field is directly in this anonymous member
            if let Some(inner_field) = anon_layout.fields.iter().find(|sf| sf.name == name) {
                // Compute offset within the anonymous struct/union
                let inner_offset = match &f.ty {
                    CType::Struct(_) => {
                        anon_layout.field_offset(name, ctx).map(|(o, _)| o).unwrap_or(0)
                    }
                    CType::Union(_) => 0, // all union fields at offset 0
                    _ => 0,
                };
                return Some((f.offset + inner_offset, inner_field.ty.clone()));
            }
            // Recurse into nested anonymous members
            if let Some((inner_offset, ty)) = anon_layout.field_offset(name, ctx) {
                return Some((f.offset + inner_offset, ty));
            }
        }
        None
    }

    /// Whether a field's base type was declared const, found as
    /// `field_offset` finds it. As in clang, `const` on an anonymous member
    /// (`const struct { int x; };`) does not reach the fields inside it.
    pub fn field_is_const(&self, name: &str, ctx: &dyn StructLayoutProvider) -> bool {
        if let Some(f) = self.fields.iter().find(|f| f.name == name) {
            return f.is_const;
        }
        for f in self.fields.iter().filter(|f| f.name.is_empty()) {
            let (CType::Struct(key) | CType::Union(key)) = &f.ty else { continue };
            let Some(anon) = ctx.get_struct_layout(key).cloned() else { continue };
            if anon.field_offset(name, ctx).is_some() {
                return anon.field_is_const(name, ctx);
            }
        }
        false
    }

    /// Whether a field, found as `field_offset` finds it, was declared
    /// volatile or sits inside an anonymous member that was.
    pub fn field_is_volatile(&self, name: &str, ctx: &dyn StructLayoutProvider) -> bool {
        if let Some(f) = self.fields.iter().find(|f| f.name == name) {
            return f.is_volatile;
        }
        for f in self.fields.iter().filter(|f| f.name.is_empty()) {
            let (CType::Struct(key) | CType::Union(key)) = &f.ty else { continue };
            let Some(anon) = ctx.get_struct_layout(key).cloned() else { continue };
            if anon.field_offset(name, ctx).is_some() {
                return f.is_volatile || anon.field_is_volatile(name, ctx);
            }
        }
        false
    }

    /// Look up a field by name, returning full layout info including bitfield details.
    pub fn field_layout(&self, name: &str) -> Option<&StructFieldLayout> {
        self.fields.iter().find(|f| f.name == name)
    }

    /// Look up a field by name, returning its offset, type, and optional bitfield info.
    /// Recursively searches anonymous struct/union members (unlike field_layout which
    /// only does flat lookup). This is needed so that bitfield metadata is not lost
    /// when accessing bitfields through anonymous struct/union members.
    pub fn field_offset_with_bitfield(
        &self,
        name: &str,
        ctx: &dyn StructLayoutProvider,
    ) -> Option<(usize, CType, Option<u32>, Option<u32>)> {
        // First, try direct field lookup
        if let Some(f) = self.fields.iter().find(|f| f.name == name) {
            return Some((f.offset, f.ty.clone(), f.bit_offset, f.bit_width));
        }
        // Then, search anonymous (unnamed) struct/union members recursively
        for f in &self.fields {
            if !f.name.is_empty() {
                continue;
            }
            let anon_key = match &f.ty {
                CType::Struct(key) | CType::Union(key) => key.clone(),
                _ => continue,
            };
            let anon_layout = match ctx.get_struct_layout(&anon_key) {
                Some(layout) => layout.clone(),
                None => continue,
            };
            if let Some((inner_offset, ty, bit_offset, bit_width)) =
                anon_layout.field_offset_with_bitfield(name, ctx)
            {
                return Some((f.offset + inner_offset, ty, bit_offset, bit_width));
            }
        }
        None
    }
}

/// Align `offset` up to the next multiple of `align`.
pub fn align_up(offset: usize, align: usize) -> usize {
    if align == 0 { return offset; }
    let mask = align - 1;
    match offset.checked_add(mask) {
        Some(v) => v & !mask,
        None => offset, // overflow: return offset unchanged
    }
}

impl std::fmt::Display for CType {
    /// Format a CType as its C-language type name (e.g., `int`, `unsigned long`,
    /// `char *`, `void (*)(int, double)`). Used in compiler diagnostics to show
    /// user-friendly type names instead of the Rust Debug representation.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CType::Void => write!(f, "void"),
            CType::Bool => write!(f, "_Bool"),
            CType::Char => write!(f, "char"),
            CType::SChar => write!(f, "signed char"),
            CType::UChar => write!(f, "unsigned char"),
            CType::Short => write!(f, "short"),
            CType::UShort => write!(f, "unsigned short"),
            CType::Int => write!(f, "int"),
            CType::UInt => write!(f, "unsigned int"),
            CType::Long => write!(f, "long"),
            CType::ULong => write!(f, "unsigned long"),
            CType::LongLong => write!(f, "long long"),
            CType::ULongLong => write!(f, "unsigned long long"),
            CType::Int128 => write!(f, "__int128"),
            CType::UInt128 => write!(f, "unsigned __int128"),
            CType::Float => write!(f, "float"),
            CType::Double => write!(f, "double"),
            CType::LongDouble => write!(f, "long double"),
            CType::ComplexFloat => write!(f, "_Complex float"),
            CType::ComplexDouble => write!(f, "_Complex double"),
            CType::ComplexLongDouble => write!(f, "_Complex long double"),
            CType::Pointer(inner, quals) => {
                let prefix = match quals.space {
                    AddressSpace::Default => "",
                    AddressSpace::SegGs => "__seg_gs ",
                    AddressSpace::SegFs => "__seg_fs ",
                };
                // Function pointer: void (*)(int) instead of void (*)(int) *
                if let CType::Function(ft) = inner.as_ref() {
                    write!(f, "{}", ft.return_type)?;
                    write!(f, " ({}*)(", prefix)?;
                    for (i, (param_ty, _)) in ft.params.iter().enumerate() {
                        if i > 0 {
                            write!(f, ", ")?;
                        }
                        write!(f, "{}", param_ty)?;
                    }
                    if ft.variadic {
                        if !ft.params.is_empty() {
                            write!(f, ", ")?;
                        }
                        write!(f, "...")?;
                    }
                    write!(f, ")")
                } else {
                    write!(f, "{}{} *", prefix, inner)
                }
            }
            CType::Array(inner, size) => {
                if let Some(n) = size {
                    write!(f, "{}[{}]", inner, n)
                } else {
                    write!(f, "{}[]", inner)
                }
            }
            CType::Function(ft) => {
                write!(f, "{} (", ft.return_type)?;
                for (i, (param_ty, _)) in ft.params.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", param_ty)?;
                }
                if ft.variadic {
                    if !ft.params.is_empty() {
                        write!(f, ", ")?;
                    }
                    write!(f, "...")?;
                }
                write!(f, ")")
            }
            CType::Struct(name) => {
                // Strip the "struct." prefix if present for cleaner display
                let display_name = name.strip_prefix("struct.").unwrap_or(name);
                if display_name.starts_with("__anon_struct_") {
                    write!(f, "struct <anonymous>")
                } else {
                    write!(f, "struct {}", display_name)
                }
            }
            CType::Union(name) => {
                // Strip the "union." or "struct." prefix if present
                let display_name = name.strip_prefix("union.")
                    .or_else(|| name.strip_prefix("struct."))
                    .unwrap_or(name);
                if display_name.starts_with("__anon_struct_") {
                    write!(f, "union <anonymous>")
                } else {
                    write!(f, "union {}", display_name)
                }
            }
            CType::Enum(e) => {
                if let Some(ref name) = e.name {
                    write!(f, "enum {}", name)
                } else {
                    write!(f, "enum <anonymous>")
                }
            }
            CType::Vector(elem, total_size) => {
                // GCC-style vector type display
                write!(f, "__attribute__((vector_size({}))) {}", total_size, elem)
            }
        }
    }
}

impl CType {
    /// Size in bytes, with struct/union layout lookup via context.
    /// Uses the thread-local target pointer size for target-dependent types
    /// (Long, Pointer, LongDouble).
    pub fn size_ctx(&self, ctx: &dyn StructLayoutProvider) -> usize {
        let ptr_sz = target_ptr_size();
        match self {
            CType::Void => 0,
            CType::Bool | CType::Char | CType::SChar | CType::UChar => 1,
            CType::Short | CType::UShort => 2,
            CType::Int | CType::UInt => 4,
            // ILP32: long = 4 bytes; LP64: long = 8 bytes
            CType::Long | CType::ULong => ptr_sz,
            CType::LongLong | CType::ULongLong => 8,
            CType::Int128 | CType::UInt128 => 16,
            CType::Float => 4,
            CType::Double => 8,
            // i686: long double is 12 bytes (80-bit x87 with 4 bytes padding)
            // x86-64: long double is 16 bytes (80-bit x87 with 6 bytes padding)
            // ARM/RISC-V: long double is 16 bytes (IEEE binary128)
            // Apple arm64: long double is IEEE double
            CType::LongDouble if long_double_is_f64() => 8,
            CType::LongDouble => if ptr_sz == 4 { 12 } else { 16 },
            CType::ComplexFloat => 8,     // 2 * sizeof(float)
            CType::ComplexDouble => 16,   // 2 * sizeof(double)
            CType::ComplexLongDouble => if ptr_sz == 4 { 24 } else { 32 },
            CType::Pointer(_, _) => ptr_sz,
            CType::Array(elem, Some(n)) => elem.size_ctx(ctx) * n,
            CType::Array(_, None) => ptr_sz, // incomplete array treated as pointer
            CType::Function(_) => ptr_sz, // function pointer size
            CType::Struct(key) | CType::Union(key) => {
                ctx.get_struct_layout(key).map(|l| l.size).unwrap_or(0)
            }
            CType::Enum(e) => e.packed_size(),
            CType::Vector(_, total_size) => *total_size,
        }
    }

    /// Alignment in bytes, with struct/union layout lookup via context.
    /// Uses the thread-local target pointer size for target-dependent types.
    pub fn align_ctx(&self, ctx: &dyn StructLayoutProvider) -> usize {
        let ptr_sz = target_ptr_size();
        match self {
            CType::Void => 1,
            CType::Bool | CType::Char | CType::SChar | CType::UChar => 1,
            CType::Short | CType::UShort => 2,
            CType::Int | CType::UInt => 4,
            // ILP32: long aligned to 4; LP64: long aligned to 8
            CType::Long | CType::ULong => ptr_sz,
            // i686: long long aligned to 4 (not 8!) per i386 System V ABI
            // LP64: long long aligned to 8
            CType::LongLong | CType::ULongLong => if ptr_sz == 4 { 4 } else { 8 },
            CType::Int128 | CType::UInt128 => if ptr_sz == 4 { 4 } else { 16 },
            CType::Float => 4,
            CType::Double => if ptr_sz == 4 { 4 } else { 8 },
            // i686: long double aligned to 4; LP64: aligned to 16
            CType::LongDouble if long_double_is_f64() => 8,
            CType::LongDouble => if ptr_sz == 4 { 4 } else { 16 },
            CType::ComplexFloat => 4,       // align of float component
            CType::ComplexDouble => if ptr_sz == 4 { 4 } else { 8 },
            CType::ComplexLongDouble => if ptr_sz == 4 { 4 } else { 16 },
            CType::Pointer(_, _) => ptr_sz,
            CType::Array(elem, _) => elem.align_ctx(ctx),
            CType::Function(_) => ptr_sz,
            CType::Struct(key) | CType::Union(key) => {
                ctx.get_struct_layout(key).map(|l| l.align).unwrap_or(1)
            }
            CType::Enum(e) => e.packed_size(),
            // GCC caps vector alignment at 16 bytes on x86-64
            CType::Vector(_, total_size) => (*total_size).min(16),
        }
    }

    /// Preferred (natural) alignment in bytes, as returned by GCC's __alignof__.
    /// On i686, this differs from align_ctx() for long long (8 vs 4) and double (8 vs 4).
    /// On LP64 targets, preferred == ABI alignment, so this returns the same as align_ctx().
    pub fn preferred_align_ctx(&self, ctx: &dyn StructLayoutProvider) -> usize {
        let ptr_sz = target_ptr_size();
        if ptr_sz != 4 {
            // On 64-bit targets, preferred == ABI alignment
            return self.align_ctx(ctx);
        }
        // On i686: long long and double have preferred alignment of 8
        match self {
            CType::LongLong | CType::ULongLong => 8,
            CType::Double => 8,
            CType::ComplexDouble => 8,
            _ => self.align_ctx(ctx),
        }
    }

    /// Size in bytes for non-struct/union types. For struct/union, returns 0.
    /// Use size_ctx() when you need accurate struct/union sizes.
    pub fn size(&self) -> usize {
        match self {
            CType::Struct(_) | CType::Union(_) => 0,
            _ => {
                // For non-struct/union types, we can use an empty provider
                let empty: FxHashMap<String, RcLayout> = FxHashMap::default();
                self.size_ctx(&empty)
            }
        }
    }


    /// An integer as wide as a pointer: a static initializer may give it an
    /// address constant.
    pub fn is_address_sized_integer(&self) -> bool {
        matches!(self, CType::Long | CType::ULong | CType::LongLong | CType::ULongLong)
            && self.size() == target_ptr_size()
    }

    pub fn is_integer(&self) -> bool {
        matches!(self, CType::Bool | CType::Char | CType::SChar | CType::UChar | CType::Short | CType::UShort |
                       CType::Int | CType::UInt | CType::Long | CType::ULong |
                       CType::LongLong | CType::ULongLong |
                       CType::Int128 | CType::UInt128 | CType::Enum(_))
    }

    pub fn is_signed(&self) -> bool {
        match self {
            CType::Char => !target_char_is_unsigned(),
            _ => matches!(self, CType::SChar | CType::Short | CType::Int | CType::Long | CType::LongLong | CType::Int128),
        }
    }

    /// The type of a signed one-byte value the compiler makes itself: plain
    /// char where that is signed, else signed char.
    pub fn signed_byte() -> CType {
        if target_char_is_unsigned() { CType::SChar } else { CType::Char }
    }

    /// The underlying C type of `wchar_t` (`unsigned int` on Linux AArch64, `int` elsewhere).
    pub fn wchar_type() -> CType {
        if target_wchar_is_unsigned() { CType::UInt } else { CType::Int }
    }

    /// Whether this is an enum type, or a pointer to or array of one.
    pub fn contains_enum(&self) -> bool {
        match self {
            CType::Enum(_) => true,
            CType::Pointer(inner, _) | CType::Array(inner, _) => inner.contains_enum(),
            _ => false,
        }
    }

    /// Whether this is a complex type (_Complex float/double/long double).
    pub fn is_complex(&self) -> bool {
        matches!(self, CType::ComplexFloat | CType::ComplexDouble | CType::ComplexLongDouble)
    }

    /// Whether this is a floating-point type (float, double, long double).
    pub fn is_floating(&self) -> bool {
        matches!(self, CType::Float | CType::Double | CType::LongDouble)
    }

    /// Whether this is an arithmetic type (integer, floating-point, or complex).
    pub fn is_arithmetic(&self) -> bool {
        self.is_integer() || self.is_floating() || self.is_complex()
    }

    /// Whether this is a GCC vector extension type.
    pub fn is_vector(&self) -> bool {
        matches!(self, CType::Vector(_, _))
    }

    /// For a vector type, returns (element_type, num_elements).
    /// Returns None for non-vector types.
    /// The type of a GCC vector comparison whose operands have this vector
    /// type: a vector of signed integers of the same lane size, each lane
    /// -1 where the comparison holds and 0 where it doesn't.
    pub fn vector_compare_result(&self) -> Option<CType> {
        let CType::Vector(elem, total_size) = self else { return None };
        let lane = match elem.size() {
            1 => CType::signed_byte(),
            2 => CType::Short,
            4 => CType::Int,
            8 => CType::Long,
            16 => CType::Int128,
            _ => return None,
        };
        Some(CType::Vector(Box::new(lane), *total_size))
    }

    pub fn vector_info(&self) -> Option<(&CType, usize)> {
        match self {
            CType::Vector(elem, total_size) => {
                let elem_size = elem.size();
                if elem_size > 0 {
                    Some((elem.as_ref(), total_size / elem_size))
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// Apply C integer promotion rules (C11 6.3.1.1):
    /// Types smaller than int are promoted to int (or unsigned int if int cannot
    /// represent all values, but for our targets int is 32-bit so Bool/Char/UChar/
    /// Short/UShort all fit in int).
    pub fn integer_promoted(&self) -> CType {
        match self {
            CType::Bool | CType::Char | CType::SChar | CType::UChar
            | CType::Short | CType::UShort => CType::Int,
            // An enum promotes as its underlying type.
            CType::Enum(e) => e.underlying_type().integer_promoted(),
            other => other.clone(),
        }
    }

    /// The type of `_Complex long double` on the current target. Apple arm64
    /// keeps it as `_Complex double`: only the real `long double` stays a
    /// distinct type there.
    pub fn complex_long_double() -> CType {
        if long_double_is_f64() { CType::ComplexDouble } else { CType::ComplexLongDouble }
    }

    /// Get the component type for a complex type (e.g., ComplexFloat -> Float).
    pub fn complex_component_type(&self) -> CType {
        match self {
            CType::ComplexFloat => CType::Float,
            CType::ComplexDouble => CType::Double,
            CType::ComplexLongDouble => CType::LongDouble,
            _ => self.clone(), // not complex, return self
        }
    }


    /// Whether this is an unsigned integer type.
    /// Used by usual arithmetic conversions (C11 6.3.1.8).
    pub fn is_unsigned(&self) -> bool {
        match self {
            CType::Char => target_char_is_unsigned(),
            _ => matches!(self, CType::Bool | CType::UChar | CType::UShort | CType::UInt
                | CType::ULong | CType::ULongLong | CType::UInt128),
        }
    }

    /// Integer conversion rank for C types (C11 6.3.1.1).
    /// Higher rank = larger type. Used by usual arithmetic conversions.
    pub fn integer_rank(&self) -> u32 {
        match self {
            CType::Bool => 0,
            CType::Char | CType::SChar | CType::UChar => 1,
            CType::Short | CType::UShort => 2,
            CType::Int | CType::UInt => 3,
            CType::Enum(e) => {
                // Enum rank follows its underlying type size
                match e.packed_size() {
                    1 => 1,
                    2 => 2,
                    8 => 5, // same rank as long long
                    _ => 3, // int
                }
            }
            CType::Long | CType::ULong => 4,
            CType::LongLong | CType::ULongLong => 5,
            CType::Int128 | CType::UInt128 => 6,
            _ => 3, // fallback to int rank for non-integer types
        }
    }

    /// Apply C "usual arithmetic conversions" (C11 6.3.1.8) to determine
    /// the common type of two operands in a binary arithmetic expression.
    ///
    /// When one operand is complex and the other is real, the corresponding
    /// real type of the complex is compared with the other operand's type to
    /// determine the wider type, and the result is the complex version.
    pub fn usual_arithmetic_conversion(lhs: &CType, rhs: &CType) -> CType {
        // Handle vector types per GCC vector extension semantics:
        // When one operand is a vector and the other is a scalar, the result
        // is the vector type. The scalar is implicitly splatted to all elements.
        if lhs.is_vector() {
            return lhs.clone();
        }
        if rhs.is_vector() {
            return rhs.clone();
        }

        // First apply integer promotions
        let l = lhs.integer_promoted();
        let r = rhs.integer_promoted();

        // Handle complex types per C11 6.3.1.8
        let l_complex = l.is_complex();
        let r_complex = r.is_complex();
        if l_complex || r_complex {
            let l_real_rank = match &l {
                CType::ComplexLongDouble | CType::LongDouble => 3,
                CType::ComplexDouble | CType::Double => 2,
                CType::ComplexFloat | CType::Float => 1,
                _ => 0,
            };
            let r_real_rank = match &r {
                CType::ComplexLongDouble | CType::LongDouble => 3,
                CType::ComplexDouble | CType::Double => 2,
                CType::ComplexFloat | CType::Float => 1,
                _ => 0,
            };
            let max_rank = l_real_rank.max(r_real_rank);
            return match max_rank {
                3 => CType::complex_long_double(),
                2 => CType::ComplexDouble,
                1 => CType::ComplexFloat,
                _ => {
                    if l_complex { l.clone() } else { r.clone() }
                }
            };
        }

        // Non-complex: standard type hierarchy
        if matches!(&l, CType::LongDouble) || matches!(&r, CType::LongDouble) {
            return CType::LongDouble;
        }
        if matches!(&l, CType::Double) || matches!(&r, CType::Double) {
            return CType::Double;
        }
        if matches!(&l, CType::Float) || matches!(&r, CType::Float) {
            return CType::Float;
        }

        // Both integer types after promotion: apply conversion rank rules
        let l_rank = l.integer_rank();
        let r_rank = r.integer_rank();
        let l_unsigned = l.is_unsigned();
        let r_unsigned = r.is_unsigned();

        if l_unsigned == r_unsigned {
            if l_rank >= r_rank { l } else { r }
        } else if l_unsigned && l_rank >= r_rank {
            l
        } else if r_unsigned && r_rank >= l_rank {
            r
        } else {
            // The signed type has higher rank. It is the result only if it can
            // represent every value of the unsigned one, so is wider: long long
            // and unsigned long are both 8 bytes on LP64, and give unsigned
            // long long (C11 6.3.1.8).
            let (signed, unsigned) = if l_unsigned { (r, l) } else { (l, r) };
            if signed.size() > unsigned.size() {
                signed
            } else {
                match signed {
                    CType::Int => CType::UInt,
                    CType::Long => CType::ULong,
                    CType::LongLong => CType::ULongLong,
                    CType::Int128 => CType::UInt128,
                    other => other,
                }
            }
        }
    }

    /// Compute the composite type for a conditional expression per C11 6.5.15.
    ///
    /// Rules:
    /// - Both arithmetic: usual arithmetic conversions
    /// - Both void: void
    /// - Both pointers with one being void*:
    ///   - If the void* branch is a null pointer constant, result is the other pointer type
    ///   - Otherwise, result is void* (C11 6.5.15p6)
    /// - Both struct/union: return the then-branch type (must be compatible)
    /// - Otherwise: return the then-branch type as fallback
    ///
    /// The `then_is_npc`/`else_is_npc` flags indicate whether each branch is a
    /// null pointer constant (per C11 6.3.2.3p3). This matters for the kernel's
    /// `__is_constexpr` macro which relies on `sizeof` of a conditional where
    /// one branch is `(void*)runtime_zero` (NOT an NPC → type is void*, sizeof 1)
    /// vs `(void*)constant_zero` (IS an NPC → type is int*, sizeof 4).
    /// The type of an operand's value once it is no longer an lvalue (C11
    /// 6.3.2.1): an array decays to a pointer to its element, a function
    /// to a pointer to it, and a pointer loses its own const.
    pub fn rvalue_converted(self) -> CType {
        match self {
            CType::Array(elem, _) => CType::Pointer(elem, AccessQuals::NONE),
            CType::Function(ft) => CType::Pointer(Box::new(CType::Function(ft)), AccessQuals::NONE),
            CType::Pointer(inner, quals) => CType::Pointer(inner, AccessQuals { pointer_const: false, ..quals }),
            other => other,
        }
    }

    pub fn conditional_composite_type(
        then_ct: Option<CType>,
        else_ct: Option<CType>,
        then_is_npc: bool,
        else_is_npc: bool,
    ) -> Option<CType> {
        // The operands are rvalues: `c ? a : 0` of an array is a pointer.
        let then_ct = then_ct.map(CType::rvalue_converted);
        let else_ct = else_ct.map(CType::rvalue_converted);
        match (then_ct, else_ct) {
            (Some(t), Some(e)) => {
                // Both void
                if matches!(&t, CType::Void) && matches!(&e, CType::Void) {
                    return Some(CType::Void);
                }
                // Both pointers: C11 6.5.15p6 rules
                if let (CType::Pointer(ref inner_t, _), CType::Pointer(ref inner_e, _)) = (&t, &e) {
                    let t_is_void = matches!(inner_t.as_ref(), CType::Void);
                    let e_is_void = matches!(inner_e.as_ref(), CType::Void);
                    if t_is_void && !e_is_void {
                        // then=void*, else=T*: if then is NPC, result is T*; else void*
                        return if then_is_npc { Some(e) } else { Some(t) };
                    }
                    if e_is_void && !t_is_void {
                        // then=T*, else=void*: if else is NPC, result is T*; else void*
                        return if else_is_npc { Some(t) } else { Some(e) };
                    }
                    return Some(t);
                }
                // One pointer, one integer 0 (null pointer constant)
                if let CType::Pointer(..) = &t {
                    if e.is_arithmetic() && else_is_npc {
                        return Some(t);
                    }
                }
                if let CType::Pointer(..) = &e {
                    if t.is_arithmetic() && then_is_npc {
                        return Some(e);
                    }
                }
                // Both arithmetic types: apply usual arithmetic conversions
                if t.is_arithmetic() && e.is_arithmetic() {
                    return Some(CType::usual_arithmetic_conversion(&t, &e));
                }
                // Fallback: then-branch type (structs, unions, etc.)
                Some(t)
            }
            (Some(t), None) => Some(t),
            (None, Some(e)) => Some(e),
            (None, None) => None,
        }
    }

    /// Whether this is a pointer type (including arrays which decay to pointers).
    pub fn is_pointer_like(&self) -> bool {
        matches!(self, CType::Pointer(_, _) | CType::Array(_, _))
    }

    /// Whether this is a function pointer type: Pointer(Function(_)).
    pub fn is_function_pointer(&self) -> bool {
        matches!(self, CType::Pointer(inner, _) if matches!(inner.as_ref(), CType::Function(_)))
    }

    /// Extract the FunctionType from a function pointer or function type.
    /// Handles up to two levels of pointer indirection (e.g., Pointer(Pointer(Function)))
    /// to support pointer-to-function-pointer types used in indirect call expressions.
    /// Returns None if this is not a function or function pointer type.
    pub fn get_function_type(&self) -> Option<&FunctionType> {
        match self {
            CType::Function(ft) => Some(ft),
            CType::Pointer(inner, _) => match inner.as_ref() {
                CType::Function(ft) => Some(ft),
                CType::Pointer(inner2, _) => match inner2.as_ref() {
                    CType::Function(ft) => Some(ft),
                    _ => None,
                },
                _ => None,
            },
            _ => None,
        }
    }


    /// Extract the return type from a function pointer CType.
    ///
    /// Handles these CType shapes:
    ///   1. Pointer(Function(ft))           -> ft.return_type
    ///   2. Pointer(Pointer(Function(ft)))   -> ft.return_type (ptr-to-func-ptr)
    ///   3. Function(ft)                     -> ft.return_type (bare function type)
    ///   4. Pointer(X) where X is not Function -> X (typedef lost Function node)
    ///
    /// The `strict` flag controls behavior for case 4 and non-matching cases:
    ///   - strict=true: returns None (used when only real function pointers are wanted)
    ///   - strict=false: returns Some(X) (used when typedef fallback is acceptable)
    pub fn func_ptr_return_type(&self, strict: bool) -> Option<CType> {
        match self {
            CType::Pointer(inner, _) => match inner.as_ref() {
                CType::Function(ft) => Some(ft.return_type.clone()),
                CType::Pointer(inner2, _) => match inner2.as_ref() {
                    CType::Function(ft) => Some(ft.return_type.clone()),
                    _ => if strict { None } else { Some(inner.as_ref().clone()) },
                },
                other => if strict { None } else { Some(other.clone()) },
            },
            CType::Function(ft) => Some(ft.return_type.clone()),
            _ => None,
        }
    }

    /// Whether this is a struct or union type.
    pub fn is_struct_or_union(&self) -> bool {
        matches!(self, CType::Struct(_) | CType::Union(_))
    }
}

/// IR-level types (simpler than C types).
/// Signed and unsigned variants are tracked separately so that the backend
/// can choose sign-extension vs zero-extension appropriately.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IrType {
    I8,
    I16,
    I32,
    I64,
    I128,
    U8,
    U16,
    U32,
    U64,
    U128,
    F32,
    F64,
    /// 128-bit floating point (long double on AArch64/RISC-V, 80-bit extended on x86-64).
    /// Computation is done in F64 precision; this type exists to ensure correct
    /// ABI handling (16-byte storage, proper variadic argument passing, va_arg).
    F128,
    Ptr,
    Void,
}

impl IrType {
    pub fn size(&self) -> usize {
        match self {
            IrType::I8 | IrType::U8 => 1,
            IrType::I16 | IrType::U16 => 2,
            IrType::I32 | IrType::U32 => 4,
            IrType::I64 | IrType::U64 => 8,
            IrType::Ptr => target_ptr_size(),
            IrType::I128 | IrType::U128 => 16,
            IrType::F32 => 4,
            IrType::F64 => 8,
            // i686: F128 (long double) is 12 bytes (80-bit x87 + 2 bytes padding)
            // LP64: F128 is 16 bytes
            IrType::F128 => if target_is_32bit() { 12 } else { 16 },
            IrType::Void => 0,
        }
    }

    /// Alignment in bytes. On i686, some types have alignment smaller than size
    /// (e.g. F128/long double is 12 bytes but aligned to 4, I64/U64 aligned to 4).
    pub fn align(&self) -> usize {
        if target_is_32bit() {
            match self {
                IrType::Void => 1,
                IrType::I8 | IrType::U8 => 1,
                IrType::I16 | IrType::U16 => 2,
                IrType::I32 | IrType::U32 => 4,
                // i686 System V ABI: long long aligned to 4
                IrType::I64 | IrType::U64 => 4,
                IrType::Ptr => 4,
                // i686: i128 aligned to 4
                IrType::I128 | IrType::U128 => 4,
                IrType::F32 => 4,
                // i686: double aligned to 4
                IrType::F64 => 4,
                // i686: long double (80-bit x87, 12 bytes) aligned to 4
                IrType::F128 => 4,
            }
        } else {
            match self {
                IrType::Void => 1,
                other => other.size().max(1),
            }
        }
    }

    /// Whether this is an unsigned integer type.
    pub fn is_unsigned(&self) -> bool {
        matches!(self, IrType::U8 | IrType::U16 | IrType::U32 | IrType::U64 | IrType::U128)
    }

    /// Whether this is a signed integer type.
    pub fn is_signed(&self) -> bool {
        matches!(self, IrType::I8 | IrType::I16 | IrType::I32 | IrType::I64 | IrType::I128)
    }

    /// Whether this is any integer type (signed or unsigned).
    pub fn is_integer(&self) -> bool {
        self.is_signed() || self.is_unsigned()
    }

    /// Whether this is a floating-point type (F32, F64, or F128).
    /// F128 (long double) is included because at computation level it is treated
    /// as F64 (stored in D registers), with 16-byte storage for ABI correctness.
    pub fn is_float(&self) -> bool {
        matches!(self, IrType::F32 | IrType::F64 | IrType::F128)
    }

    /// Whether this is a long double type (F128).
    /// Long double values are computed as F64 but stored as 16 bytes for ABI correctness.
    pub fn is_long_double(&self) -> bool {
        matches!(self, IrType::F128)
    }

    /// Whether this is a 128-bit integer type (I128 or U128).
    pub fn is_128bit(&self) -> bool {
        matches!(self, IrType::I128 | IrType::U128)
    }

    /// Get the unsigned counterpart of this type.
    pub fn to_unsigned(self) -> Self {
        match self {
            IrType::I8 => IrType::U8,
            IrType::I16 => IrType::U16,
            IrType::I32 => IrType::U32,
            IrType::I64 => IrType::U64,
            IrType::I128 => IrType::U128,
            other => other,
        }
    }

    /// Truncate an i64 value to this type's width, applying sign/zero extension
    /// back to i64. Used for case-value truncation in switch statements.
    /// Types wider than 32 bits (and non-integer types) return the value unchanged.
    pub fn truncate_i64(&self, val: i64) -> i64 {
        match self {
            IrType::I8 => val as i8 as i64,
            IrType::U8 => val as u8 as i64,
            IrType::I16 => val as i16 as i64,
            IrType::U16 => val as u16 as i64,
            IrType::I32 => val as i32 as i64,
            IrType::U32 => val as u32 as i64,
            _ => val,
        }
    }

    pub fn from_ctype(ct: &CType) -> Self {
        let is_32bit = target_is_32bit();
        match ct {
            CType::Void => IrType::Void,
            CType::Bool => IrType::U8,
            CType::Char if target_char_is_unsigned() => IrType::U8,
            CType::Char | CType::SChar => IrType::I8,
            CType::UChar => IrType::U8,
            CType::Short => IrType::I16,
            CType::UShort => IrType::U16,
            CType::Int => IrType::I32,
            CType::Enum(e) => {
                // Map enum to IR type based on its computed size.
                // For non-packed enums with 64-bit values, packed_size() returns 8.
                match e.packed_size() {
                    1 => IrType::I8,
                    2 => IrType::I16,
                    8 => {
                        // 64-bit enums: check signedness
                        if e.variants.iter().any(|(_, v)| *v < 0) {
                            IrType::I64
                        } else {
                            IrType::U64
                        }
                    }
                    _ => {
                        // 4-byte enum: unsigned unless some value is negative
                        // (as underlying_type).
                        if e.variants.iter().any(|(_, v)| *v < 0) || e.variants.is_empty() {
                            IrType::I32
                        } else {
                            IrType::U32
                        }
                    }
                }
            }
            CType::UInt => IrType::U32,
            // ILP32: long = 32-bit; LP64: long = 64-bit
            CType::Long => if is_32bit { IrType::I32 } else { IrType::I64 },
            CType::ULong => if is_32bit { IrType::U32 } else { IrType::U64 },
            CType::LongLong => IrType::I64,
            CType::ULongLong => IrType::U64,
            CType::Int128 => IrType::I128,
            CType::UInt128 => IrType::U128,
            CType::Float => IrType::F32,
            CType::Double => IrType::F64,
            CType::LongDouble if long_double_is_f64() => IrType::F64,
            CType::LongDouble => IrType::F128,
            // Complex types are handled as aggregate (pointer to stack slot)
            CType::ComplexFloat | CType::ComplexDouble | CType::ComplexLongDouble => IrType::Ptr,
            CType::Pointer(_, _) | CType::Array(_, _) | CType::Function(_) => IrType::Ptr,
            CType::Struct(_) | CType::Union(_) => IrType::Ptr,
            // Vectors are treated as aggregate types (pointer to stack slot)
            CType::Vector(_, _) => IrType::Ptr,
        }
    }
}
