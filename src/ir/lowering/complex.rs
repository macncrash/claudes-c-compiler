//! Complex number lowering: handles _Complex type operations.
//!
//! Complex types (_Complex float, _Complex double, _Complex long double) are
//! represented in IR as stack-allocated pairs of floats: {real, imag}.
//! A complex value is always passed around as a pointer to this pair.
//!
//! Layout:
//!   - _Complex float:       [f32 real, f32 imag] = 8 bytes, align 4
//!   - _Complex double:      [f64 real, f64 imag] = 16 bytes, align 8
//!   - _Complex long double: [f128 real, f128 imag] = 32 bytes, align 16 (x86-64)
//!     24 bytes, align 4  (i686)

use crate::common::types::AliasClass;
use crate::frontend::parser::ast::{BinOp, Expr, UnaryOp};
use crate::ir::reexports::{
    CallInfo,
    GlobalInit,
    Instruction,
    IrBinOp,
    IrCmpOp,
    IrConst,
    IrUnaryOp,
    Operand,
    Terminator,
    Value,
};
use crate::common::types::{AddressSpace, IrType, CType};
use super::lower::Lowerer;

impl Lowerer {
    /// Get the IR float type for a complex type's component.
    pub(super) fn complex_component_ir_type(ctype: &CType) -> IrType {
        match ctype {
            CType::ComplexFloat => IrType::F32,
            CType::ComplexDouble => IrType::F64,
            CType::ComplexLongDouble => IrType::F128,
            _ => IrType::F64, // fallback
        }
    }

    /// Get the component size in bytes for a complex type.
    /// On i686, long double is 12 bytes (80-bit x87 padded to 12); on x86-64 it's 16 bytes.
    pub(super) fn complex_component_size(ctype: &CType) -> usize {
        use crate::common::types::target_is_32bit;
        match ctype {
            CType::ComplexFloat => 4,
            CType::ComplexDouble => 8,
            CType::ComplexLongDouble => if target_is_32bit() { 12 } else { 16 },
            _ => 8,
        }
    }

    /// Convert a complex value (given as a pointer to {real, imag}) to _Bool.
    /// Returns (real != 0) || (imag != 0) per C11 6.3.1.2.
    pub(super) fn lower_complex_to_bool(&mut self, ptr: Value, ctype: &CType) -> Operand {
        let real = self.load_complex_real(ptr, ctype);
        let imag = self.load_complex_imag(ptr, ctype);
        let comp_ty = Self::complex_component_ir_type(ctype);
        let zero = Self::complex_zero(comp_ty);
        let real_nz = self.emit_cmp_val(IrCmpOp::Ne, real, zero, comp_ty);
        let imag_nz = self.emit_cmp_val(IrCmpOp::Ne, imag, zero, comp_ty);
        let result = self.emit_binop_val(IrBinOp::Or, Operand::Value(real_nz), Operand::Value(imag_nz), crate::common::types::target_int_ir_type());
        Operand::Value(result)
    }

    /// Get the zero constant for a complex component type.
    pub(super) fn complex_zero(comp_ty: IrType) -> Operand {
        match comp_ty {
            IrType::F32 => Operand::Const(IrConst::F32(0.0)),
            IrType::F128 => Operand::Const(IrConst::long_double(0.0)),
            _ => Operand::Const(IrConst::F64(0.0)),
        }
    }

    /// Allocate stack space for a complex value and return the alloca pointer.
    pub(super) fn alloca_complex(&mut self, ctype: &CType) -> Value {
        let size = ctype.size();
        let alloca = self.fresh_value();
        self.emit(Instruction::Alloca {
            dest: alloca,
            ty: IrType::Ptr,
            size,
            align: 0,
            volatile: false,
        });
        alloca
    }

    /// Store a complex value (real, imag) into an alloca.
    pub(super) fn store_complex_parts(&mut self, ptr: Value, real: Operand, imag: Operand, ctype: &CType) {
        let comp_ty = Self::complex_component_ir_type(ctype);
        let comp_size = Self::complex_component_size(ctype);

        // Store real part at offset 0
        self.emit(Instruction::Store {
            val: real,
            ptr,
            ty: comp_ty,
            seg_override: AddressSpace::Default,
            volatile: false, alias: AliasClass::ANY
        });

        // Store imag part at offset comp_size
        let imag_ptr = self.fresh_value();
        self.emit(Instruction::GetElementPtr {
            dest: imag_ptr,
            base: ptr,
            offset: Operand::Const(IrConst::ptr_int(comp_size as i64)),
            ty: IrType::I8, // byte offset
        });
        self.emit(Instruction::Store { val: imag, ptr: imag_ptr, ty: comp_ty,
         seg_override: AddressSpace::Default, volatile: false, alias: AliasClass::ANY });
    }

    /// Load the real part of a complex value from a pointer.
    pub(super) fn load_complex_real(&mut self, ptr: Value, ctype: &CType) -> Operand {
        let comp_ty = Self::complex_component_ir_type(ctype);
        let dest = self.fresh_value();
        self.emit(Instruction::Load {
            dest,
            ptr,
            ty: comp_ty,
            seg_override: AddressSpace::Default,
            volatile: false, alias: AliasClass::ANY
        });
        Operand::Value(dest)
    }

    /// Load the imaginary part of a complex value from a pointer.
    pub(super) fn load_complex_imag(&mut self, ptr: Value, ctype: &CType) -> Operand {
        let comp_ty = Self::complex_component_ir_type(ctype);
        let comp_size = Self::complex_component_size(ctype);
        let imag_ptr = self.fresh_value();
        self.emit(Instruction::GetElementPtr {
            dest: imag_ptr,
            base: ptr,
            offset: Operand::Const(IrConst::ptr_int(comp_size as i64)),
            ty: IrType::I8,
        });
        let dest = self.fresh_value();
        self.emit(Instruction::Load {
            dest,
            ptr: imag_ptr,
            ty: comp_ty,
            seg_override: AddressSpace::Default,
            volatile: false, alias: AliasClass::ANY
        });
        Operand::Value(dest)
    }

    /// Lower an imaginary literal to a complex value on the stack.
    /// Creates {0.0, val} and returns a pointer to it.
    pub(super) fn lower_imaginary_literal(&mut self, val: f64, ctype: &CType) -> Operand {
        let alloca = self.alloca_complex(ctype);
        let comp_ty = Self::complex_component_ir_type(ctype);
        let zero = match comp_ty {
            IrType::F32 => Operand::Const(IrConst::F32(0.0)),
            IrType::F128 => Operand::Const(IrConst::long_double(0.0)),
            _ => Operand::Const(IrConst::F64(0.0)),
        };
        let imag_val = match comp_ty {
            IrType::F32 => Operand::Const(IrConst::F32(val as f32)),
            IrType::F128 => Operand::Const(IrConst::long_double(val)),
            _ => Operand::Const(IrConst::F64(val)),
        };
        self.store_complex_parts(alloca, zero, imag_val, ctype);
        Operand::Value(alloca)
    }

    /// Lower a long double imaginary literal, preserving full x87 precision bytes.
    pub(super) fn lower_imaginary_literal_ld(&mut self, val: f64, bytes: &[u8; 16], ctype: &CType) -> Operand {
        let alloca = self.alloca_complex(ctype);
        let zero = Operand::Const(IrConst::long_double(0.0));
        let imag_val = Operand::Const(IrConst::long_double_with_bytes(val, *bytes));
        self.store_complex_parts(alloca, zero, imag_val, ctype);
        Operand::Value(alloca)
    }

    /// Lower __real__ expr - extract real part of a complex expression.
    pub(super) fn lower_complex_real_part(&mut self, inner: &Expr) -> Operand {
        let inner_ctype = self.expr_ctype(inner);
        if inner_ctype.is_complex() {
            let ptr = self.lower_expr(inner);
            let ptr_val = self.operand_to_value(ptr);
            self.load_complex_real(ptr_val, &inner_ctype)
        } else {
            // __real__ on a non-complex value just returns the value
            self.lower_expr(inner)
        }
    }

    /// Lower __imag__ expr - extract imaginary part of a complex expression.
    pub(super) fn lower_complex_imag_part(&mut self, inner: &Expr) -> Operand {
        let inner_ctype = self.expr_ctype(inner);
        if inner_ctype.is_complex() {
            let ptr = self.lower_expr(inner);
            let ptr_val = self.operand_to_value(ptr);
            self.load_complex_imag(ptr_val, &inner_ctype)
        } else {
            // __imag__ on a non-complex value returns 0
            let ir_ty = self.get_expr_type(inner);
            if ir_ty.is_float() {
                match ir_ty {
                    IrType::F32 => Operand::Const(IrConst::F32(0.0)),
                    IrType::F128 => Operand::Const(IrConst::long_double(0.0)),
                    _ => Operand::Const(IrConst::F64(0.0)),
                }
            } else {
                Operand::Const(IrConst::ptr_int(0))
            }
        }
    }

    /// Lower a componentwise complex binary operation (add or sub).
    /// Both real and imaginary parts use the same `op`:
    ///   add: (a+bi) + (c+di) = (a+c) + (b+d)i
    ///   sub: (a+bi) - (c+di) = (a-c) + (b-d)i
    fn lower_complex_componentwise_binop(&mut self, op: IrBinOp, lhs_ptr: Value, rhs_ptr: Value, ctype: &CType) -> Operand {
        let comp_ty = Self::complex_component_ir_type(ctype);

        let lr = self.load_complex_real(lhs_ptr, ctype);
        let li = self.load_complex_imag(lhs_ptr, ctype);
        let rr = self.load_complex_real(rhs_ptr, ctype);
        let ri = self.load_complex_imag(rhs_ptr, ctype);

        let real_result = self.emit_binop_val(op, lr, rr, comp_ty);
        let imag_result = self.emit_binop_val(op, li, ri, comp_ty);

        let result = self.alloca_complex(ctype);
        self.store_complex_parts(result, Operand::Value(real_result), Operand::Value(imag_result), ctype);
        Operand::Value(result)
    }

    /// Lower complex addition: (a+bi) + (c+di) = (a+c) + (b+d)i
    pub(super) fn lower_complex_add(&mut self, lhs_ptr: Value, rhs_ptr: Value, ctype: &CType) -> Operand {
        self.lower_complex_componentwise_binop(IrBinOp::Add, lhs_ptr, rhs_ptr, ctype)
    }

    /// Lower complex subtraction: (a+bi) - (c+di) = (a-c) + (b-d)i
    pub(super) fn lower_complex_sub(&mut self, lhs_ptr: Value, rhs_ptr: Value, ctype: &CType) -> Operand {
        self.lower_complex_componentwise_binop(IrBinOp::Sub, lhs_ptr, rhs_ptr, ctype)
    }

    /// Lower real - complex: real - (c+di) = (real-c) + (-d)i
    /// Uses negation for the imaginary part instead of 0.0-d to preserve
    /// IEEE 754 negative zero: -(+0.0) = -0.0, but +0.0 - (+0.0) = +0.0.
    pub(super) fn lower_real_minus_complex(&mut self, real_val: Operand, real_type: &CType, rhs_ptr: Value, ctype: &CType) -> Operand {
        let comp_ty = Self::complex_component_ir_type(ctype);

        // Cast the real scalar to the component type
        let real_ir = IrType::from_ctype(real_type);
        let converted_real = if real_ir != comp_ty {
            let dest = self.emit_cast_val(real_val, real_ir, comp_ty);
            Operand::Value(dest)
        } else {
            real_val
        };

        let rr = self.load_complex_real(rhs_ptr, ctype);
        let ri = self.load_complex_imag(rhs_ptr, ctype);

        // real_part = real - rhs_real
        let real_result = self.emit_binop_val(IrBinOp::Sub, converted_real, rr, comp_ty);
        // imag_part = -rhs_imag (not 0.0 - rhs_imag)
        let neg_i = self.fresh_value();
        self.emit(Instruction::UnaryOp { dest: neg_i, op: IrUnaryOp::Neg, src: ri, ty: comp_ty });

        let result = self.alloca_complex(ctype);
        self.store_complex_parts(result, Operand::Value(real_result), Operand::Value(neg_i), ctype);
        Operand::Value(result)
    }

    /// One complex operand and one real (C11 Annex G.5.1, as clang and GCC
    /// do): the real is not made x+0i, which would change signed zeros
    /// (-0.0 + 0.0 is +0.0, and a product's terms add -0.0 and +0.0):
    /// x + (a+bi) = (x+a) + bi, (a+bi) - x = (a-x) + bi, x * (a+bi) =
    /// xa + xbi, (a+bi) / x = a/x + (b/x)i. Real - complex has its own
    /// lowering; real / complex stays a complex division. None for those.
    pub(super) fn lower_complex_real_op(&mut self, op: &BinOp, cptr: Value, real_val: Operand, real_type: &CType,
                                        ctype: &CType, real_on_left: bool) -> Option<Operand> {
        let ir_op = match (op, real_on_left) {
            (BinOp::Add, _) => IrBinOp::Add,
            (BinOp::Sub, false) => IrBinOp::Sub,
            (BinOp::Mul, _) => IrBinOp::Mul,
            (BinOp::Div, false) => IrBinOp::SDiv,
            _ => return None,
        };
        let comp_ty = Self::complex_component_ir_type(ctype);
        let real_ir = IrType::from_ctype(real_type);
        let x = if real_ir != comp_ty {
            Operand::Value(self.emit_cast_val(real_val, real_ir, comp_ty))
        } else {
            real_val
        };
        let a = self.load_complex_real(cptr, ctype);
        let b = self.load_complex_imag(cptr, ctype);
        let pair = |l: Operand, r: Operand| if real_on_left { (r, l) } else { (l, r) };
        let (l, r) = pair(a, x);
        let re = Operand::Value(self.emit_binop_val(ir_op, l, r, comp_ty));
        let im = if matches!(ir_op, IrBinOp::Mul | IrBinOp::SDiv) {
            let (l, r) = pair(b, x);
            Operand::Value(self.emit_binop_val(ir_op, l, r, comp_ty))
        } else {
            b
        };
        let result = self.alloca_complex(ctype);
        self.store_complex_parts(result, re, im, ctype);
        Some(Operand::Value(result))
    }

    /// Lower complex multiplication: (a+bi)(c+di) = (ac-bd) + (ad+bc)i
    pub(super) fn lower_complex_mul(&mut self, lhs_ptr: Value, rhs_ptr: Value, ctype: &CType) -> Operand {
        let comp_ty = Self::complex_component_ir_type(ctype);

        let a = self.load_complex_real(lhs_ptr, ctype);
        let b = self.load_complex_imag(lhs_ptr, ctype);
        let c = self.load_complex_real(rhs_ptr, ctype);
        let d = self.load_complex_imag(rhs_ptr, ctype);

        // ac
        let ac = self.emit_binop_val(IrBinOp::Mul, a, c, comp_ty);
        // bd
        let bd = self.emit_binop_val(IrBinOp::Mul, b, d, comp_ty);
        // ad
        let ad = self.emit_binop_val(IrBinOp::Mul, a, d, comp_ty);
        // bc
        let bc = self.emit_binop_val(IrBinOp::Mul, b, c, comp_ty);

        // real = ac - bd
        let real = self.emit_binop_val(IrBinOp::Sub, Operand::Value(ac), Operand::Value(bd), comp_ty);
        // imag = ad + bc
        let imag = self.emit_binop_val(IrBinOp::Add, Operand::Value(ad), Operand::Value(bc), comp_ty);

        let result = self.alloca_complex(ctype);
        self.store_complex_parts(result, Operand::Value(real), Operand::Value(imag), ctype);

        // Annex G (G.5.1): when both parts are NaN, an infinite operand may
        // still make the product infinite. __muldc3 / __mulsc3 work that
        // out, as clang and gcc call them; only then, so the common case
        // stays inline.
        if let Some((name, helper_ct, ret_ty)) = self.complex_helper("mul", comp_ty) {
            let (slow, check_imag, join) = (self.fresh_label(), self.fresh_label(), self.fresh_label());
            let real_nan = self.emit_cmp_val(IrCmpOp::Ne, Operand::Value(real), Operand::Value(real), comp_ty);
            self.terminate(Terminator::CondBranch { cond: Operand::Value(real_nan), true_label: check_imag, false_label: join });
            self.start_block(check_imag);
            let imag_nan = self.emit_cmp_val(IrCmpOp::Ne, Operand::Value(imag), Operand::Value(imag), comp_ty);
            self.terminate(Terminator::CondBranch { cond: Operand::Value(imag_nan), true_label: slow, false_label: join });
            self.start_block(slow);
            let fixed = self.call_complex_helper(&name, &helper_ct, ret_ty, comp_ty, [a, b, c, d]);
            let (re, im) = (self.load_complex_real(fixed, ctype), self.load_complex_imag(fixed, ctype));
            self.store_complex_parts(result, re, im, ctype);
            self.terminate(Terminator::Branch(join));
            self.start_block(join);
        }
        Operand::Value(result)
    }

    /// The libgcc / compiler-rt routine for complex `op` ("mul" or "div")
    /// on components of `comp_ty`, with the complex type whose return
    /// handle_complex_return reads and the call's IR return type; None where
    /// the result comes back in memory (i686 double) or for long double.
    fn complex_helper(&self, op: &str, comp_ty: IrType) -> Option<(String, CType, IrType)> {
        match comp_ty {
            IrType::F64 if self.decomposes_complex_double() => Some((format!("__{}dc3", op), CType::ComplexDouble, IrType::F64)),
            IrType::F32 => {
                let ret = if self.uses_packed_complex_float() {
                    IrType::F64 // x86-64: both parts packed in xmm0
                } else if !self.decomposes_complex_float() {
                    IrType::I64 // i686: in eax:edx
                } else {
                    IrType::F32 // s0/s1, fa0/fa1
                };
                Some((format!("__{}sc3", op), CType::ComplexFloat, ret))
            }
            _ => None,
        }
    }

    /// Call `name(a, b, c, d)`, returning a pointer to its complex result.
    fn call_complex_helper(&mut self, name: &str, ct: &CType, ret_ty: IrType, comp_ty: IrType, args: [Operand; 4]) -> Value {
        let dest = self.fresh_value();
        self.emit(Instruction::Call {
            func: name.to_string(),
            info: CallInfo {
                dest: Some(dest),
                args: args.to_vec(),
                arg_types: vec![comp_ty; 4],
                return_type: ret_ty,
                is_variadic: false,
                num_fixed_args: 4,
                struct_arg_sizes: vec![None; 4],
                struct_arg_aligns: vec![None; 4],
                struct_arg_classes: vec![Vec::new(); 4],
                struct_arg_riscv_float_classes: vec![None; 4],
                is_sret: false,
                is_fastcall: false,
                ret_eightbyte_classes: Vec::new(),
            },
        });
        match self.handle_complex_return(dest, ct) {
            Some(Operand::Value(p)) => p,
            _ => unreachable!("complex_helper only names types handle_complex_return stores"),
        }
    }

    /// Lower complex division. Where the target has it, __divdc3 / __divsc3
    /// as clang and gcc call: scaled so c² + d² neither overflows nor
    /// underflows, and with Annex G's infinities and zeros (G.5.1).
    /// Otherwise ((ac+bd) + (bc-ad)i) / (c²+d²).
    pub(super) fn lower_complex_div(&mut self, lhs_ptr: Value, rhs_ptr: Value, ctype: &CType) -> Operand {
        let comp_ty = Self::complex_component_ir_type(ctype);

        let a = self.load_complex_real(lhs_ptr, ctype);
        let b = self.load_complex_imag(lhs_ptr, ctype);
        let c = self.load_complex_real(rhs_ptr, ctype);
        let d = self.load_complex_imag(rhs_ptr, ctype);
        if let Some((name, helper_ct, ret_ty)) = self.complex_helper("div", comp_ty) {
            let q = self.call_complex_helper(&name, &helper_ct, ret_ty, comp_ty, [a, b, c, d]);
            let (re, im) = (self.load_complex_real(q, ctype), self.load_complex_imag(q, ctype));
            let result = self.alloca_complex(ctype);
            self.store_complex_parts(result, re, im, ctype);
            return Operand::Value(result);
        }

        // denom = c*c + d*d
        let cc = self.emit_binop_val(IrBinOp::Mul, c, c, comp_ty);
        let dd = self.emit_binop_val(IrBinOp::Mul, d, d, comp_ty);
        let denom = self.emit_binop_val(IrBinOp::Add, Operand::Value(cc), Operand::Value(dd), comp_ty);

        // real_num = a*c + b*d
        let ac = self.emit_binop_val(IrBinOp::Mul, a, c, comp_ty);
        let bd = self.emit_binop_val(IrBinOp::Mul, b, d, comp_ty);
        let real_num = self.emit_binop_val(IrBinOp::Add, Operand::Value(ac), Operand::Value(bd), comp_ty);

        // imag_num = b*c - a*d
        let bc = self.emit_binop_val(IrBinOp::Mul, b, c, comp_ty);
        let ad = self.emit_binop_val(IrBinOp::Mul, a, d, comp_ty);
        let imag_num = self.emit_binop_val(IrBinOp::Sub, Operand::Value(bc), Operand::Value(ad), comp_ty);

        // real = real_num / denom, imag = imag_num / denom
        let real = self.emit_binop_val(IrBinOp::SDiv, Operand::Value(real_num), Operand::Value(denom), comp_ty);
        let imag = self.emit_binop_val(IrBinOp::SDiv, Operand::Value(imag_num), Operand::Value(denom), comp_ty);

        let result = self.alloca_complex(ctype);
        self.store_complex_parts(result, Operand::Value(real), Operand::Value(imag), ctype);
        Operand::Value(result)
    }

    /// Lower complex negation: -(a+bi) = (-a) + (-b)i
    pub(super) fn lower_complex_neg(&mut self, ptr: Value, ctype: &CType) -> Operand {
        let comp_ty = Self::complex_component_ir_type(ctype);

        let r = self.load_complex_real(ptr, ctype);
        let i = self.load_complex_imag(ptr, ctype);

        let neg_r = self.fresh_value();
        self.emit(Instruction::UnaryOp { dest: neg_r, op: IrUnaryOp::Neg, src: r, ty: comp_ty });
        let neg_i = self.fresh_value();
        self.emit(Instruction::UnaryOp { dest: neg_i, op: IrUnaryOp::Neg, src: i, ty: comp_ty });

        let result = self.alloca_complex(ctype);
        self.store_complex_parts(result, Operand::Value(neg_r), Operand::Value(neg_i), ctype);
        Operand::Value(result)
    }

    /// Lower complex conjugate: conj(a+bi) = a + (-b)i
    pub(super) fn lower_complex_conj(&mut self, inner: &Expr) -> Operand {
        let inner_ctype = self.expr_ctype(inner);
        if inner_ctype.is_complex() {
            let ptr = self.lower_expr(inner);
            let ptr_val = self.operand_to_value(ptr);
            let comp_ty = Self::complex_component_ir_type(&inner_ctype);

            let r = self.load_complex_real(ptr_val, &inner_ctype);
            let i = self.load_complex_imag(ptr_val, &inner_ctype);

            let neg_i = self.fresh_value();
            self.emit(Instruction::UnaryOp { dest: neg_i, op: IrUnaryOp::Neg, src: i, ty: comp_ty });

            let result = self.alloca_complex(&inner_ctype);
            self.store_complex_parts(result, r, Operand::Value(neg_i), &inner_ctype);
            Operand::Value(result)
        } else {
            // conj on a non-complex value just returns the value
            self.lower_expr(inner)
        }
    }

    /// Create a complex value from a real scalar (real part = scalar, imag = 0).
    pub(super) fn real_to_complex(&mut self, real_val: Operand, real_type: &CType, complex_type: &CType) -> Operand {
        let real_ir = IrType::from_ctype(real_type);
        self.scalar_to_complex(real_val, real_ir, complex_type)
    }

    /// Create a complex value from a scalar given its IR type (real part = scalar, imag = 0).
    /// This is preferred over real_to_complex when the CType may be inaccurate (e.g., for
    /// function calls where expr_ctype may not correctly resolve the return type).
    pub(super) fn scalar_to_complex(&mut self, real_val: Operand, src_ir_ty: IrType, complex_type: &CType) -> Operand {
        let comp_ty = Self::complex_component_ir_type(complex_type);
        let zero = match comp_ty {
            IrType::F32 => Operand::Const(IrConst::F32(0.0)),
            IrType::F128 => Operand::Const(IrConst::long_double(0.0)),
            _ => Operand::Const(IrConst::F64(0.0)),
        };

        // Convert the real value to the component type if needed
        let converted_real = if src_ir_ty != comp_ty {
            let dest = self.emit_cast_val(real_val, src_ir_ty, comp_ty);
            Operand::Value(dest)
        } else {
            real_val
        };

        let result = self.alloca_complex(complex_type);
        self.store_complex_parts(result, converted_real, zero, complex_type);
        Operand::Value(result)
    }

    /// Convert a complex value from one complex type to another (e.g., ComplexFloat -> ComplexDouble).
    pub(super) fn complex_to_complex(&mut self, ptr: Value, from_type: &CType, to_type: &CType) -> Operand {
        let from_comp = Self::complex_component_ir_type(from_type);
        let to_comp = Self::complex_component_ir_type(to_type);

        let r = self.load_complex_real(ptr, from_type);
        let i = self.load_complex_imag(ptr, from_type);

        let conv_r = if from_comp != to_comp {
            let dest = self.emit_cast_val(r, from_comp, to_comp);
            Operand::Value(dest)
        } else {
            r
        };
        let conv_i = if from_comp != to_comp {
            let dest = self.emit_cast_val(i, from_comp, to_comp);
            Operand::Value(dest)
        } else {
            i
        };

        let result = self.alloca_complex(to_type);
        self.store_complex_parts(result, conv_r, conv_i, to_type);
        Operand::Value(result)
    }

    /// Determine the CType of an expression, with complex-type-aware overrides.
    ///
    /// Delegates to `get_expr_ctype` for most expressions, but adds handling for
    /// complex-specific patterns that `get_expr_ctype` doesn't cover:
    /// - `__builtin_complex`: return type depends on argument type
    /// - `conj/conjf/conjl`: return type matches argument, not function signature
    /// - Arithmetic on complex operands: uses `common_complex_type` for promotion
    /// - Conditionals with complex branches: complex-aware type resolution
    pub(super) fn expr_ctype(&self, expr: &Expr) -> CType {
        // Handle complex-specific cases that get_expr_ctype doesn't cover
        match expr {
            Expr::BinaryOp(BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div
                | BinOp::Mod | BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor
                | BinOp::Shl | BinOp::Shr, lhs, rhs, _) => {
                // Operands sema typed as plain integers or reals are neither
                // vectors nor complex, so need no walk: one at every level of a
                // sum of n terms made n^2 steps (20,000 terms, over 15 seconds).
                let plain = |e: &Expr| self.lookup_sema_expr_type(e)
                    .is_some_and(|t| t.is_integer() || t.is_floating());
                if plain(lhs) && plain(rhs) {
                    return self.get_expr_ctype(expr).unwrap_or(CType::Int);
                }
                let lt = self.expr_ctype(lhs);
                let rt = self.expr_ctype(rhs);
                // GCC vector extensions: if either operand is a vector, result is that vector type
                if lt.is_vector() {
                    return lt;
                }
                if rt.is_vector() {
                    return rt;
                }
                if lt.is_complex() || rt.is_complex() {
                    return self.common_complex_type(&lt, &rt);
                }
                // Fall through to get_expr_ctype for non-complex/non-vector arithmetic
            }
            Expr::FunctionCall(callee, args, _) => {
                if let Expr::Identifier(name, _) = callee.as_ref() {
                    // __builtin_complex returns complex type based on argument types
                    if name == "__builtin_complex" {
                        if let Some(first_arg) = args.first() {
                            let arg_ct = self.expr_ctype(first_arg);
                            return match arg_ct {
                                CType::Float => CType::ComplexFloat,
                                CType::LongDouble => CType::complex_long_double(),
                                _ => CType::ComplexDouble,
                            };
                        }
                        return CType::ComplexDouble;
                    }
                    // conj/conjf/conjl preserve the argument's complex type, but
                    // the registered function signature always says ComplexDouble.
                    if matches!(name.as_str(), "conj" | "conjf" | "conjl"
                        | "__builtin_conj" | "__builtin_conjf" | "__builtin_conjl") {
                        if let Some(first_arg) = args.first() {
                            let arg_ct = self.expr_ctype(first_arg);
                            if arg_ct.is_complex() {
                                return arg_ct;
                            }
                        }
                    }
                }
                // Fall through to get_expr_ctype for other function calls
            }
            Expr::Conditional(_, then_expr, else_expr, _) => {
                let then_ct = self.expr_ctype(then_expr);
                let else_ct = self.expr_ctype(else_expr);
                if then_ct.is_complex() || else_ct.is_complex() {
                    return self.common_complex_type(&then_ct, &else_ct);
                }
                // Fall through to get_expr_ctype for non-complex conditionals
            }
            Expr::GnuConditional(cond, else_expr, _) => {
                let cond_ct = self.expr_ctype(cond);
                let else_ct = self.expr_ctype(else_expr);
                if cond_ct.is_complex() || else_ct.is_complex() {
                    return self.common_complex_type(&cond_ct, &else_ct);
                }
                // Fall through to get_expr_ctype for non-complex conditionals
            }
            _ => {}
        }
        // Delegate to the general-purpose CType inference (lowerer + sema fallback)
        self.get_expr_ctype(expr).unwrap_or(CType::Int)
    }

    /// Determine the common complex type for binary operations.
    /// Per C11 6.3.1.8: integer types rank below float in the type hierarchy,
    /// so they adopt the complex type of the other operand rather than forcing
    /// promotion to ComplexDouble.
    pub(super) fn common_complex_type(&self, a: &CType, b: &CType) -> CType {
        // Per C11 6.3.1.8: if one operand is complex and the other is real/integer,
        // the result type is determined by the "usual arithmetic conversions" applied
        // to the real type of the complex operand and the type of the other operand.
        // Integer types smaller than double don't force promotion to ComplexDouble;
        // instead, the result keeps the complex type unless the other operand is wider.
        let rank_of = |ct: &CType| -> u8 {
            match ct {
                CType::ComplexLongDouble | CType::LongDouble => 3,
                CType::ComplexDouble | CType::Double => 2,
                CType::ComplexFloat | CType::Float => 1,
                // Integer types: C standard says integer types convert to double
                // when combined with a complex type that is double or wider,
                // but when combined with complex float, they convert to float.
                // However, long long / unsigned long may exceed float precision.
                // For simplicity and correctness with most tests, we use the
                // C rule: "the corresponding real type of the complex" wins unless
                // the real operand has higher floating rank.
                CType::Long | CType::ULong | CType::LongLong | CType::ULongLong => 0,
                _ => 0, // char, short, int, uint -> rank 0 (no floating rank)
            }
        };

        let a_rank = rank_of(a);
        let b_rank = rank_of(b);

        // Result complex type is the wider of the two ranks.
        // If one is complex and the other is integer (rank 0), the complex type wins.
        let max_rank = a_rank.max(b_rank);
        match max_rank {
            3 => CType::complex_long_double(),
            2 => CType::ComplexDouble,
            1 => CType::ComplexFloat,
            _ => {
                // Both are integer types - promote to ComplexDouble (C default)
                // But check if one is already complex
                if a.is_complex() { return a.clone(); }
                if b.is_complex() { return b.clone(); }
                CType::ComplexDouble
            }
        }
    }

    /// Convert a value to a complex type, handling both real-to-complex and complex-to-complex.
    pub(super) fn convert_to_complex(&mut self, val: Operand, from_type: &CType, to_type: &CType) -> Operand {
        if from_type.is_complex() {
            if from_type == to_type {
                val
            } else {
                let ptr = self.operand_to_value(val);
                self.complex_to_complex(ptr, from_type, to_type)
            }
        } else {
            // Real to complex
            self.real_to_complex(val, from_type, to_type)
        }
    }

    /// Lower assignment to a complex variable.
    pub(super) fn lower_complex_assign(&mut self, lhs: &Expr, rhs: &Expr, lhs_ct: &CType) -> Operand {
        let rhs_ct = self.expr_ctype(rhs);
        let rhs_val = self.lower_expr(rhs);

        // Convert RHS to the LHS complex type
        let rhs_complex = if rhs_ct.is_complex() {
            if rhs_ct == *lhs_ct {
                rhs_val
            } else {
                self.convert_to_complex(rhs_val, &rhs_ct, lhs_ct)
            }
        } else {
            // Real value -> complex
            self.real_to_complex(rhs_val, &rhs_ct, lhs_ct)
        };

        // Get LHS pointer
        let lhs_ptr = self.lower_complex_lvalue(lhs);

        // Copy real and imag parts from rhs to lhs
        let rhs_ptr = self.operand_to_value(rhs_complex);
        let comp_size = Self::complex_component_size(lhs_ct);
        let total_size = comp_size * 2;
        self.emit(Instruction::Memcpy {
            dest: lhs_ptr,
            src: rhs_ptr,
            size: total_size,
        });

        // Return the lhs pointer
        Operand::Value(lhs_ptr)
    }

    /// Get the lvalue (address) of a complex expression for assignment purposes.
    pub(super) fn lower_complex_lvalue(&mut self, expr: &Expr) -> Value {
        match expr {
            Expr::Identifier(name, _) => {
                // Look up in locals
                if let Some(info) = self.func_state.as_ref().and_then(|fs| fs.locals.get(name).cloned()) {
                    if let Some(global_name) = info.static_global_name {
                        let addr = self.fresh_value();
                        self.emit(Instruction::GlobalAddr { dest: addr, name: global_name });
                        return addr;
                    }
                    return info.alloca;
                }
                // Check static locals
                if let Some(mangled) = self.func_state.as_ref().and_then(|fs| fs.static_local_names.get(name).cloned()) {
                    let addr = self.fresh_value();
                    self.emit(Instruction::GlobalAddr { dest: addr, name: mangled });
                    return addr;
                }
                // Global
                let addr = self.fresh_value();
                let sym = self.resolve_var_asm_label(name);
                self.emit(Instruction::GlobalAddr { dest: addr, name: sym });
                addr
            }
            Expr::Deref(inner, _) => {
                let ptr = self.lower_expr(inner);
                self.operand_to_value(ptr)
            }
            Expr::ArraySubscript(base, index, _) => {
                let base_val = self.lower_expr(base);
                let idx_val = self.lower_expr(index);
                let ct = self.expr_ctype(expr);
                let elem_size = self.resolve_ctype_size(&ct);
                let scaled = self.scale_index(idx_val, elem_size);
                
                self.emit_binop_val(IrBinOp::Add, base_val, scaled, crate::common::types::target_int_ir_type())
            }
            Expr::MemberAccess(base, field, _) => {
                // Get base struct address and add field offset
                let base_ct = self.expr_ctype(base);
                if let CType::Struct(ref key) | CType::Union(ref key) = base_ct {
                    let field_offset = {
                        let layouts = self.types.borrow_struct_layouts();
                        layouts.get(&**key)
                            .and_then(|layout| layout.field_offset(field, &*layouts))
                            .map(|(offset, _)| offset)
                    };
                    if let Some(offset) = field_offset {
                        let base_ptr = self.lower_complex_lvalue(base);
                        if offset == 0 {
                            return base_ptr;
                        }
                        let dest = self.fresh_value();
                        self.emit(Instruction::GetElementPtr {
                            dest, base: base_ptr,
                            offset: Operand::Const(IrConst::ptr_int(offset as i64)),
                            ty: IrType::I8,
                        });
                        return dest;
                    }
                }
                // Fallback
                let val = self.lower_expr(expr);
                self.operand_to_value(val)
            }
            Expr::PointerMemberAccess(base, field, _) => {
                let base_val = self.lower_expr(base);
                let base_ptr = self.operand_to_value(base_val);
                let base_ct = self.expr_ctype(base);
                if let CType::Pointer(ref inner, _) = base_ct {
                    if let CType::Struct(ref key) | CType::Union(ref key) = **inner {
                        let field_offset = {
                            let layouts = self.types.borrow_struct_layouts();
                            layouts.get(&**key)
                                .and_then(|layout| layout.field_offset(field, &*layouts))
                                .map(|(offset, _)| offset)
                        };
                        if let Some(offset) = field_offset {
                            if offset == 0 {
                                return base_ptr;
                            }
                            let dest = self.fresh_value();
                            self.emit(Instruction::GetElementPtr {
                                dest, base: base_ptr,
                                offset: Operand::Const(IrConst::ptr_int(offset as i64)),
                                ty: IrType::I8,
                            });
                            return dest;
                        }
                    }
                }
                base_ptr
            }
            _ => {
                // Fallback: treat expression result as pointer
                let val = self.lower_expr(expr);
                self.operand_to_value(val)
            }
        }
    }

    /// Lower complex equality/inequality comparison.
    /// Two complex numbers are equal iff both real and imaginary parts are equal.
    pub(super) fn lower_complex_comparison(&mut self, op: &BinOp, lhs: &Expr, rhs: &Expr, lhs_ct: &CType, rhs_ct: &CType) -> Operand {
        let result_ct = self.common_complex_type(lhs_ct, rhs_ct);
        let comp_ty = Self::complex_component_ir_type(&result_ct);

        // Lower and convert both to common complex type
        let lhs_val = self.lower_expr(lhs);
        let rhs_val = self.lower_expr(rhs);
        let lhs_complex = self.convert_to_complex(lhs_val, lhs_ct, &result_ct);
        let rhs_complex = self.convert_to_complex(rhs_val, rhs_ct, &result_ct);
        let lhs_ptr = self.operand_to_value(lhs_complex);
        let rhs_ptr = self.operand_to_value(rhs_complex);

        // Compare real parts
        let lr = self.load_complex_real(lhs_ptr, &result_ct);
        let rr = self.load_complex_real(rhs_ptr, &result_ct);
        let real_eq = self.emit_cmp_val(IrCmpOp::Eq, lr, rr, comp_ty);

        // Compare imag parts
        let li = self.load_complex_imag(lhs_ptr, &result_ct);
        let ri = self.load_complex_imag(rhs_ptr, &result_ct);
        let imag_eq = self.emit_cmp_val(IrCmpOp::Eq, li, ri, comp_ty);

        // Combine: both must be equal for == (either not equal for !=)
        let int_ty = crate::common::types::target_int_ir_type();
        let result = match op {
            BinOp::Eq => {
                self.emit_binop_val(IrBinOp::And, Operand::Value(real_eq), Operand::Value(imag_eq), int_ty)
            }
            BinOp::Ne => {
                // a != b iff !(a.re == b.re && a.im == b.im)
                let both_eq = self.emit_binop_val(IrBinOp::And, Operand::Value(real_eq), Operand::Value(imag_eq), int_ty);
                self.emit_cmp_val(IrCmpOp::Eq, Operand::Value(both_eq), Operand::Const(IrConst::ptr_int(0)), int_ty)
            }
            _ => unreachable!("complex comparison only supports Eq/Ne, got: {:?}", op),
        };
        Operand::Value(result)
    }

    /// Evaluate a complex expression for global initialization.
    /// Returns a GlobalInit::Array with [real, imag] constant values.
    pub(super) fn eval_complex_global_init(&self, expr: &Expr, target_ctype: &CType) -> Option<GlobalInit> {
        let (real, imag) = self.eval_complex_const(expr)?;
        match target_ctype {
            CType::ComplexFloat => Some(GlobalInit::Array(vec![
                IrConst::F32(real as f32),
                IrConst::F32(imag as f32),
            ])),
            CType::ComplexLongDouble => Some(GlobalInit::Array(vec![
                IrConst::long_double(real),
                IrConst::long_double(imag),
            ])),
            _ => Some(GlobalInit::Array(vec![
                IrConst::F64(real),
                IrConst::F64(imag),
            ])),
        }
    }

    /// Public wrapper for eval_complex_const, used by global_init for complex array elements.
    pub(super) fn eval_complex_const_public(&self, expr: &Expr) -> Option<(f64, f64)> {
        self.eval_complex_const(expr)
    }

    /// Try to evaluate a complex constant expression, returning (real, imag) as f64.
    fn eval_complex_const(&self, expr: &Expr) -> Option<(f64, f64)> {
        let (re, im) = self.eval_complex_parts(expr)?;
        Some((re, im.unwrap_or(0.0)))
    }

    /// The value of a constant expression as a real part and, if it is
    /// complex, an imaginary part. A real operand stays real (C11 Annex G):
    /// `-1.0` converted to complex is (-1, +0), not -(1, 0) = (-1, -0), and
    /// a real times a complex scales both parts without 0 * d terms.
    fn eval_complex_parts(&self, expr: &Expr) -> Option<(f64, Option<f64>)> {
        match expr {
            // Imaginary literals: 4.0i -> (0, 4.0)
            Expr::ImaginaryLiteral(val, _) => Some((0.0, Some(*val))),
            Expr::ImaginaryLiteralF32(val, _) => Some((0.0, Some(*val))),
            Expr::ImaginaryLiteralLongDouble(val, _, _) => Some((0.0, Some(*val))),
            Expr::BinaryOp(BinOp::Add, lhs, rhs, _) => {
                let (a, ai) = self.eval_complex_parts(lhs)?;
                let (b, bi) = self.eval_complex_parts(rhs)?;
                let im = match (ai, bi) {
                    (Some(x), Some(y)) => Some(x + y),
                    (Some(x), None) | (None, Some(x)) => Some(x),
                    (None, None) => None,
                };
                Some((a + b, im))
            }
            Expr::BinaryOp(BinOp::Sub, lhs, rhs, _) => {
                let (a, ai) = self.eval_complex_parts(lhs)?;
                let (b, bi) = self.eval_complex_parts(rhs)?;
                let im = match (ai, bi) {
                    (Some(x), Some(y)) => Some(x - y),
                    (Some(x), None) => Some(x),
                    (None, Some(y)) => Some(-y),
                    (None, None) => None,
                };
                Some((a - b, im))
            }
            Expr::BinaryOp(BinOp::Mul, lhs, rhs, _) => {
                let (a, ai) = self.eval_complex_parts(lhs)?;
                let (b, bi) = self.eval_complex_parts(rhs)?;
                Some(match (ai, bi) {
                    // (a+xi)(b+yi), as __muldc3 computes it at run time.
                    (Some(x), Some(y)) => {
                        let (re, im) = annex_g_mul(a, x, b, y);
                        (re, Some(im))
                    }
                    (Some(x), None) => (a * b, Some(x * b)),
                    (None, Some(y)) => (a * b, Some(a * y)),
                    (None, None) => (a * b, None),
                })
            }
            // Once fell through to the real evaluator, which gave 0: a
            // static (2+3i)/(4-1i) was 0 + 0i.
            Expr::BinaryOp(BinOp::Div, lhs, rhs, _) => {
                let (a, ai) = self.eval_complex_parts(lhs)?;
                let (b, bi) = self.eval_complex_parts(rhs)?;
                Some(match (ai, bi) {
                    // Both real: the real evaluator's division (3 / 2 is 1).
                    (None, None) => (self.eval_const_expr(expr)?.to_f64()?, None),
                    // A real divisor divides each part (Annex G).
                    (Some(x), None) => (a / b, Some(x / b)),
                    (ai, Some(y)) => {
                        let (re, im) = annex_g_div(a, ai.unwrap_or(0.0), b, y);
                        (re, Some(im))
                    }
                })
            }
            Expr::UnaryOp(UnaryOp::Neg, inner, _) => {
                let (a, ai) = self.eval_complex_parts(inner)?;
                Some((-a, ai.map(|x| -x)))
            }
            Expr::UnaryOp(UnaryOp::Plus, inner, _) => self.eval_complex_parts(inner),
            // These too fell through to the real evaluator and gave 0.
            // ~ on a complex value is its conjugate (GNU); on an integer, ~.
            Expr::UnaryOp(UnaryOp::BitNot, inner, _) => match self.eval_complex_parts(inner)? {
                (a, Some(x)) => Some((a, Some(-x))),
                (_, None) => Some((self.eval_const_expr(expr)?.to_f64()?, None)),
            },
            Expr::Conditional(cond, then_e, else_e, _) => {
                let taken = if self.eval_const_expr(cond)?.is_nonzero() { then_e } else { else_e };
                self.eval_complex_parts(taken)
            }
            Expr::GnuConditional(cond, else_e, _) => {
                let (a, ai) = self.eval_complex_parts(cond)?;
                if a != 0.0 || ai.is_some_and(|x| x != 0.0) { Some((a, ai)) } else { self.eval_complex_parts(else_e) }
            }
            Expr::FunctionCall(func, args, _)
                if matches!(func.as_ref(), Expr::Identifier(n, _) if n == "__builtin_complex") && args.len() == 2 =>
            {
                let re = self.eval_const_expr(&args[0])?.to_f64()?;
                let im = self.eval_const_expr(&args[1])?.to_f64()?;
                Some((re, Some(im)))
            }
            // == and != compare both parts; the result is an int.
            Expr::BinaryOp(op @ (BinOp::Eq | BinOp::Ne), lhs, rhs, _)
                if self.expr_ctype(lhs).is_complex() || self.expr_ctype(rhs).is_complex() =>
            {
                let (a, ai) = self.eval_complex_parts(lhs)?;
                let (b, bi) = self.eval_complex_parts(rhs)?;
                let eq = a == b && ai.unwrap_or(0.0) == bi.unwrap_or(0.0);
                Some((if eq == (*op == BinOp::Eq) { 1.0 } else { 0.0 }, None))
            }
            // A cast to a complex type gives a real value a +0 imaginary
            // part; one to a real type drops the imaginary part.
            Expr::Cast(ts, inner, _) => {
                let (a, ai) = self.eval_complex_parts(inner)?;
                if self.type_spec_to_ctype(ts).is_complex() {
                    Some((a, Some(ai.unwrap_or(0.0))))
                } else {
                    Some((a, None))
                }
            }
            _ => {
                let f = self.eval_const_expr(expr)?.to_f64()?;
                Some((f, None))
            }
        }
    }

    /// AArch64: the class marking the real half of a complex value split into
    /// two FP arguments. A complex value is an HFA of two members (AAPCS64
    /// C.3): both halves go in FP registers, or both on the stack and no
    /// later argument takes an FP register. `classify_args_core` reads it on
    /// a scalar argument; no struct size goes with it.
    pub(super) fn complex_pair_class(&self, comp_ty: IrType) -> Option<crate::common::types::RiscvFloatClass> {
        (self.target == crate::backend::Target::Aarch64)
            .then(|| crate::common::types::RiscvFloatClass::Hfa { count: 2, elem_size: comp_ty.size() })
    }

    /// Decompose complex arguments at a call site for ABI compliance.
    /// Replaces complex double/float pointer arguments with (real, imag) pairs.
    /// ABI conventions:
    /// - _Complex float on x86-64: pack two F32 into one F64 (one XMM register)
    /// - _Complex float on RISC-V variadic: pack two F32 into one I64 (one GP register)
    /// - _Complex float on ARM: decompose to 2 separate F32 values
    /// - _Complex float on RISC-V non-variadic: decompose to 2 separate F32 values
    /// - _Complex double: decompose to 2 F64 values (all platforms)
    /// - _Complex long double: keep as pointer (passed on stack)
    pub(super) fn decompose_complex_call_args(
        &mut self,
        arg_vals: &mut Vec<Operand>,
        arg_types: &mut Vec<IrType>,
        struct_arg_sizes: &mut Vec<Option<usize>>,
        struct_arg_aligns: &mut Vec<Option<usize>>,
        struct_arg_classes: &mut Vec<Vec<crate::common::types::EightbyteClass>>,
        struct_arg_float_classes: &mut Vec<Option<crate::common::types::RiscvFloatClass>>,
        param_ctypes: &Option<Vec<CType>>,
        args: &[Expr],
        is_variadic_call: bool,
    ) {
        let pctypes = match param_ctypes {
            Some(ref ct) => ct.clone(),
            None => {
                // No param type info available - try to infer from expressions
                args.iter().map(|a| self.expr_ctype(a)).collect()
            }
        };
        let n_fixed_params = param_ctypes.as_ref().map_or(0, |v| v.len());

        let uses_packed_cf = self.uses_packed_complex_float();
        let packs_cf_variadic = self.packs_complex_float_variadic();
        let mut new_vals = Vec::with_capacity(arg_vals.len() * 2);
        let mut new_types = Vec::with_capacity(arg_types.len() * 2);
        let mut new_struct_sizes = Vec::with_capacity(struct_arg_sizes.len() * 2);
        let mut new_struct_aligns = Vec::with_capacity(struct_arg_aligns.len() * 2);
        let mut new_struct_classes: Vec<Vec<crate::common::types::EightbyteClass>> = Vec::with_capacity(struct_arg_classes.len() * 2);
        // Kept in step with the arguments: a later HFA's class must stay with it.
        let mut new_float_classes = Vec::with_capacity(struct_arg_float_classes.len() * 2);

        for (i, (val, ty)) in arg_vals.iter().zip(arg_types.iter()).enumerate() {
            let ctype = pctypes.get(i);
            // Is this arg beyond the fixed params (i.e., a variadic argument)?
            let is_variadic_arg = is_variadic_call && i >= n_fixed_params;

            let is_complex_float = match ctype {
                Some(CType::ComplexFloat) => true,
                None => {
                    *ty == IrType::Ptr && i < args.len() && matches!(self.expr_ctype(&args[i]), CType::ComplexFloat)
                }
                _ => false,
            };

            // Check for ComplexFloat with packed convention:
            // - x86-64: always pack (2xF32 into 1xF64 in XMM register)
            // - RISC-V variadic: pack (2xF32 into 1xI64 in GP register)
            let should_pack = is_complex_float && (uses_packed_cf || (packs_cf_variadic && is_variadic_arg));

            if should_pack {
                let ptr = self.operand_to_value(*val);
                let packed = self.fresh_value();
                if packs_cf_variadic && is_variadic_arg && !uses_packed_cf {
                    // RISC-V variadic: load as I64 (two packed F32s in one GP register)
                    self.emit(Instruction::Load { dest: packed, ptr, ty: IrType::I64 , seg_override: AddressSpace::Default, volatile: false, alias: AliasClass::ANY });
                    new_vals.push(Operand::Value(packed));
                    new_types.push(IrType::I64);
                } else {
                    // x86-64: load as F64 (two packed F32s in one XMM register)
                    self.emit(Instruction::Load { dest: packed, ptr, ty: IrType::F64 , seg_override: AddressSpace::Default, volatile: false, alias: AliasClass::ANY });
                    new_vals.push(Operand::Value(packed));
                    new_types.push(IrType::F64);
                }
                new_struct_sizes.push(None); // packed scalar, not a struct
                new_struct_aligns.push(None);
                new_struct_classes.push(Vec::new());
                new_float_classes.push(None);
                continue;
            }

            // On 64-bit targets, complex types are decomposed into (real, imag) scalar pairs:
            // - ComplexFloat: decomposed on ARM/RISC-V (not x86-64 where it's packed)
            // - ComplexDouble: decomposed on ARM/RISC-V (not x86-64, see below)
            // - ComplexLongDouble: only decomposed on ARM64 (HFA in Q regs)
            // On i686, no complex types are decomposed (all passed as structs on the stack).
            //
            // On x86-64, _Complex double is NOT decomposed into two F64 args because the
            // SysV ABI treats it as a [Sse, Sse] two-eightbyte argument that must be passed
            // entirely in registers or entirely on the stack. Decomposing would break the
            // atomic register allocation check. Instead, it's passed as a 16-byte struct-like
            // argument, which classify_sysv_struct handles correctly.
            let decomposes_cld = self.decomposes_complex_long_double();
            let decomposes_cd = self.decomposes_complex_double();
            let decomposes_cf = self.decomposes_complex_float();
            let is_x86_64 = self.target == crate::backend::Target::X86_64;

            let resolved_ctype = ctype.cloned().unwrap_or_else(|| {
                if *ty == IrType::Ptr && i < args.len() { self.expr_ctype(&args[i]) } else { CType::Int }
            });

            // On x86-64, don't decompose _Complex double - pass as 16-byte struct [Sse, Sse]
            let is_complex_double = matches!(resolved_ctype, CType::ComplexDouble);
            if is_x86_64 && is_complex_double {
                // Pass as a struct-like 16-byte [Sse, Sse] argument
                new_vals.push(*val);
                new_types.push(*ty);
                new_struct_sizes.push(Some(16));
                new_struct_aligns.push(Some(8));
                new_struct_classes.push(vec![
                    crate::common::types::EightbyteClass::Sse,
                    crate::common::types::EightbyteClass::Sse,
                ]);
                new_float_classes.push(None);
                continue;
            }

            let should_decompose = match &resolved_ctype {
                CType::ComplexFloat => decomposes_cf && !uses_packed_cf,
                CType::ComplexDouble => decomposes_cd,
                CType::ComplexLongDouble => decomposes_cld,
                _ => false,
            };

            if should_decompose {
                let comp_ty = Self::complex_component_ir_type(&resolved_ctype);
                let ptr = self.operand_to_value(*val);

                // Load real part
                let real = self.load_complex_real(ptr, &resolved_ctype);
                // Load imag part
                let imag = self.load_complex_imag(ptr, &resolved_ctype);

                new_vals.push(real);
                new_types.push(comp_ty);
                new_struct_sizes.push(None); // decomposed scalar
                new_struct_aligns.push(None);
                new_struct_classes.push(Vec::new());
                new_vals.push(imag);
                new_types.push(comp_ty);
                new_struct_sizes.push(None); // decomposed scalar
                new_struct_aligns.push(None);
                new_struct_classes.push(Vec::new());
                new_float_classes.push(self.complex_pair_class(comp_ty));
                new_float_classes.push(None);
            } else {
                new_vals.push(*val);
                new_types.push(*ty);
                new_struct_sizes.push(struct_arg_sizes.get(i).copied().flatten());
                new_struct_aligns.push(struct_arg_aligns.get(i).copied().flatten());
                new_struct_classes.push(struct_arg_classes.get(i).cloned().unwrap_or_default());
                new_float_classes.push(struct_arg_float_classes.get(i).copied().flatten());
            }
        }
        // Only replaced when it covered the arguments (it may be empty).
        if struct_arg_float_classes.len() == arg_vals.len() {
            *struct_arg_float_classes = new_float_classes;
        }

        *arg_vals = new_vals;
        *arg_types = new_types;
        *struct_arg_sizes = new_struct_sizes;
        *struct_arg_aligns = new_struct_aligns;
        *struct_arg_classes = new_struct_classes;
    }
}

// Compile-time complex multiply and divide, ported from compiler-rt's
// __muldc3 and __divdc3 (C11 Annex G G.5.1), so a constant folds to the
// value the run-time call gives.

/// `copysign(if inf { 1 } else { 0 }, v)`: Annex G's "box" of an infinite part.
fn inf_box(v: f64) -> f64 {
    (if v.is_infinite() { 1.0f64 } else { 0.0 }).copysign(v)
}

/// A NaN part replaced by a zero of its sign.
fn nan_to_zero(v: f64) -> f64 {
    if v.is_nan() { 0.0f64.copysign(v) } else { v }
}

/// (a + bi)(c + di).
pub(crate) fn annex_g_mul(mut a: f64, mut b: f64, mut c: f64, mut d: f64) -> (f64, f64) {
    let (ac, bd, ad, bc) = (a * c, b * d, a * d, b * c);
    let (mut re, mut im) = (ac - bd, ad + bc);
    if re.is_nan() && im.is_nan() {
        let mut recalc = false;
        if a.is_infinite() || b.is_infinite() {
            a = inf_box(a);
            b = inf_box(b);
            c = nan_to_zero(c);
            d = nan_to_zero(d);
            recalc = true;
        }
        if c.is_infinite() || d.is_infinite() {
            c = inf_box(c);
            d = inf_box(d);
            a = nan_to_zero(a);
            b = nan_to_zero(b);
            recalc = true;
        }
        if !recalc && (ac.is_infinite() || bd.is_infinite() || ad.is_infinite() || bc.is_infinite()) {
            a = nan_to_zero(a);
            b = nan_to_zero(b);
            c = nan_to_zero(c);
            d = nan_to_zero(d);
            recalc = true;
        }
        if recalc {
            re = f64::INFINITY * (a * c - b * d);
            im = f64::INFINITY * (a * d + b * c);
        }
    }
    (re, im)
}

/// (a + bi) / (c + di), scaled by a power of two so c² + d² stays in range.
pub(crate) fn annex_g_div(a: f64, b: f64, mut c: f64, mut d: f64) -> (f64, f64) {
    let logbw = logb(c.abs().max(d.abs()));
    let mut ilogbw = 0;
    if logbw.is_finite() {
        ilogbw = logbw as i32;
        c = scalbn(c, -ilogbw);
        d = scalbn(d, -ilogbw);
    }
    let denom = c * c + d * d;
    let mut re = scalbn((a * c + b * d) / denom, -ilogbw);
    let mut im = scalbn((b * c - a * d) / denom, -ilogbw);
    if re.is_nan() && im.is_nan() {
        if denom == 0.0 && (!a.is_nan() || !b.is_nan()) {
            re = f64::INFINITY.copysign(c) * a;
            im = f64::INFINITY.copysign(c) * b;
        } else if (a.is_infinite() || b.is_infinite()) && c.is_finite() && d.is_finite() {
            let (a, b) = (inf_box(a), inf_box(b));
            re = f64::INFINITY * (a * c + b * d);
            im = f64::INFINITY * (b * c - a * d);
        } else if logbw.is_infinite() && logbw > 0.0 && a.is_finite() && b.is_finite() {
            let (c, d) = (inf_box(c), inf_box(d));
            re = 0.0 * (a * c + b * d);
            im = 0.0 * (b * c - a * d);
        }
    }
    (re, im)
}

/// C's logb: the unbiased exponent, subnormals included; -inf for zero.
fn logb(x: f64) -> f64 {
    if x.is_nan() {
        return x;
    }
    if x.is_infinite() {
        return f64::INFINITY;
    }
    if x == 0.0 {
        return f64::NEG_INFINITY;
    }
    let bits = x.abs().to_bits();
    let exp = (bits >> 52) as i64;
    if exp == 0 {
        // Subnormal: the top set bit of the fraction gives the exponent.
        return (-1011 - bits.leading_zeros() as i64) as f64;
    }
    (exp - 1023) as f64
}

/// C's scalbn, as musl computes it: x * 2^n with one rounding.
fn scalbn(mut x: f64, mut n: i32) -> f64 {
    let p1023 = f64::from_bits(0x7fe0_0000_0000_0000);
    let pm969 = f64::from_bits(0x0010_0000_0000_0000) * f64::from_bits(0x4340_0000_0000_0000);
    if n > 1023 {
        x *= p1023;
        n -= 1023;
        if n > 1023 {
            x *= p1023;
            n -= 1023;
            n = n.min(1023);
        }
    } else if n < -1022 {
        x *= pm969;
        n += 1022 - 53;
        if n < -1022 {
            x *= pm969;
            n += 1022 - 53;
            n = n.max(-1022);
        }
    }
    x * f64::from_bits(((0x3ff + n) as u64) << 52)
}

#[cfg(test)]
mod annex_g_tests {
    use super::*;

    #[test]
    fn logb_and_scalbn_match_c() {
        assert_eq!(logb(1.0), 0.0);
        assert_eq!(logb(0.75), -1.0);
        assert_eq!(logb(1e300), 996.0);
        assert_eq!(logb(f64::from_bits(1)), -1074.0);
        assert_eq!(logb(f64::from_bits(0x000f_ffff_ffff_ffff)), -1023.0);
        assert_eq!(logb(0.0), f64::NEG_INFINITY);
        assert_eq!(scalbn(1.0, -1074), f64::from_bits(1));
        assert_eq!(scalbn(f64::from_bits(1), 1074), 1.0);
        assert_eq!(scalbn(3.0, 1023), f64::INFINITY);
        assert_eq!(scalbn(1.5, 10), 1536.0);
    }

    #[test]
    fn infinities_survive() {
        assert_eq!(annex_g_mul(f64::INFINITY, f64::NAN, 1.0, 1.0).0, f64::INFINITY);
        let (re, im) = annex_g_div(1.0, 1.0, 0.0, 0.0);
        assert_eq!((re, im), (f64::INFINITY, f64::INFINITY));
        assert_eq!(annex_g_div(1e300, 1e300, 1e300, 1e300), (1.0, 0.0));
        assert_eq!(annex_g_div(1.0, 1.0, f64::INFINITY, 0.0), (0.0, 0.0));
    }
}
