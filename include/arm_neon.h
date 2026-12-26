/* CCC compiler bundled arm_neon.h - ARM NEON intrinsics */
#ifndef _ARM_NEON_H_INCLUDED
#define _ARM_NEON_H_INCLUDED

#include <stdint.h>

/* ===== Scalar types (ACLE) ===== */
typedef float float32_t;
typedef double float64_t;
typedef unsigned char poly8_t;
typedef unsigned short poly16_t;
typedef unsigned long long poly64_t;
typedef __uint128_t poly128_t;

/* ===== 128-bit vector types (Q registers) ===== */

typedef unsigned char uint8x16_t __attribute__((__vector_size__(16)));

typedef signed char int8x16_t __attribute__((__vector_size__(16)));

typedef unsigned short uint16x8_t __attribute__((__vector_size__(16)));

typedef short int16x8_t __attribute__((__vector_size__(16)));

typedef unsigned int uint32x4_t __attribute__((__vector_size__(16)));

typedef int int32x4_t __attribute__((__vector_size__(16)));

typedef unsigned long long uint64x2_t __attribute__((__vector_size__(16)));

typedef long long int64x2_t __attribute__((__vector_size__(16)));

typedef float float32x4_t __attribute__((__vector_size__(16)));

typedef double float64x2_t __attribute__((__vector_size__(16)));

/* Polynomial 128-bit types */
typedef unsigned char poly8x16_t __attribute__((__vector_size__(16)));

typedef unsigned short poly16x8_t __attribute__((__vector_size__(16)));

typedef unsigned long long poly64x2_t __attribute__((__vector_size__(16)));

/* ===== 64-bit vector types (D registers) ===== */

typedef unsigned char uint8x8_t __attribute__((__vector_size__(8)));

typedef signed char int8x8_t __attribute__((__vector_size__(8)));

typedef unsigned short uint16x4_t __attribute__((__vector_size__(8)));

typedef short int16x4_t __attribute__((__vector_size__(8)));

typedef unsigned int uint32x2_t __attribute__((__vector_size__(8)));

typedef int int32x2_t __attribute__((__vector_size__(8)));

typedef unsigned long long uint64x1_t __attribute__((__vector_size__(8)));

typedef long long int64x1_t __attribute__((__vector_size__(8)));

typedef float float32x2_t __attribute__((__vector_size__(8)));

typedef unsigned char poly8x8_t __attribute__((__vector_size__(8)));

typedef unsigned long long poly64x1_t __attribute__((__vector_size__(8)));

/* ===== Array-of-vectors (structure) types ===== */

/* uint8x8 multi-vector */
typedef double float64x1_t __attribute__((__vector_size__(8)));
typedef unsigned short poly16x4_t __attribute__((__vector_size__(8)));

typedef struct { uint8x8_t val[2]; } uint8x8x2_t;
typedef struct { uint8x8_t val[3]; } uint8x8x3_t;
typedef struct { uint8x8_t val[4]; } uint8x8x4_t;

/* uint8x16 multi-vector */
typedef struct { uint8x16_t val[2]; } uint8x16x2_t;
typedef struct { uint8x16_t val[3]; } uint8x16x3_t;
typedef struct { uint8x16_t val[4]; } uint8x16x4_t;

/* uint16x4 multi-vector */
typedef struct { uint16x4_t val[2]; } uint16x4x2_t;
typedef struct { uint16x4_t val[4]; } uint16x4x4_t;

/* uint16x8 multi-vector */
typedef struct { uint16x8_t val[2]; } uint16x8x2_t;
typedef struct { uint16x8_t val[4]; } uint16x8x4_t;

/* uint32x2 multi-vector */
typedef struct { uint32x2_t val[2]; } uint32x2x2_t;
typedef struct { uint32x2_t val[4]; } uint32x2x4_t;

/* uint32x4 multi-vector */
typedef struct { uint32x4_t val[2]; } uint32x4x2_t;
typedef struct { uint32x4_t val[4]; } uint32x4x4_t;

/* int8x8 multi-vector */
typedef struct { int8x8_t val[2]; } int8x8x2_t;

/* ================================================================== */
/*                          LOAD INTRINSICS                           */
/* ================================================================== */

/* --- vld1q: load one 128-bit vector --- */

/* --- vld1q_dup: load and broadcast --- */

typedef struct { int16x4_t val[2]; } int16x4x2_t;
typedef struct { int32x2_t val[2]; } int32x2x2_t;
typedef struct { float32x2_t val[2]; } float32x2x2_t;
typedef struct { int8x16_t val[2]; } int8x16x2_t;
typedef struct { int16x8_t val[2]; } int16x8x2_t;
typedef struct { int32x4_t val[2]; } int32x4x2_t;
typedef struct { float32x4_t val[2]; } float32x4x2_t;

/* ===== Regular families, as vector operations ===== */

static __inline__ uint8x8_t __attribute__((__always_inline__))
vdup_n_u8(unsigned char __a)
{
    return (uint8x8_t){ __a, __a, __a, __a, __a, __a, __a, __a };
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vmov_n_u8(unsigned char __a)
{
    return (uint8x8_t){ __a, __a, __a, __a, __a, __a, __a, __a };
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vld1_u8(const unsigned char *__p)
{
    uint8x8_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1_u8(unsigned char *__p, uint8x8_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ unsigned char __attribute__((__always_inline__))
vget_lane_u8(uint8x8_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vset_lane_u8(unsigned char __v, uint8x8_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vdup_n_s8(signed char __a)
{
    return (int8x8_t){ __a, __a, __a, __a, __a, __a, __a, __a };
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vmov_n_s8(signed char __a)
{
    return (int8x8_t){ __a, __a, __a, __a, __a, __a, __a, __a };
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vld1_s8(const signed char *__p)
{
    int8x8_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1_s8(signed char *__p, int8x8_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ signed char __attribute__((__always_inline__))
vget_lane_s8(int8x8_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vset_lane_s8(signed char __v, int8x8_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vdup_n_u16(unsigned short __a)
{
    return (uint16x4_t){ __a, __a, __a, __a };
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vmov_n_u16(unsigned short __a)
{
    return (uint16x4_t){ __a, __a, __a, __a };
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vld1_u16(const unsigned short *__p)
{
    uint16x4_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1_u16(unsigned short *__p, uint16x4_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ unsigned short __attribute__((__always_inline__))
vget_lane_u16(uint16x4_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vset_lane_u16(unsigned short __v, uint16x4_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vdup_n_s16(short __a)
{
    return (int16x4_t){ __a, __a, __a, __a };
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vmov_n_s16(short __a)
{
    return (int16x4_t){ __a, __a, __a, __a };
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vld1_s16(const short *__p)
{
    int16x4_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1_s16(short *__p, int16x4_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ short __attribute__((__always_inline__))
vget_lane_s16(int16x4_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vset_lane_s16(short __v, int16x4_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vdup_n_u32(unsigned int __a)
{
    return (uint32x2_t){ __a, __a };
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vmov_n_u32(unsigned int __a)
{
    return (uint32x2_t){ __a, __a };
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vld1_u32(const unsigned int *__p)
{
    uint32x2_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1_u32(unsigned int *__p, uint32x2_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ unsigned int __attribute__((__always_inline__))
vget_lane_u32(uint32x2_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vset_lane_u32(unsigned int __v, uint32x2_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vdup_n_s32(int __a)
{
    return (int32x2_t){ __a, __a };
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vmov_n_s32(int __a)
{
    return (int32x2_t){ __a, __a };
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vld1_s32(const int *__p)
{
    int32x2_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1_s32(int *__p, int32x2_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ int __attribute__((__always_inline__))
vget_lane_s32(int32x2_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vset_lane_s32(int __v, int32x2_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vdup_n_u64(unsigned long long __a)
{
    return (uint64x1_t){ __a };
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vmov_n_u64(unsigned long long __a)
{
    return (uint64x1_t){ __a };
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vld1_u64(const unsigned long long *__p)
{
    uint64x1_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1_u64(unsigned long long *__p, uint64x1_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ unsigned long long __attribute__((__always_inline__))
vget_lane_u64(uint64x1_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vset_lane_u64(unsigned long long __v, uint64x1_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vdup_n_s64(long long __a)
{
    return (int64x1_t){ __a };
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vmov_n_s64(long long __a)
{
    return (int64x1_t){ __a };
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vld1_s64(const long long *__p)
{
    int64x1_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1_s64(long long *__p, int64x1_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ long long __attribute__((__always_inline__))
vget_lane_s64(int64x1_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vset_lane_s64(long long __v, int64x1_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ float32x2_t __attribute__((__always_inline__))
vdup_n_f32(float __a)
{
    return (float32x2_t){ __a, __a };
}

static __inline__ float32x2_t __attribute__((__always_inline__))
vmov_n_f32(float __a)
{
    return (float32x2_t){ __a, __a };
}

static __inline__ float32x2_t __attribute__((__always_inline__))
vld1_f32(const float *__p)
{
    float32x2_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1_f32(float *__p, float32x2_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ float __attribute__((__always_inline__))
vget_lane_f32(float32x2_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ float32x2_t __attribute__((__always_inline__))
vset_lane_f32(float __v, float32x2_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ float64x1_t __attribute__((__always_inline__))
vdup_n_f64(double __a)
{
    return (float64x1_t){ __a };
}

static __inline__ float64x1_t __attribute__((__always_inline__))
vmov_n_f64(double __a)
{
    return (float64x1_t){ __a };
}

static __inline__ float64x1_t __attribute__((__always_inline__))
vld1_f64(const double *__p)
{
    float64x1_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1_f64(double *__p, float64x1_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ double __attribute__((__always_inline__))
vget_lane_f64(float64x1_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ float64x1_t __attribute__((__always_inline__))
vset_lane_f64(double __v, float64x1_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ poly8x8_t __attribute__((__always_inline__))
vld1_p8(const unsigned char *__p)
{
    poly8x8_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1_p8(unsigned char *__p, poly8x8_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ unsigned char __attribute__((__always_inline__))
vget_lane_p8(poly8x8_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ poly8x8_t __attribute__((__always_inline__))
vset_lane_p8(unsigned char __v, poly8x8_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ poly16x4_t __attribute__((__always_inline__))
vld1_p16(const unsigned short *__p)
{
    poly16x4_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1_p16(unsigned short *__p, poly16x4_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ unsigned short __attribute__((__always_inline__))
vget_lane_p16(poly16x4_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ poly16x4_t __attribute__((__always_inline__))
vset_lane_p16(unsigned short __v, poly16x4_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ poly64x1_t __attribute__((__always_inline__))
vld1_p64(const unsigned long long *__p)
{
    poly64x1_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1_p64(unsigned long long *__p, poly64x1_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ unsigned long long __attribute__((__always_inline__))
vget_lane_p64(poly64x1_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ poly64x1_t __attribute__((__always_inline__))
vset_lane_p64(unsigned long long __v, poly64x1_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vadd_u8(uint8x8_t __a, uint8x8_t __b)
{
    return __a + __b;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vsub_u8(uint8x8_t __a, uint8x8_t __b)
{
    return __a - __b;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vmul_u8(uint8x8_t __a, uint8x8_t __b)
{
    return __a * __b;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vceq_u8(uint8x8_t __a, uint8x8_t __b)
{
    return (uint8x8_t)(__a == __b);
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vcge_u8(uint8x8_t __a, uint8x8_t __b)
{
    return (uint8x8_t)(__a >= __b);
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vcgt_u8(uint8x8_t __a, uint8x8_t __b)
{
    return (uint8x8_t)(__a > __b);
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vcle_u8(uint8x8_t __a, uint8x8_t __b)
{
    return (uint8x8_t)(__a <= __b);
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vclt_u8(uint8x8_t __a, uint8x8_t __b)
{
    return (uint8x8_t)(__a < __b);
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vbsl_u8(uint8x8_t __s, uint8x8_t __a, uint8x8_t __b)
{
    return (uint8x8_t)((__s & (uint8x8_t)__a) | (~__s & (uint8x8_t)__b));
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vadd_s8(int8x8_t __a, int8x8_t __b)
{
    return __a + __b;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vsub_s8(int8x8_t __a, int8x8_t __b)
{
    return __a - __b;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vmul_s8(int8x8_t __a, int8x8_t __b)
{
    return __a * __b;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vceq_s8(int8x8_t __a, int8x8_t __b)
{
    return (uint8x8_t)(__a == __b);
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vcge_s8(int8x8_t __a, int8x8_t __b)
{
    return (uint8x8_t)(__a >= __b);
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vcgt_s8(int8x8_t __a, int8x8_t __b)
{
    return (uint8x8_t)(__a > __b);
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vcle_s8(int8x8_t __a, int8x8_t __b)
{
    return (uint8x8_t)(__a <= __b);
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vclt_s8(int8x8_t __a, int8x8_t __b)
{
    return (uint8x8_t)(__a < __b);
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vneg_s8(int8x8_t __a)
{
    return -__a;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vbsl_s8(uint8x8_t __s, int8x8_t __a, int8x8_t __b)
{
    return (int8x8_t)((__s & (uint8x8_t)__a) | (~__s & (uint8x8_t)__b));
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vadd_u16(uint16x4_t __a, uint16x4_t __b)
{
    return __a + __b;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vsub_u16(uint16x4_t __a, uint16x4_t __b)
{
    return __a - __b;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vmul_u16(uint16x4_t __a, uint16x4_t __b)
{
    return __a * __b;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vceq_u16(uint16x4_t __a, uint16x4_t __b)
{
    return (uint16x4_t)(__a == __b);
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vcge_u16(uint16x4_t __a, uint16x4_t __b)
{
    return (uint16x4_t)(__a >= __b);
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vcgt_u16(uint16x4_t __a, uint16x4_t __b)
{
    return (uint16x4_t)(__a > __b);
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vcle_u16(uint16x4_t __a, uint16x4_t __b)
{
    return (uint16x4_t)(__a <= __b);
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vclt_u16(uint16x4_t __a, uint16x4_t __b)
{
    return (uint16x4_t)(__a < __b);
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vbsl_u16(uint16x4_t __s, uint16x4_t __a, uint16x4_t __b)
{
    return (uint16x4_t)((__s & (uint16x4_t)__a) | (~__s & (uint16x4_t)__b));
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vadd_s16(int16x4_t __a, int16x4_t __b)
{
    return __a + __b;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vsub_s16(int16x4_t __a, int16x4_t __b)
{
    return __a - __b;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vmul_s16(int16x4_t __a, int16x4_t __b)
{
    return __a * __b;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vceq_s16(int16x4_t __a, int16x4_t __b)
{
    return (uint16x4_t)(__a == __b);
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vcge_s16(int16x4_t __a, int16x4_t __b)
{
    return (uint16x4_t)(__a >= __b);
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vcgt_s16(int16x4_t __a, int16x4_t __b)
{
    return (uint16x4_t)(__a > __b);
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vcle_s16(int16x4_t __a, int16x4_t __b)
{
    return (uint16x4_t)(__a <= __b);
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vclt_s16(int16x4_t __a, int16x4_t __b)
{
    return (uint16x4_t)(__a < __b);
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vneg_s16(int16x4_t __a)
{
    return -__a;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vbsl_s16(uint16x4_t __s, int16x4_t __a, int16x4_t __b)
{
    return (int16x4_t)((__s & (uint16x4_t)__a) | (~__s & (uint16x4_t)__b));
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vadd_u32(uint32x2_t __a, uint32x2_t __b)
{
    return __a + __b;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vsub_u32(uint32x2_t __a, uint32x2_t __b)
{
    return __a - __b;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vmul_u32(uint32x2_t __a, uint32x2_t __b)
{
    return __a * __b;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vceq_u32(uint32x2_t __a, uint32x2_t __b)
{
    return (uint32x2_t)(__a == __b);
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vcge_u32(uint32x2_t __a, uint32x2_t __b)
{
    return (uint32x2_t)(__a >= __b);
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vcgt_u32(uint32x2_t __a, uint32x2_t __b)
{
    return (uint32x2_t)(__a > __b);
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vcle_u32(uint32x2_t __a, uint32x2_t __b)
{
    return (uint32x2_t)(__a <= __b);
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vclt_u32(uint32x2_t __a, uint32x2_t __b)
{
    return (uint32x2_t)(__a < __b);
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vbsl_u32(uint32x2_t __s, uint32x2_t __a, uint32x2_t __b)
{
    return (uint32x2_t)((__s & (uint32x2_t)__a) | (~__s & (uint32x2_t)__b));
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vadd_s32(int32x2_t __a, int32x2_t __b)
{
    return __a + __b;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vsub_s32(int32x2_t __a, int32x2_t __b)
{
    return __a - __b;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vmul_s32(int32x2_t __a, int32x2_t __b)
{
    return __a * __b;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vceq_s32(int32x2_t __a, int32x2_t __b)
{
    return (uint32x2_t)(__a == __b);
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vcge_s32(int32x2_t __a, int32x2_t __b)
{
    return (uint32x2_t)(__a >= __b);
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vcgt_s32(int32x2_t __a, int32x2_t __b)
{
    return (uint32x2_t)(__a > __b);
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vcle_s32(int32x2_t __a, int32x2_t __b)
{
    return (uint32x2_t)(__a <= __b);
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vclt_s32(int32x2_t __a, int32x2_t __b)
{
    return (uint32x2_t)(__a < __b);
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vneg_s32(int32x2_t __a)
{
    return -__a;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vbsl_s32(uint32x2_t __s, int32x2_t __a, int32x2_t __b)
{
    return (int32x2_t)((__s & (uint32x2_t)__a) | (~__s & (uint32x2_t)__b));
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vadd_u64(uint64x1_t __a, uint64x1_t __b)
{
    return __a + __b;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vsub_u64(uint64x1_t __a, uint64x1_t __b)
{
    return __a - __b;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vceq_u64(uint64x1_t __a, uint64x1_t __b)
{
    return (uint64x1_t)(__a == __b);
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vcge_u64(uint64x1_t __a, uint64x1_t __b)
{
    return (uint64x1_t)(__a >= __b);
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vcgt_u64(uint64x1_t __a, uint64x1_t __b)
{
    return (uint64x1_t)(__a > __b);
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vcle_u64(uint64x1_t __a, uint64x1_t __b)
{
    return (uint64x1_t)(__a <= __b);
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vclt_u64(uint64x1_t __a, uint64x1_t __b)
{
    return (uint64x1_t)(__a < __b);
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vbsl_u64(uint64x1_t __s, uint64x1_t __a, uint64x1_t __b)
{
    return (uint64x1_t)((__s & (uint64x1_t)__a) | (~__s & (uint64x1_t)__b));
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vadd_s64(int64x1_t __a, int64x1_t __b)
{
    return __a + __b;
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vsub_s64(int64x1_t __a, int64x1_t __b)
{
    return __a - __b;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vceq_s64(int64x1_t __a, int64x1_t __b)
{
    return (uint64x1_t)(__a == __b);
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vcge_s64(int64x1_t __a, int64x1_t __b)
{
    return (uint64x1_t)(__a >= __b);
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vcgt_s64(int64x1_t __a, int64x1_t __b)
{
    return (uint64x1_t)(__a > __b);
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vcle_s64(int64x1_t __a, int64x1_t __b)
{
    return (uint64x1_t)(__a <= __b);
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vclt_s64(int64x1_t __a, int64x1_t __b)
{
    return (uint64x1_t)(__a < __b);
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vneg_s64(int64x1_t __a)
{
    return -__a;
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vbsl_s64(uint64x1_t __s, int64x1_t __a, int64x1_t __b)
{
    return (int64x1_t)((__s & (uint64x1_t)__a) | (~__s & (uint64x1_t)__b));
}

static __inline__ float32x2_t __attribute__((__always_inline__))
vadd_f32(float32x2_t __a, float32x2_t __b)
{
    return __a + __b;
}

static __inline__ float32x2_t __attribute__((__always_inline__))
vsub_f32(float32x2_t __a, float32x2_t __b)
{
    return __a - __b;
}

static __inline__ float32x2_t __attribute__((__always_inline__))
vmul_f32(float32x2_t __a, float32x2_t __b)
{
    return __a * __b;
}

static __inline__ float32x2_t __attribute__((__always_inline__))
vdiv_f32(float32x2_t __a, float32x2_t __b)
{
    return __a / __b;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vceq_f32(float32x2_t __a, float32x2_t __b)
{
    return (uint32x2_t)(__a == __b);
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vcge_f32(float32x2_t __a, float32x2_t __b)
{
    return (uint32x2_t)(__a >= __b);
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vcgt_f32(float32x2_t __a, float32x2_t __b)
{
    return (uint32x2_t)(__a > __b);
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vcle_f32(float32x2_t __a, float32x2_t __b)
{
    return (uint32x2_t)(__a <= __b);
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vclt_f32(float32x2_t __a, float32x2_t __b)
{
    return (uint32x2_t)(__a < __b);
}

static __inline__ float32x2_t __attribute__((__always_inline__))
vneg_f32(float32x2_t __a)
{
    return -__a;
}

static __inline__ float32x2_t __attribute__((__always_inline__))
vbsl_f32(uint32x2_t __s, float32x2_t __a, float32x2_t __b)
{
    return (float32x2_t)((__s & (uint32x2_t)__a) | (~__s & (uint32x2_t)__b));
}

static __inline__ float64x1_t __attribute__((__always_inline__))
vadd_f64(float64x1_t __a, float64x1_t __b)
{
    return __a + __b;
}

static __inline__ float64x1_t __attribute__((__always_inline__))
vsub_f64(float64x1_t __a, float64x1_t __b)
{
    return __a - __b;
}

static __inline__ float64x1_t __attribute__((__always_inline__))
vmul_f64(float64x1_t __a, float64x1_t __b)
{
    return __a * __b;
}

static __inline__ float64x1_t __attribute__((__always_inline__))
vdiv_f64(float64x1_t __a, float64x1_t __b)
{
    return __a / __b;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vceq_f64(float64x1_t __a, float64x1_t __b)
{
    return (uint64x1_t)(__a == __b);
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vcge_f64(float64x1_t __a, float64x1_t __b)
{
    return (uint64x1_t)(__a >= __b);
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vcgt_f64(float64x1_t __a, float64x1_t __b)
{
    return (uint64x1_t)(__a > __b);
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vcle_f64(float64x1_t __a, float64x1_t __b)
{
    return (uint64x1_t)(__a <= __b);
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vclt_f64(float64x1_t __a, float64x1_t __b)
{
    return (uint64x1_t)(__a < __b);
}

static __inline__ float64x1_t __attribute__((__always_inline__))
vneg_f64(float64x1_t __a)
{
    return -__a;
}

static __inline__ float64x1_t __attribute__((__always_inline__))
vbsl_f64(uint64x1_t __s, float64x1_t __a, float64x1_t __b)
{
    return (float64x1_t)((__s & (uint64x1_t)__a) | (~__s & (uint64x1_t)__b));
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vand_u8(uint8x8_t __a, uint8x8_t __b)
{
    return __a & __b;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vorr_u8(uint8x8_t __a, uint8x8_t __b)
{
    return __a | __b;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
veor_u8(uint8x8_t __a, uint8x8_t __b)
{
    return __a ^ __b;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vbic_u8(uint8x8_t __a, uint8x8_t __b)
{
    return __a & ~__b;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vorn_u8(uint8x8_t __a, uint8x8_t __b)
{
    return __a | ~__b;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vtst_u8(uint8x8_t __a, uint8x8_t __b)
{
    return (uint8x8_t)((__a & __b) != 0);
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vmvn_u8(uint8x8_t __a)
{
    return ~__a;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vmla_u8(uint8x8_t __a, uint8x8_t __b, uint8x8_t __c)
{
    return __a + __b * __c;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vmls_u8(uint8x8_t __a, uint8x8_t __b, uint8x8_t __c)
{
    return __a - __b * __c;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vshl_n_u8(uint8x8_t __a, int __n)
{
    return __a << __n;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vshr_n_u8(uint8x8_t __a, int __n)
{
    if (__n == 8)
        return __a ^ __a;
    return __a >> __n;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vand_s8(int8x8_t __a, int8x8_t __b)
{
    return __a & __b;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vorr_s8(int8x8_t __a, int8x8_t __b)
{
    return __a | __b;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
veor_s8(int8x8_t __a, int8x8_t __b)
{
    return __a ^ __b;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vbic_s8(int8x8_t __a, int8x8_t __b)
{
    return __a & ~__b;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vorn_s8(int8x8_t __a, int8x8_t __b)
{
    return __a | ~__b;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vtst_s8(int8x8_t __a, int8x8_t __b)
{
    return (uint8x8_t)((__a & __b) != 0);
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vmvn_s8(int8x8_t __a)
{
    return ~__a;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vmla_s8(int8x8_t __a, int8x8_t __b, int8x8_t __c)
{
    return __a + __b * __c;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vmls_s8(int8x8_t __a, int8x8_t __b, int8x8_t __c)
{
    return __a - __b * __c;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vshl_n_s8(int8x8_t __a, int __n)
{
    return __a << __n;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vshr_n_s8(int8x8_t __a, int __n)
{
    return __a >> (__n == 8 ? 7 : __n);
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vand_u16(uint16x4_t __a, uint16x4_t __b)
{
    return __a & __b;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vorr_u16(uint16x4_t __a, uint16x4_t __b)
{
    return __a | __b;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
veor_u16(uint16x4_t __a, uint16x4_t __b)
{
    return __a ^ __b;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vbic_u16(uint16x4_t __a, uint16x4_t __b)
{
    return __a & ~__b;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vorn_u16(uint16x4_t __a, uint16x4_t __b)
{
    return __a | ~__b;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vtst_u16(uint16x4_t __a, uint16x4_t __b)
{
    return (uint16x4_t)((__a & __b) != 0);
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vmvn_u16(uint16x4_t __a)
{
    return ~__a;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vmla_u16(uint16x4_t __a, uint16x4_t __b, uint16x4_t __c)
{
    return __a + __b * __c;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vmls_u16(uint16x4_t __a, uint16x4_t __b, uint16x4_t __c)
{
    return __a - __b * __c;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vshl_n_u16(uint16x4_t __a, int __n)
{
    return __a << __n;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vshr_n_u16(uint16x4_t __a, int __n)
{
    if (__n == 16)
        return __a ^ __a;
    return __a >> __n;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vand_s16(int16x4_t __a, int16x4_t __b)
{
    return __a & __b;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vorr_s16(int16x4_t __a, int16x4_t __b)
{
    return __a | __b;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
veor_s16(int16x4_t __a, int16x4_t __b)
{
    return __a ^ __b;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vbic_s16(int16x4_t __a, int16x4_t __b)
{
    return __a & ~__b;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vorn_s16(int16x4_t __a, int16x4_t __b)
{
    return __a | ~__b;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vtst_s16(int16x4_t __a, int16x4_t __b)
{
    return (uint16x4_t)((__a & __b) != 0);
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vmvn_s16(int16x4_t __a)
{
    return ~__a;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vmla_s16(int16x4_t __a, int16x4_t __b, int16x4_t __c)
{
    return __a + __b * __c;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vmls_s16(int16x4_t __a, int16x4_t __b, int16x4_t __c)
{
    return __a - __b * __c;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vshl_n_s16(int16x4_t __a, int __n)
{
    return __a << __n;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vshr_n_s16(int16x4_t __a, int __n)
{
    return __a >> (__n == 16 ? 15 : __n);
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vand_u32(uint32x2_t __a, uint32x2_t __b)
{
    return __a & __b;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vorr_u32(uint32x2_t __a, uint32x2_t __b)
{
    return __a | __b;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
veor_u32(uint32x2_t __a, uint32x2_t __b)
{
    return __a ^ __b;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vbic_u32(uint32x2_t __a, uint32x2_t __b)
{
    return __a & ~__b;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vorn_u32(uint32x2_t __a, uint32x2_t __b)
{
    return __a | ~__b;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vtst_u32(uint32x2_t __a, uint32x2_t __b)
{
    return (uint32x2_t)((__a & __b) != 0);
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vmvn_u32(uint32x2_t __a)
{
    return ~__a;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vmla_u32(uint32x2_t __a, uint32x2_t __b, uint32x2_t __c)
{
    return __a + __b * __c;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vmls_u32(uint32x2_t __a, uint32x2_t __b, uint32x2_t __c)
{
    return __a - __b * __c;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vshl_n_u32(uint32x2_t __a, int __n)
{
    return __a << __n;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vshr_n_u32(uint32x2_t __a, int __n)
{
    if (__n == 32)
        return __a ^ __a;
    return __a >> __n;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vand_s32(int32x2_t __a, int32x2_t __b)
{
    return __a & __b;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vorr_s32(int32x2_t __a, int32x2_t __b)
{
    return __a | __b;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
veor_s32(int32x2_t __a, int32x2_t __b)
{
    return __a ^ __b;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vbic_s32(int32x2_t __a, int32x2_t __b)
{
    return __a & ~__b;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vorn_s32(int32x2_t __a, int32x2_t __b)
{
    return __a | ~__b;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vtst_s32(int32x2_t __a, int32x2_t __b)
{
    return (uint32x2_t)((__a & __b) != 0);
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vmvn_s32(int32x2_t __a)
{
    return ~__a;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vmla_s32(int32x2_t __a, int32x2_t __b, int32x2_t __c)
{
    return __a + __b * __c;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vmls_s32(int32x2_t __a, int32x2_t __b, int32x2_t __c)
{
    return __a - __b * __c;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vshl_n_s32(int32x2_t __a, int __n)
{
    return __a << __n;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vshr_n_s32(int32x2_t __a, int __n)
{
    return __a >> (__n == 32 ? 31 : __n);
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vand_u64(uint64x1_t __a, uint64x1_t __b)
{
    return __a & __b;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vorr_u64(uint64x1_t __a, uint64x1_t __b)
{
    return __a | __b;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
veor_u64(uint64x1_t __a, uint64x1_t __b)
{
    return __a ^ __b;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vbic_u64(uint64x1_t __a, uint64x1_t __b)
{
    return __a & ~__b;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vorn_u64(uint64x1_t __a, uint64x1_t __b)
{
    return __a | ~__b;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vtst_u64(uint64x1_t __a, uint64x1_t __b)
{
    return (uint64x1_t)((__a & __b) != 0);
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vshl_n_u64(uint64x1_t __a, int __n)
{
    return __a << __n;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vshr_n_u64(uint64x1_t __a, int __n)
{
    if (__n == 64)
        return __a ^ __a;
    return __a >> __n;
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vand_s64(int64x1_t __a, int64x1_t __b)
{
    return __a & __b;
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vorr_s64(int64x1_t __a, int64x1_t __b)
{
    return __a | __b;
}

static __inline__ int64x1_t __attribute__((__always_inline__))
veor_s64(int64x1_t __a, int64x1_t __b)
{
    return __a ^ __b;
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vbic_s64(int64x1_t __a, int64x1_t __b)
{
    return __a & ~__b;
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vorn_s64(int64x1_t __a, int64x1_t __b)
{
    return __a | ~__b;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vtst_s64(int64x1_t __a, int64x1_t __b)
{
    return (uint64x1_t)((__a & __b) != 0);
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vshl_n_s64(int64x1_t __a, int __n)
{
    return __a << __n;
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vshr_n_s64(int64x1_t __a, int __n)
{
    return __a >> (__n == 64 ? 63 : __n);
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vreinterpret_u8_s8(int8x8_t __a)
{
    return (uint8x8_t)__a;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vreinterpret_u8_u16(uint16x4_t __a)
{
    return (uint8x8_t)__a;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vreinterpret_u8_s16(int16x4_t __a)
{
    return (uint8x8_t)__a;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vreinterpret_u8_u32(uint32x2_t __a)
{
    return (uint8x8_t)__a;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vreinterpret_u8_s32(int32x2_t __a)
{
    return (uint8x8_t)__a;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vreinterpret_u8_u64(uint64x1_t __a)
{
    return (uint8x8_t)__a;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vreinterpret_u8_s64(int64x1_t __a)
{
    return (uint8x8_t)__a;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vreinterpret_u8_f32(float32x2_t __a)
{
    return (uint8x8_t)__a;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vreinterpret_u8_f64(float64x1_t __a)
{
    return (uint8x8_t)__a;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vreinterpret_u8_p8(poly8x8_t __a)
{
    return (uint8x8_t)__a;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vreinterpret_u8_p16(poly16x4_t __a)
{
    return (uint8x8_t)__a;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vreinterpret_u8_p64(poly64x1_t __a)
{
    return (uint8x8_t)__a;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vreinterpret_s8_u8(uint8x8_t __a)
{
    return (int8x8_t)__a;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vreinterpret_s8_u16(uint16x4_t __a)
{
    return (int8x8_t)__a;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vreinterpret_s8_s16(int16x4_t __a)
{
    return (int8x8_t)__a;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vreinterpret_s8_u32(uint32x2_t __a)
{
    return (int8x8_t)__a;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vreinterpret_s8_s32(int32x2_t __a)
{
    return (int8x8_t)__a;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vreinterpret_s8_u64(uint64x1_t __a)
{
    return (int8x8_t)__a;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vreinterpret_s8_s64(int64x1_t __a)
{
    return (int8x8_t)__a;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vreinterpret_s8_f32(float32x2_t __a)
{
    return (int8x8_t)__a;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vreinterpret_s8_f64(float64x1_t __a)
{
    return (int8x8_t)__a;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vreinterpret_s8_p8(poly8x8_t __a)
{
    return (int8x8_t)__a;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vreinterpret_s8_p16(poly16x4_t __a)
{
    return (int8x8_t)__a;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vreinterpret_s8_p64(poly64x1_t __a)
{
    return (int8x8_t)__a;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vreinterpret_u16_u8(uint8x8_t __a)
{
    return (uint16x4_t)__a;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vreinterpret_u16_s8(int8x8_t __a)
{
    return (uint16x4_t)__a;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vreinterpret_u16_s16(int16x4_t __a)
{
    return (uint16x4_t)__a;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vreinterpret_u16_u32(uint32x2_t __a)
{
    return (uint16x4_t)__a;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vreinterpret_u16_s32(int32x2_t __a)
{
    return (uint16x4_t)__a;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vreinterpret_u16_u64(uint64x1_t __a)
{
    return (uint16x4_t)__a;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vreinterpret_u16_s64(int64x1_t __a)
{
    return (uint16x4_t)__a;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vreinterpret_u16_f32(float32x2_t __a)
{
    return (uint16x4_t)__a;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vreinterpret_u16_f64(float64x1_t __a)
{
    return (uint16x4_t)__a;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vreinterpret_u16_p8(poly8x8_t __a)
{
    return (uint16x4_t)__a;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vreinterpret_u16_p16(poly16x4_t __a)
{
    return (uint16x4_t)__a;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vreinterpret_u16_p64(poly64x1_t __a)
{
    return (uint16x4_t)__a;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vreinterpret_s16_u8(uint8x8_t __a)
{
    return (int16x4_t)__a;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vreinterpret_s16_s8(int8x8_t __a)
{
    return (int16x4_t)__a;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vreinterpret_s16_u16(uint16x4_t __a)
{
    return (int16x4_t)__a;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vreinterpret_s16_u32(uint32x2_t __a)
{
    return (int16x4_t)__a;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vreinterpret_s16_s32(int32x2_t __a)
{
    return (int16x4_t)__a;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vreinterpret_s16_u64(uint64x1_t __a)
{
    return (int16x4_t)__a;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vreinterpret_s16_s64(int64x1_t __a)
{
    return (int16x4_t)__a;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vreinterpret_s16_f32(float32x2_t __a)
{
    return (int16x4_t)__a;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vreinterpret_s16_f64(float64x1_t __a)
{
    return (int16x4_t)__a;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vreinterpret_s16_p8(poly8x8_t __a)
{
    return (int16x4_t)__a;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vreinterpret_s16_p16(poly16x4_t __a)
{
    return (int16x4_t)__a;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vreinterpret_s16_p64(poly64x1_t __a)
{
    return (int16x4_t)__a;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vreinterpret_u32_u8(uint8x8_t __a)
{
    return (uint32x2_t)__a;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vreinterpret_u32_s8(int8x8_t __a)
{
    return (uint32x2_t)__a;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vreinterpret_u32_u16(uint16x4_t __a)
{
    return (uint32x2_t)__a;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vreinterpret_u32_s16(int16x4_t __a)
{
    return (uint32x2_t)__a;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vreinterpret_u32_s32(int32x2_t __a)
{
    return (uint32x2_t)__a;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vreinterpret_u32_u64(uint64x1_t __a)
{
    return (uint32x2_t)__a;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vreinterpret_u32_s64(int64x1_t __a)
{
    return (uint32x2_t)__a;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vreinterpret_u32_f32(float32x2_t __a)
{
    return (uint32x2_t)__a;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vreinterpret_u32_f64(float64x1_t __a)
{
    return (uint32x2_t)__a;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vreinterpret_u32_p8(poly8x8_t __a)
{
    return (uint32x2_t)__a;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vreinterpret_u32_p16(poly16x4_t __a)
{
    return (uint32x2_t)__a;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vreinterpret_u32_p64(poly64x1_t __a)
{
    return (uint32x2_t)__a;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vreinterpret_s32_u8(uint8x8_t __a)
{
    return (int32x2_t)__a;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vreinterpret_s32_s8(int8x8_t __a)
{
    return (int32x2_t)__a;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vreinterpret_s32_u16(uint16x4_t __a)
{
    return (int32x2_t)__a;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vreinterpret_s32_s16(int16x4_t __a)
{
    return (int32x2_t)__a;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vreinterpret_s32_u32(uint32x2_t __a)
{
    return (int32x2_t)__a;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vreinterpret_s32_u64(uint64x1_t __a)
{
    return (int32x2_t)__a;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vreinterpret_s32_s64(int64x1_t __a)
{
    return (int32x2_t)__a;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vreinterpret_s32_f32(float32x2_t __a)
{
    return (int32x2_t)__a;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vreinterpret_s32_f64(float64x1_t __a)
{
    return (int32x2_t)__a;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vreinterpret_s32_p8(poly8x8_t __a)
{
    return (int32x2_t)__a;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vreinterpret_s32_p16(poly16x4_t __a)
{
    return (int32x2_t)__a;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vreinterpret_s32_p64(poly64x1_t __a)
{
    return (int32x2_t)__a;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vreinterpret_u64_u8(uint8x8_t __a)
{
    return (uint64x1_t)__a;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vreinterpret_u64_s8(int8x8_t __a)
{
    return (uint64x1_t)__a;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vreinterpret_u64_u16(uint16x4_t __a)
{
    return (uint64x1_t)__a;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vreinterpret_u64_s16(int16x4_t __a)
{
    return (uint64x1_t)__a;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vreinterpret_u64_u32(uint32x2_t __a)
{
    return (uint64x1_t)__a;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vreinterpret_u64_s32(int32x2_t __a)
{
    return (uint64x1_t)__a;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vreinterpret_u64_s64(int64x1_t __a)
{
    return (uint64x1_t)__a;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vreinterpret_u64_f32(float32x2_t __a)
{
    return (uint64x1_t)__a;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vreinterpret_u64_f64(float64x1_t __a)
{
    return (uint64x1_t)__a;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vreinterpret_u64_p8(poly8x8_t __a)
{
    return (uint64x1_t)__a;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vreinterpret_u64_p16(poly16x4_t __a)
{
    return (uint64x1_t)__a;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vreinterpret_u64_p64(poly64x1_t __a)
{
    return (uint64x1_t)__a;
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vreinterpret_s64_u8(uint8x8_t __a)
{
    return (int64x1_t)__a;
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vreinterpret_s64_s8(int8x8_t __a)
{
    return (int64x1_t)__a;
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vreinterpret_s64_u16(uint16x4_t __a)
{
    return (int64x1_t)__a;
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vreinterpret_s64_s16(int16x4_t __a)
{
    return (int64x1_t)__a;
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vreinterpret_s64_u32(uint32x2_t __a)
{
    return (int64x1_t)__a;
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vreinterpret_s64_s32(int32x2_t __a)
{
    return (int64x1_t)__a;
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vreinterpret_s64_u64(uint64x1_t __a)
{
    return (int64x1_t)__a;
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vreinterpret_s64_f32(float32x2_t __a)
{
    return (int64x1_t)__a;
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vreinterpret_s64_f64(float64x1_t __a)
{
    return (int64x1_t)__a;
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vreinterpret_s64_p8(poly8x8_t __a)
{
    return (int64x1_t)__a;
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vreinterpret_s64_p16(poly16x4_t __a)
{
    return (int64x1_t)__a;
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vreinterpret_s64_p64(poly64x1_t __a)
{
    return (int64x1_t)__a;
}

static __inline__ float32x2_t __attribute__((__always_inline__))
vreinterpret_f32_u8(uint8x8_t __a)
{
    return (float32x2_t)__a;
}

static __inline__ float32x2_t __attribute__((__always_inline__))
vreinterpret_f32_s8(int8x8_t __a)
{
    return (float32x2_t)__a;
}

static __inline__ float32x2_t __attribute__((__always_inline__))
vreinterpret_f32_u16(uint16x4_t __a)
{
    return (float32x2_t)__a;
}

static __inline__ float32x2_t __attribute__((__always_inline__))
vreinterpret_f32_s16(int16x4_t __a)
{
    return (float32x2_t)__a;
}

static __inline__ float32x2_t __attribute__((__always_inline__))
vreinterpret_f32_u32(uint32x2_t __a)
{
    return (float32x2_t)__a;
}

static __inline__ float32x2_t __attribute__((__always_inline__))
vreinterpret_f32_s32(int32x2_t __a)
{
    return (float32x2_t)__a;
}

static __inline__ float32x2_t __attribute__((__always_inline__))
vreinterpret_f32_u64(uint64x1_t __a)
{
    return (float32x2_t)__a;
}

static __inline__ float32x2_t __attribute__((__always_inline__))
vreinterpret_f32_s64(int64x1_t __a)
{
    return (float32x2_t)__a;
}

static __inline__ float32x2_t __attribute__((__always_inline__))
vreinterpret_f32_f64(float64x1_t __a)
{
    return (float32x2_t)__a;
}

static __inline__ float32x2_t __attribute__((__always_inline__))
vreinterpret_f32_p8(poly8x8_t __a)
{
    return (float32x2_t)__a;
}

static __inline__ float32x2_t __attribute__((__always_inline__))
vreinterpret_f32_p16(poly16x4_t __a)
{
    return (float32x2_t)__a;
}

static __inline__ float32x2_t __attribute__((__always_inline__))
vreinterpret_f32_p64(poly64x1_t __a)
{
    return (float32x2_t)__a;
}

static __inline__ float64x1_t __attribute__((__always_inline__))
vreinterpret_f64_u8(uint8x8_t __a)
{
    return (float64x1_t)__a;
}

static __inline__ float64x1_t __attribute__((__always_inline__))
vreinterpret_f64_s8(int8x8_t __a)
{
    return (float64x1_t)__a;
}

static __inline__ float64x1_t __attribute__((__always_inline__))
vreinterpret_f64_u16(uint16x4_t __a)
{
    return (float64x1_t)__a;
}

static __inline__ float64x1_t __attribute__((__always_inline__))
vreinterpret_f64_s16(int16x4_t __a)
{
    return (float64x1_t)__a;
}

static __inline__ float64x1_t __attribute__((__always_inline__))
vreinterpret_f64_u32(uint32x2_t __a)
{
    return (float64x1_t)__a;
}

static __inline__ float64x1_t __attribute__((__always_inline__))
vreinterpret_f64_s32(int32x2_t __a)
{
    return (float64x1_t)__a;
}

static __inline__ float64x1_t __attribute__((__always_inline__))
vreinterpret_f64_u64(uint64x1_t __a)
{
    return (float64x1_t)__a;
}

static __inline__ float64x1_t __attribute__((__always_inline__))
vreinterpret_f64_s64(int64x1_t __a)
{
    return (float64x1_t)__a;
}

static __inline__ float64x1_t __attribute__((__always_inline__))
vreinterpret_f64_f32(float32x2_t __a)
{
    return (float64x1_t)__a;
}

static __inline__ float64x1_t __attribute__((__always_inline__))
vreinterpret_f64_p8(poly8x8_t __a)
{
    return (float64x1_t)__a;
}

static __inline__ float64x1_t __attribute__((__always_inline__))
vreinterpret_f64_p16(poly16x4_t __a)
{
    return (float64x1_t)__a;
}

static __inline__ float64x1_t __attribute__((__always_inline__))
vreinterpret_f64_p64(poly64x1_t __a)
{
    return (float64x1_t)__a;
}

static __inline__ poly8x8_t __attribute__((__always_inline__))
vreinterpret_p8_u8(uint8x8_t __a)
{
    return (poly8x8_t)__a;
}

static __inline__ poly8x8_t __attribute__((__always_inline__))
vreinterpret_p8_s8(int8x8_t __a)
{
    return (poly8x8_t)__a;
}

static __inline__ poly8x8_t __attribute__((__always_inline__))
vreinterpret_p8_u16(uint16x4_t __a)
{
    return (poly8x8_t)__a;
}

static __inline__ poly8x8_t __attribute__((__always_inline__))
vreinterpret_p8_s16(int16x4_t __a)
{
    return (poly8x8_t)__a;
}

static __inline__ poly8x8_t __attribute__((__always_inline__))
vreinterpret_p8_u32(uint32x2_t __a)
{
    return (poly8x8_t)__a;
}

static __inline__ poly8x8_t __attribute__((__always_inline__))
vreinterpret_p8_s32(int32x2_t __a)
{
    return (poly8x8_t)__a;
}

static __inline__ poly8x8_t __attribute__((__always_inline__))
vreinterpret_p8_u64(uint64x1_t __a)
{
    return (poly8x8_t)__a;
}

static __inline__ poly8x8_t __attribute__((__always_inline__))
vreinterpret_p8_s64(int64x1_t __a)
{
    return (poly8x8_t)__a;
}

static __inline__ poly8x8_t __attribute__((__always_inline__))
vreinterpret_p8_f32(float32x2_t __a)
{
    return (poly8x8_t)__a;
}

static __inline__ poly8x8_t __attribute__((__always_inline__))
vreinterpret_p8_f64(float64x1_t __a)
{
    return (poly8x8_t)__a;
}

static __inline__ poly8x8_t __attribute__((__always_inline__))
vreinterpret_p8_p16(poly16x4_t __a)
{
    return (poly8x8_t)__a;
}

static __inline__ poly8x8_t __attribute__((__always_inline__))
vreinterpret_p8_p64(poly64x1_t __a)
{
    return (poly8x8_t)__a;
}

static __inline__ poly16x4_t __attribute__((__always_inline__))
vreinterpret_p16_u8(uint8x8_t __a)
{
    return (poly16x4_t)__a;
}

static __inline__ poly16x4_t __attribute__((__always_inline__))
vreinterpret_p16_s8(int8x8_t __a)
{
    return (poly16x4_t)__a;
}

static __inline__ poly16x4_t __attribute__((__always_inline__))
vreinterpret_p16_u16(uint16x4_t __a)
{
    return (poly16x4_t)__a;
}

static __inline__ poly16x4_t __attribute__((__always_inline__))
vreinterpret_p16_s16(int16x4_t __a)
{
    return (poly16x4_t)__a;
}

static __inline__ poly16x4_t __attribute__((__always_inline__))
vreinterpret_p16_u32(uint32x2_t __a)
{
    return (poly16x4_t)__a;
}

static __inline__ poly16x4_t __attribute__((__always_inline__))
vreinterpret_p16_s32(int32x2_t __a)
{
    return (poly16x4_t)__a;
}

static __inline__ poly16x4_t __attribute__((__always_inline__))
vreinterpret_p16_u64(uint64x1_t __a)
{
    return (poly16x4_t)__a;
}

static __inline__ poly16x4_t __attribute__((__always_inline__))
vreinterpret_p16_s64(int64x1_t __a)
{
    return (poly16x4_t)__a;
}

static __inline__ poly16x4_t __attribute__((__always_inline__))
vreinterpret_p16_f32(float32x2_t __a)
{
    return (poly16x4_t)__a;
}

static __inline__ poly16x4_t __attribute__((__always_inline__))
vreinterpret_p16_f64(float64x1_t __a)
{
    return (poly16x4_t)__a;
}

static __inline__ poly16x4_t __attribute__((__always_inline__))
vreinterpret_p16_p8(poly8x8_t __a)
{
    return (poly16x4_t)__a;
}

static __inline__ poly16x4_t __attribute__((__always_inline__))
vreinterpret_p16_p64(poly64x1_t __a)
{
    return (poly16x4_t)__a;
}

static __inline__ poly64x1_t __attribute__((__always_inline__))
vreinterpret_p64_u8(uint8x8_t __a)
{
    return (poly64x1_t)__a;
}

static __inline__ poly64x1_t __attribute__((__always_inline__))
vreinterpret_p64_s8(int8x8_t __a)
{
    return (poly64x1_t)__a;
}

static __inline__ poly64x1_t __attribute__((__always_inline__))
vreinterpret_p64_u16(uint16x4_t __a)
{
    return (poly64x1_t)__a;
}

static __inline__ poly64x1_t __attribute__((__always_inline__))
vreinterpret_p64_s16(int16x4_t __a)
{
    return (poly64x1_t)__a;
}

static __inline__ poly64x1_t __attribute__((__always_inline__))
vreinterpret_p64_u32(uint32x2_t __a)
{
    return (poly64x1_t)__a;
}

static __inline__ poly64x1_t __attribute__((__always_inline__))
vreinterpret_p64_s32(int32x2_t __a)
{
    return (poly64x1_t)__a;
}

static __inline__ poly64x1_t __attribute__((__always_inline__))
vreinterpret_p64_u64(uint64x1_t __a)
{
    return (poly64x1_t)__a;
}

static __inline__ poly64x1_t __attribute__((__always_inline__))
vreinterpret_p64_s64(int64x1_t __a)
{
    return (poly64x1_t)__a;
}

static __inline__ poly64x1_t __attribute__((__always_inline__))
vreinterpret_p64_f32(float32x2_t __a)
{
    return (poly64x1_t)__a;
}

static __inline__ poly64x1_t __attribute__((__always_inline__))
vreinterpret_p64_f64(float64x1_t __a)
{
    return (poly64x1_t)__a;
}

static __inline__ poly64x1_t __attribute__((__always_inline__))
vreinterpret_p64_p8(poly8x8_t __a)
{
    return (poly64x1_t)__a;
}

static __inline__ poly64x1_t __attribute__((__always_inline__))
vreinterpret_p64_p16(poly16x4_t __a)
{
    return (poly64x1_t)__a;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vdupq_n_u8(unsigned char __a)
{
    return (uint8x16_t){ __a, __a, __a, __a, __a, __a, __a, __a, __a, __a, __a, __a, __a, __a, __a, __a };
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vmovq_n_u8(unsigned char __a)
{
    return (uint8x16_t){ __a, __a, __a, __a, __a, __a, __a, __a, __a, __a, __a, __a, __a, __a, __a, __a };
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vld1q_u8(const unsigned char *__p)
{
    uint8x16_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1q_u8(unsigned char *__p, uint8x16_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ unsigned char __attribute__((__always_inline__))
vgetq_lane_u8(uint8x16_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vsetq_lane_u8(unsigned char __v, uint8x16_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vdupq_n_s8(signed char __a)
{
    return (int8x16_t){ __a, __a, __a, __a, __a, __a, __a, __a, __a, __a, __a, __a, __a, __a, __a, __a };
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vmovq_n_s8(signed char __a)
{
    return (int8x16_t){ __a, __a, __a, __a, __a, __a, __a, __a, __a, __a, __a, __a, __a, __a, __a, __a };
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vld1q_s8(const signed char *__p)
{
    int8x16_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1q_s8(signed char *__p, int8x16_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ signed char __attribute__((__always_inline__))
vgetq_lane_s8(int8x16_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vsetq_lane_s8(signed char __v, int8x16_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vdupq_n_u16(unsigned short __a)
{
    return (uint16x8_t){ __a, __a, __a, __a, __a, __a, __a, __a };
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vmovq_n_u16(unsigned short __a)
{
    return (uint16x8_t){ __a, __a, __a, __a, __a, __a, __a, __a };
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vld1q_u16(const unsigned short *__p)
{
    uint16x8_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1q_u16(unsigned short *__p, uint16x8_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ unsigned short __attribute__((__always_inline__))
vgetq_lane_u16(uint16x8_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vsetq_lane_u16(unsigned short __v, uint16x8_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vdupq_n_s16(short __a)
{
    return (int16x8_t){ __a, __a, __a, __a, __a, __a, __a, __a };
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vmovq_n_s16(short __a)
{
    return (int16x8_t){ __a, __a, __a, __a, __a, __a, __a, __a };
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vld1q_s16(const short *__p)
{
    int16x8_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1q_s16(short *__p, int16x8_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ short __attribute__((__always_inline__))
vgetq_lane_s16(int16x8_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vsetq_lane_s16(short __v, int16x8_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vdupq_n_u32(unsigned int __a)
{
    return (uint32x4_t){ __a, __a, __a, __a };
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vmovq_n_u32(unsigned int __a)
{
    return (uint32x4_t){ __a, __a, __a, __a };
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vld1q_u32(const unsigned int *__p)
{
    uint32x4_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1q_u32(unsigned int *__p, uint32x4_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ unsigned int __attribute__((__always_inline__))
vgetq_lane_u32(uint32x4_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vsetq_lane_u32(unsigned int __v, uint32x4_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vdupq_n_s32(int __a)
{
    return (int32x4_t){ __a, __a, __a, __a };
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vmovq_n_s32(int __a)
{
    return (int32x4_t){ __a, __a, __a, __a };
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vld1q_s32(const int *__p)
{
    int32x4_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1q_s32(int *__p, int32x4_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ int __attribute__((__always_inline__))
vgetq_lane_s32(int32x4_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vsetq_lane_s32(int __v, int32x4_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vdupq_n_u64(unsigned long long __a)
{
    return (uint64x2_t){ __a, __a };
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vmovq_n_u64(unsigned long long __a)
{
    return (uint64x2_t){ __a, __a };
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vld1q_u64(const unsigned long long *__p)
{
    uint64x2_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1q_u64(unsigned long long *__p, uint64x2_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ unsigned long long __attribute__((__always_inline__))
vgetq_lane_u64(uint64x2_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vsetq_lane_u64(unsigned long long __v, uint64x2_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vdupq_n_s64(long long __a)
{
    return (int64x2_t){ __a, __a };
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vmovq_n_s64(long long __a)
{
    return (int64x2_t){ __a, __a };
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vld1q_s64(const long long *__p)
{
    int64x2_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1q_s64(long long *__p, int64x2_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ long long __attribute__((__always_inline__))
vgetq_lane_s64(int64x2_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vsetq_lane_s64(long long __v, int64x2_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ float32x4_t __attribute__((__always_inline__))
vdupq_n_f32(float __a)
{
    return (float32x4_t){ __a, __a, __a, __a };
}

static __inline__ float32x4_t __attribute__((__always_inline__))
vmovq_n_f32(float __a)
{
    return (float32x4_t){ __a, __a, __a, __a };
}

static __inline__ float32x4_t __attribute__((__always_inline__))
vld1q_f32(const float *__p)
{
    float32x4_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1q_f32(float *__p, float32x4_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ float __attribute__((__always_inline__))
vgetq_lane_f32(float32x4_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ float32x4_t __attribute__((__always_inline__))
vsetq_lane_f32(float __v, float32x4_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ float64x2_t __attribute__((__always_inline__))
vdupq_n_f64(double __a)
{
    return (float64x2_t){ __a, __a };
}

static __inline__ float64x2_t __attribute__((__always_inline__))
vmovq_n_f64(double __a)
{
    return (float64x2_t){ __a, __a };
}

static __inline__ float64x2_t __attribute__((__always_inline__))
vld1q_f64(const double *__p)
{
    float64x2_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1q_f64(double *__p, float64x2_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ double __attribute__((__always_inline__))
vgetq_lane_f64(float64x2_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ float64x2_t __attribute__((__always_inline__))
vsetq_lane_f64(double __v, float64x2_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ poly8x16_t __attribute__((__always_inline__))
vld1q_p8(const unsigned char *__p)
{
    poly8x16_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1q_p8(unsigned char *__p, poly8x16_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ unsigned char __attribute__((__always_inline__))
vgetq_lane_p8(poly8x16_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ poly8x16_t __attribute__((__always_inline__))
vsetq_lane_p8(unsigned char __v, poly8x16_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ poly16x8_t __attribute__((__always_inline__))
vld1q_p16(const unsigned short *__p)
{
    poly16x8_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1q_p16(unsigned short *__p, poly16x8_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ unsigned short __attribute__((__always_inline__))
vgetq_lane_p16(poly16x8_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ poly16x8_t __attribute__((__always_inline__))
vsetq_lane_p16(unsigned short __v, poly16x8_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ poly64x2_t __attribute__((__always_inline__))
vld1q_p64(const unsigned long long *__p)
{
    poly64x2_t __ret;
    __builtin_memcpy(&__ret, __p, sizeof __ret);
    return __ret;
}

static __inline__ void __attribute__((__always_inline__))
vst1q_p64(unsigned long long *__p, poly64x2_t __a)
{
    __builtin_memcpy(__p, &__a, sizeof __a);
}

static __inline__ unsigned long long __attribute__((__always_inline__))
vgetq_lane_p64(poly64x2_t __a, int __lane)
{
    return __a[__lane];
}

static __inline__ poly64x2_t __attribute__((__always_inline__))
vsetq_lane_p64(unsigned long long __v, poly64x2_t __a, int __lane)
{
    __a[__lane] = __v;
    return __a;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vaddq_u8(uint8x16_t __a, uint8x16_t __b)
{
    return __a + __b;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vsubq_u8(uint8x16_t __a, uint8x16_t __b)
{
    return __a - __b;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vmulq_u8(uint8x16_t __a, uint8x16_t __b)
{
    return __a * __b;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vceqq_u8(uint8x16_t __a, uint8x16_t __b)
{
    return (uint8x16_t)(__a == __b);
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vcgeq_u8(uint8x16_t __a, uint8x16_t __b)
{
    return (uint8x16_t)(__a >= __b);
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vcgtq_u8(uint8x16_t __a, uint8x16_t __b)
{
    return (uint8x16_t)(__a > __b);
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vcleq_u8(uint8x16_t __a, uint8x16_t __b)
{
    return (uint8x16_t)(__a <= __b);
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vcltq_u8(uint8x16_t __a, uint8x16_t __b)
{
    return (uint8x16_t)(__a < __b);
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vbslq_u8(uint8x16_t __s, uint8x16_t __a, uint8x16_t __b)
{
    return (uint8x16_t)((__s & (uint8x16_t)__a) | (~__s & (uint8x16_t)__b));
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vaddq_s8(int8x16_t __a, int8x16_t __b)
{
    return __a + __b;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vsubq_s8(int8x16_t __a, int8x16_t __b)
{
    return __a - __b;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vmulq_s8(int8x16_t __a, int8x16_t __b)
{
    return __a * __b;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vceqq_s8(int8x16_t __a, int8x16_t __b)
{
    return (uint8x16_t)(__a == __b);
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vcgeq_s8(int8x16_t __a, int8x16_t __b)
{
    return (uint8x16_t)(__a >= __b);
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vcgtq_s8(int8x16_t __a, int8x16_t __b)
{
    return (uint8x16_t)(__a > __b);
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vcleq_s8(int8x16_t __a, int8x16_t __b)
{
    return (uint8x16_t)(__a <= __b);
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vcltq_s8(int8x16_t __a, int8x16_t __b)
{
    return (uint8x16_t)(__a < __b);
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vnegq_s8(int8x16_t __a)
{
    return -__a;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vbslq_s8(uint8x16_t __s, int8x16_t __a, int8x16_t __b)
{
    return (int8x16_t)((__s & (uint8x16_t)__a) | (~__s & (uint8x16_t)__b));
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vaddq_u16(uint16x8_t __a, uint16x8_t __b)
{
    return __a + __b;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vsubq_u16(uint16x8_t __a, uint16x8_t __b)
{
    return __a - __b;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vmulq_u16(uint16x8_t __a, uint16x8_t __b)
{
    return __a * __b;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vceqq_u16(uint16x8_t __a, uint16x8_t __b)
{
    return (uint16x8_t)(__a == __b);
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vcgeq_u16(uint16x8_t __a, uint16x8_t __b)
{
    return (uint16x8_t)(__a >= __b);
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vcgtq_u16(uint16x8_t __a, uint16x8_t __b)
{
    return (uint16x8_t)(__a > __b);
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vcleq_u16(uint16x8_t __a, uint16x8_t __b)
{
    return (uint16x8_t)(__a <= __b);
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vcltq_u16(uint16x8_t __a, uint16x8_t __b)
{
    return (uint16x8_t)(__a < __b);
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vbslq_u16(uint16x8_t __s, uint16x8_t __a, uint16x8_t __b)
{
    return (uint16x8_t)((__s & (uint16x8_t)__a) | (~__s & (uint16x8_t)__b));
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vaddq_s16(int16x8_t __a, int16x8_t __b)
{
    return __a + __b;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vsubq_s16(int16x8_t __a, int16x8_t __b)
{
    return __a - __b;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vmulq_s16(int16x8_t __a, int16x8_t __b)
{
    return __a * __b;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vceqq_s16(int16x8_t __a, int16x8_t __b)
{
    return (uint16x8_t)(__a == __b);
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vcgeq_s16(int16x8_t __a, int16x8_t __b)
{
    return (uint16x8_t)(__a >= __b);
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vcgtq_s16(int16x8_t __a, int16x8_t __b)
{
    return (uint16x8_t)(__a > __b);
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vcleq_s16(int16x8_t __a, int16x8_t __b)
{
    return (uint16x8_t)(__a <= __b);
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vcltq_s16(int16x8_t __a, int16x8_t __b)
{
    return (uint16x8_t)(__a < __b);
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vnegq_s16(int16x8_t __a)
{
    return -__a;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vbslq_s16(uint16x8_t __s, int16x8_t __a, int16x8_t __b)
{
    return (int16x8_t)((__s & (uint16x8_t)__a) | (~__s & (uint16x8_t)__b));
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vaddq_u32(uint32x4_t __a, uint32x4_t __b)
{
    return __a + __b;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vsubq_u32(uint32x4_t __a, uint32x4_t __b)
{
    return __a - __b;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vmulq_u32(uint32x4_t __a, uint32x4_t __b)
{
    return __a * __b;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vceqq_u32(uint32x4_t __a, uint32x4_t __b)
{
    return (uint32x4_t)(__a == __b);
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vcgeq_u32(uint32x4_t __a, uint32x4_t __b)
{
    return (uint32x4_t)(__a >= __b);
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vcgtq_u32(uint32x4_t __a, uint32x4_t __b)
{
    return (uint32x4_t)(__a > __b);
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vcleq_u32(uint32x4_t __a, uint32x4_t __b)
{
    return (uint32x4_t)(__a <= __b);
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vcltq_u32(uint32x4_t __a, uint32x4_t __b)
{
    return (uint32x4_t)(__a < __b);
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vbslq_u32(uint32x4_t __s, uint32x4_t __a, uint32x4_t __b)
{
    return (uint32x4_t)((__s & (uint32x4_t)__a) | (~__s & (uint32x4_t)__b));
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vaddq_s32(int32x4_t __a, int32x4_t __b)
{
    return __a + __b;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vsubq_s32(int32x4_t __a, int32x4_t __b)
{
    return __a - __b;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vmulq_s32(int32x4_t __a, int32x4_t __b)
{
    return __a * __b;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vceqq_s32(int32x4_t __a, int32x4_t __b)
{
    return (uint32x4_t)(__a == __b);
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vcgeq_s32(int32x4_t __a, int32x4_t __b)
{
    return (uint32x4_t)(__a >= __b);
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vcgtq_s32(int32x4_t __a, int32x4_t __b)
{
    return (uint32x4_t)(__a > __b);
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vcleq_s32(int32x4_t __a, int32x4_t __b)
{
    return (uint32x4_t)(__a <= __b);
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vcltq_s32(int32x4_t __a, int32x4_t __b)
{
    return (uint32x4_t)(__a < __b);
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vnegq_s32(int32x4_t __a)
{
    return -__a;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vbslq_s32(uint32x4_t __s, int32x4_t __a, int32x4_t __b)
{
    return (int32x4_t)((__s & (uint32x4_t)__a) | (~__s & (uint32x4_t)__b));
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vaddq_u64(uint64x2_t __a, uint64x2_t __b)
{
    return __a + __b;
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vsubq_u64(uint64x2_t __a, uint64x2_t __b)
{
    return __a - __b;
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vceqq_u64(uint64x2_t __a, uint64x2_t __b)
{
    return (uint64x2_t)(__a == __b);
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vcgeq_u64(uint64x2_t __a, uint64x2_t __b)
{
    return (uint64x2_t)(__a >= __b);
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vcgtq_u64(uint64x2_t __a, uint64x2_t __b)
{
    return (uint64x2_t)(__a > __b);
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vcleq_u64(uint64x2_t __a, uint64x2_t __b)
{
    return (uint64x2_t)(__a <= __b);
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vcltq_u64(uint64x2_t __a, uint64x2_t __b)
{
    return (uint64x2_t)(__a < __b);
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vbslq_u64(uint64x2_t __s, uint64x2_t __a, uint64x2_t __b)
{
    return (uint64x2_t)((__s & (uint64x2_t)__a) | (~__s & (uint64x2_t)__b));
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vaddq_s64(int64x2_t __a, int64x2_t __b)
{
    return __a + __b;
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vsubq_s64(int64x2_t __a, int64x2_t __b)
{
    return __a - __b;
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vceqq_s64(int64x2_t __a, int64x2_t __b)
{
    return (uint64x2_t)(__a == __b);
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vcgeq_s64(int64x2_t __a, int64x2_t __b)
{
    return (uint64x2_t)(__a >= __b);
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vcgtq_s64(int64x2_t __a, int64x2_t __b)
{
    return (uint64x2_t)(__a > __b);
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vcleq_s64(int64x2_t __a, int64x2_t __b)
{
    return (uint64x2_t)(__a <= __b);
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vcltq_s64(int64x2_t __a, int64x2_t __b)
{
    return (uint64x2_t)(__a < __b);
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vnegq_s64(int64x2_t __a)
{
    return -__a;
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vbslq_s64(uint64x2_t __s, int64x2_t __a, int64x2_t __b)
{
    return (int64x2_t)((__s & (uint64x2_t)__a) | (~__s & (uint64x2_t)__b));
}

static __inline__ float32x4_t __attribute__((__always_inline__))
vaddq_f32(float32x4_t __a, float32x4_t __b)
{
    return __a + __b;
}

static __inline__ float32x4_t __attribute__((__always_inline__))
vsubq_f32(float32x4_t __a, float32x4_t __b)
{
    return __a - __b;
}

static __inline__ float32x4_t __attribute__((__always_inline__))
vmulq_f32(float32x4_t __a, float32x4_t __b)
{
    return __a * __b;
}

static __inline__ float32x4_t __attribute__((__always_inline__))
vdivq_f32(float32x4_t __a, float32x4_t __b)
{
    return __a / __b;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vceqq_f32(float32x4_t __a, float32x4_t __b)
{
    return (uint32x4_t)(__a == __b);
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vcgeq_f32(float32x4_t __a, float32x4_t __b)
{
    return (uint32x4_t)(__a >= __b);
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vcgtq_f32(float32x4_t __a, float32x4_t __b)
{
    return (uint32x4_t)(__a > __b);
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vcleq_f32(float32x4_t __a, float32x4_t __b)
{
    return (uint32x4_t)(__a <= __b);
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vcltq_f32(float32x4_t __a, float32x4_t __b)
{
    return (uint32x4_t)(__a < __b);
}

static __inline__ float32x4_t __attribute__((__always_inline__))
vnegq_f32(float32x4_t __a)
{
    return -__a;
}

static __inline__ float32x4_t __attribute__((__always_inline__))
vbslq_f32(uint32x4_t __s, float32x4_t __a, float32x4_t __b)
{
    return (float32x4_t)((__s & (uint32x4_t)__a) | (~__s & (uint32x4_t)__b));
}

static __inline__ float64x2_t __attribute__((__always_inline__))
vaddq_f64(float64x2_t __a, float64x2_t __b)
{
    return __a + __b;
}

static __inline__ float64x2_t __attribute__((__always_inline__))
vsubq_f64(float64x2_t __a, float64x2_t __b)
{
    return __a - __b;
}

static __inline__ float64x2_t __attribute__((__always_inline__))
vmulq_f64(float64x2_t __a, float64x2_t __b)
{
    return __a * __b;
}

static __inline__ float64x2_t __attribute__((__always_inline__))
vdivq_f64(float64x2_t __a, float64x2_t __b)
{
    return __a / __b;
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vceqq_f64(float64x2_t __a, float64x2_t __b)
{
    return (uint64x2_t)(__a == __b);
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vcgeq_f64(float64x2_t __a, float64x2_t __b)
{
    return (uint64x2_t)(__a >= __b);
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vcgtq_f64(float64x2_t __a, float64x2_t __b)
{
    return (uint64x2_t)(__a > __b);
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vcleq_f64(float64x2_t __a, float64x2_t __b)
{
    return (uint64x2_t)(__a <= __b);
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vcltq_f64(float64x2_t __a, float64x2_t __b)
{
    return (uint64x2_t)(__a < __b);
}

static __inline__ float64x2_t __attribute__((__always_inline__))
vnegq_f64(float64x2_t __a)
{
    return -__a;
}

static __inline__ float64x2_t __attribute__((__always_inline__))
vbslq_f64(uint64x2_t __s, float64x2_t __a, float64x2_t __b)
{
    return (float64x2_t)((__s & (uint64x2_t)__a) | (~__s & (uint64x2_t)__b));
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vandq_u8(uint8x16_t __a, uint8x16_t __b)
{
    return __a & __b;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vorrq_u8(uint8x16_t __a, uint8x16_t __b)
{
    return __a | __b;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
veorq_u8(uint8x16_t __a, uint8x16_t __b)
{
    return __a ^ __b;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vbicq_u8(uint8x16_t __a, uint8x16_t __b)
{
    return __a & ~__b;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vornq_u8(uint8x16_t __a, uint8x16_t __b)
{
    return __a | ~__b;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vtstq_u8(uint8x16_t __a, uint8x16_t __b)
{
    return (uint8x16_t)((__a & __b) != 0);
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vmvnq_u8(uint8x16_t __a)
{
    return ~__a;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vmlaq_u8(uint8x16_t __a, uint8x16_t __b, uint8x16_t __c)
{
    return __a + __b * __c;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vmlsq_u8(uint8x16_t __a, uint8x16_t __b, uint8x16_t __c)
{
    return __a - __b * __c;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vshlq_n_u8(uint8x16_t __a, int __n)
{
    return __a << __n;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vshrq_n_u8(uint8x16_t __a, int __n)
{
    if (__n == 8)
        return __a ^ __a;
    return __a >> __n;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vandq_s8(int8x16_t __a, int8x16_t __b)
{
    return __a & __b;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vorrq_s8(int8x16_t __a, int8x16_t __b)
{
    return __a | __b;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
veorq_s8(int8x16_t __a, int8x16_t __b)
{
    return __a ^ __b;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vbicq_s8(int8x16_t __a, int8x16_t __b)
{
    return __a & ~__b;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vornq_s8(int8x16_t __a, int8x16_t __b)
{
    return __a | ~__b;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vtstq_s8(int8x16_t __a, int8x16_t __b)
{
    return (uint8x16_t)((__a & __b) != 0);
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vmvnq_s8(int8x16_t __a)
{
    return ~__a;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vmlaq_s8(int8x16_t __a, int8x16_t __b, int8x16_t __c)
{
    return __a + __b * __c;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vmlsq_s8(int8x16_t __a, int8x16_t __b, int8x16_t __c)
{
    return __a - __b * __c;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vshlq_n_s8(int8x16_t __a, int __n)
{
    return __a << __n;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vshrq_n_s8(int8x16_t __a, int __n)
{
    return __a >> (__n == 8 ? 7 : __n);
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vandq_u16(uint16x8_t __a, uint16x8_t __b)
{
    return __a & __b;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vorrq_u16(uint16x8_t __a, uint16x8_t __b)
{
    return __a | __b;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
veorq_u16(uint16x8_t __a, uint16x8_t __b)
{
    return __a ^ __b;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vbicq_u16(uint16x8_t __a, uint16x8_t __b)
{
    return __a & ~__b;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vornq_u16(uint16x8_t __a, uint16x8_t __b)
{
    return __a | ~__b;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vtstq_u16(uint16x8_t __a, uint16x8_t __b)
{
    return (uint16x8_t)((__a & __b) != 0);
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vmvnq_u16(uint16x8_t __a)
{
    return ~__a;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vmlaq_u16(uint16x8_t __a, uint16x8_t __b, uint16x8_t __c)
{
    return __a + __b * __c;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vmlsq_u16(uint16x8_t __a, uint16x8_t __b, uint16x8_t __c)
{
    return __a - __b * __c;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vshlq_n_u16(uint16x8_t __a, int __n)
{
    return __a << __n;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vshrq_n_u16(uint16x8_t __a, int __n)
{
    if (__n == 16)
        return __a ^ __a;
    return __a >> __n;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vandq_s16(int16x8_t __a, int16x8_t __b)
{
    return __a & __b;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vorrq_s16(int16x8_t __a, int16x8_t __b)
{
    return __a | __b;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
veorq_s16(int16x8_t __a, int16x8_t __b)
{
    return __a ^ __b;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vbicq_s16(int16x8_t __a, int16x8_t __b)
{
    return __a & ~__b;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vornq_s16(int16x8_t __a, int16x8_t __b)
{
    return __a | ~__b;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vtstq_s16(int16x8_t __a, int16x8_t __b)
{
    return (uint16x8_t)((__a & __b) != 0);
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vmvnq_s16(int16x8_t __a)
{
    return ~__a;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vmlaq_s16(int16x8_t __a, int16x8_t __b, int16x8_t __c)
{
    return __a + __b * __c;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vmlsq_s16(int16x8_t __a, int16x8_t __b, int16x8_t __c)
{
    return __a - __b * __c;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vshlq_n_s16(int16x8_t __a, int __n)
{
    return __a << __n;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vshrq_n_s16(int16x8_t __a, int __n)
{
    return __a >> (__n == 16 ? 15 : __n);
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vandq_u32(uint32x4_t __a, uint32x4_t __b)
{
    return __a & __b;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vorrq_u32(uint32x4_t __a, uint32x4_t __b)
{
    return __a | __b;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
veorq_u32(uint32x4_t __a, uint32x4_t __b)
{
    return __a ^ __b;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vbicq_u32(uint32x4_t __a, uint32x4_t __b)
{
    return __a & ~__b;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vornq_u32(uint32x4_t __a, uint32x4_t __b)
{
    return __a | ~__b;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vtstq_u32(uint32x4_t __a, uint32x4_t __b)
{
    return (uint32x4_t)((__a & __b) != 0);
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vmvnq_u32(uint32x4_t __a)
{
    return ~__a;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vmlaq_u32(uint32x4_t __a, uint32x4_t __b, uint32x4_t __c)
{
    return __a + __b * __c;
}

/* By-scalar multiply, multiply-accumulate and multiply-subtract:
 * vmul[q]_n_T(a, s) = a * s, vmla[q]_n_T(a, b, s) = a + b * s,
 * vmls[q]_n_T(a, b, s) = a - b * s, the scalar broadcast to every lane. */
#define __CCC_BY_SCALAR(V, S, SUF)                                              \
    static __inline__ V __attribute__((__always_inline__))                     \
    vmul##SUF(V __a, S __s) { return __a * __s; }                              \
    static __inline__ V __attribute__((__always_inline__))                     \
    vmla##SUF(V __a, V __b, S __s) { return __a + __b * __s; }                 \
    static __inline__ V __attribute__((__always_inline__))                     \
    vmls##SUF(V __a, V __b, S __s) { return __a - __b * __s; }
__CCC_BY_SCALAR(uint16x4_t, uint16_t, _n_u16)
__CCC_BY_SCALAR(int16x4_t, int16_t, _n_s16)
__CCC_BY_SCALAR(uint32x2_t, uint32_t, _n_u32)
__CCC_BY_SCALAR(int32x2_t, int32_t, _n_s32)
__CCC_BY_SCALAR(float32x2_t, float32_t, _n_f32)
__CCC_BY_SCALAR(uint16x8_t, uint16_t, q_n_u16)
__CCC_BY_SCALAR(int16x8_t, int16_t, q_n_s16)
__CCC_BY_SCALAR(uint32x4_t, uint32_t, q_n_u32)
__CCC_BY_SCALAR(int32x4_t, int32_t, q_n_s32)
__CCC_BY_SCALAR(float32x4_t, float32_t, q_n_f32)
#undef __CCC_BY_SCALAR

static __inline__ uint32x4_t __attribute__((__always_inline__))
vmlsq_u32(uint32x4_t __a, uint32x4_t __b, uint32x4_t __c)
{
    return __a - __b * __c;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vshlq_n_u32(uint32x4_t __a, int __n)
{
    return __a << __n;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vshrq_n_u32(uint32x4_t __a, int __n)
{
    if (__n == 32)
        return __a ^ __a;
    return __a >> __n;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vandq_s32(int32x4_t __a, int32x4_t __b)
{
    return __a & __b;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vorrq_s32(int32x4_t __a, int32x4_t __b)
{
    return __a | __b;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
veorq_s32(int32x4_t __a, int32x4_t __b)
{
    return __a ^ __b;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vbicq_s32(int32x4_t __a, int32x4_t __b)
{
    return __a & ~__b;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vornq_s32(int32x4_t __a, int32x4_t __b)
{
    return __a | ~__b;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vtstq_s32(int32x4_t __a, int32x4_t __b)
{
    return (uint32x4_t)((__a & __b) != 0);
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vmvnq_s32(int32x4_t __a)
{
    return ~__a;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vmlaq_s32(int32x4_t __a, int32x4_t __b, int32x4_t __c)
{
    return __a + __b * __c;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vmlsq_s32(int32x4_t __a, int32x4_t __b, int32x4_t __c)
{
    return __a - __b * __c;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vshlq_n_s32(int32x4_t __a, int __n)
{
    return __a << __n;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vshrq_n_s32(int32x4_t __a, int __n)
{
    return __a >> (__n == 32 ? 31 : __n);
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vandq_u64(uint64x2_t __a, uint64x2_t __b)
{
    return __a & __b;
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vorrq_u64(uint64x2_t __a, uint64x2_t __b)
{
    return __a | __b;
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
veorq_u64(uint64x2_t __a, uint64x2_t __b)
{
    return __a ^ __b;
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vbicq_u64(uint64x2_t __a, uint64x2_t __b)
{
    return __a & ~__b;
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vornq_u64(uint64x2_t __a, uint64x2_t __b)
{
    return __a | ~__b;
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vtstq_u64(uint64x2_t __a, uint64x2_t __b)
{
    return (uint64x2_t)((__a & __b) != 0);
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vshlq_n_u64(uint64x2_t __a, int __n)
{
    return __a << __n;
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vshrq_n_u64(uint64x2_t __a, int __n)
{
    if (__n == 64)
        return __a ^ __a;
    return __a >> __n;
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vandq_s64(int64x2_t __a, int64x2_t __b)
{
    return __a & __b;
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vorrq_s64(int64x2_t __a, int64x2_t __b)
{
    return __a | __b;
}

static __inline__ int64x2_t __attribute__((__always_inline__))
veorq_s64(int64x2_t __a, int64x2_t __b)
{
    return __a ^ __b;
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vbicq_s64(int64x2_t __a, int64x2_t __b)
{
    return __a & ~__b;
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vornq_s64(int64x2_t __a, int64x2_t __b)
{
    return __a | ~__b;
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vtstq_s64(int64x2_t __a, int64x2_t __b)
{
    return (uint64x2_t)((__a & __b) != 0);
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vshlq_n_s64(int64x2_t __a, int __n)
{
    return __a << __n;
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vshrq_n_s64(int64x2_t __a, int __n)
{
    return __a >> (__n == 64 ? 63 : __n);
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vreinterpretq_u8_s8(int8x16_t __a)
{
    return (uint8x16_t)__a;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vreinterpretq_u8_u16(uint16x8_t __a)
{
    return (uint8x16_t)__a;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vreinterpretq_u8_s16(int16x8_t __a)
{
    return (uint8x16_t)__a;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vreinterpretq_u8_u32(uint32x4_t __a)
{
    return (uint8x16_t)__a;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vreinterpretq_u8_s32(int32x4_t __a)
{
    return (uint8x16_t)__a;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vreinterpretq_u8_u64(uint64x2_t __a)
{
    return (uint8x16_t)__a;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vreinterpretq_u8_s64(int64x2_t __a)
{
    return (uint8x16_t)__a;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vreinterpretq_u8_f32(float32x4_t __a)
{
    return (uint8x16_t)__a;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vreinterpretq_u8_f64(float64x2_t __a)
{
    return (uint8x16_t)__a;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vreinterpretq_u8_p8(poly8x16_t __a)
{
    return (uint8x16_t)__a;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vreinterpretq_u8_p16(poly16x8_t __a)
{
    return (uint8x16_t)__a;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vreinterpretq_u8_p64(poly64x2_t __a)
{
    return (uint8x16_t)__a;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vreinterpretq_s8_u8(uint8x16_t __a)
{
    return (int8x16_t)__a;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vreinterpretq_s8_u16(uint16x8_t __a)
{
    return (int8x16_t)__a;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vreinterpretq_s8_s16(int16x8_t __a)
{
    return (int8x16_t)__a;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vreinterpretq_s8_u32(uint32x4_t __a)
{
    return (int8x16_t)__a;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vreinterpretq_s8_s32(int32x4_t __a)
{
    return (int8x16_t)__a;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vreinterpretq_s8_u64(uint64x2_t __a)
{
    return (int8x16_t)__a;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vreinterpretq_s8_s64(int64x2_t __a)
{
    return (int8x16_t)__a;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vreinterpretq_s8_f32(float32x4_t __a)
{
    return (int8x16_t)__a;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vreinterpretq_s8_f64(float64x2_t __a)
{
    return (int8x16_t)__a;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vreinterpretq_s8_p8(poly8x16_t __a)
{
    return (int8x16_t)__a;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vreinterpretq_s8_p16(poly16x8_t __a)
{
    return (int8x16_t)__a;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vreinterpretq_s8_p64(poly64x2_t __a)
{
    return (int8x16_t)__a;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vreinterpretq_u16_u8(uint8x16_t __a)
{
    return (uint16x8_t)__a;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vreinterpretq_u16_s8(int8x16_t __a)
{
    return (uint16x8_t)__a;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vreinterpretq_u16_s16(int16x8_t __a)
{
    return (uint16x8_t)__a;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vreinterpretq_u16_u32(uint32x4_t __a)
{
    return (uint16x8_t)__a;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vreinterpretq_u16_s32(int32x4_t __a)
{
    return (uint16x8_t)__a;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vreinterpretq_u16_u64(uint64x2_t __a)
{
    return (uint16x8_t)__a;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vreinterpretq_u16_s64(int64x2_t __a)
{
    return (uint16x8_t)__a;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vreinterpretq_u16_f32(float32x4_t __a)
{
    return (uint16x8_t)__a;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vreinterpretq_u16_f64(float64x2_t __a)
{
    return (uint16x8_t)__a;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vreinterpretq_u16_p8(poly8x16_t __a)
{
    return (uint16x8_t)__a;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vreinterpretq_u16_p16(poly16x8_t __a)
{
    return (uint16x8_t)__a;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vreinterpretq_u16_p64(poly64x2_t __a)
{
    return (uint16x8_t)__a;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vreinterpretq_s16_u8(uint8x16_t __a)
{
    return (int16x8_t)__a;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vreinterpretq_s16_s8(int8x16_t __a)
{
    return (int16x8_t)__a;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vreinterpretq_s16_u16(uint16x8_t __a)
{
    return (int16x8_t)__a;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vreinterpretq_s16_u32(uint32x4_t __a)
{
    return (int16x8_t)__a;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vreinterpretq_s16_s32(int32x4_t __a)
{
    return (int16x8_t)__a;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vreinterpretq_s16_u64(uint64x2_t __a)
{
    return (int16x8_t)__a;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vreinterpretq_s16_s64(int64x2_t __a)
{
    return (int16x8_t)__a;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vreinterpretq_s16_f32(float32x4_t __a)
{
    return (int16x8_t)__a;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vreinterpretq_s16_f64(float64x2_t __a)
{
    return (int16x8_t)__a;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vreinterpretq_s16_p8(poly8x16_t __a)
{
    return (int16x8_t)__a;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vreinterpretq_s16_p16(poly16x8_t __a)
{
    return (int16x8_t)__a;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vreinterpretq_s16_p64(poly64x2_t __a)
{
    return (int16x8_t)__a;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vreinterpretq_u32_u8(uint8x16_t __a)
{
    return (uint32x4_t)__a;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vreinterpretq_u32_s8(int8x16_t __a)
{
    return (uint32x4_t)__a;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vreinterpretq_u32_u16(uint16x8_t __a)
{
    return (uint32x4_t)__a;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vreinterpretq_u32_s16(int16x8_t __a)
{
    return (uint32x4_t)__a;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vreinterpretq_u32_s32(int32x4_t __a)
{
    return (uint32x4_t)__a;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vreinterpretq_u32_u64(uint64x2_t __a)
{
    return (uint32x4_t)__a;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vreinterpretq_u32_s64(int64x2_t __a)
{
    return (uint32x4_t)__a;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vreinterpretq_u32_f32(float32x4_t __a)
{
    return (uint32x4_t)__a;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vreinterpretq_u32_f64(float64x2_t __a)
{
    return (uint32x4_t)__a;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vreinterpretq_u32_p8(poly8x16_t __a)
{
    return (uint32x4_t)__a;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vreinterpretq_u32_p16(poly16x8_t __a)
{
    return (uint32x4_t)__a;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vreinterpretq_u32_p64(poly64x2_t __a)
{
    return (uint32x4_t)__a;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vreinterpretq_s32_u8(uint8x16_t __a)
{
    return (int32x4_t)__a;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vreinterpretq_s32_s8(int8x16_t __a)
{
    return (int32x4_t)__a;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vreinterpretq_s32_u16(uint16x8_t __a)
{
    return (int32x4_t)__a;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vreinterpretq_s32_s16(int16x8_t __a)
{
    return (int32x4_t)__a;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vreinterpretq_s32_u32(uint32x4_t __a)
{
    return (int32x4_t)__a;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vreinterpretq_s32_u64(uint64x2_t __a)
{
    return (int32x4_t)__a;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vreinterpretq_s32_s64(int64x2_t __a)
{
    return (int32x4_t)__a;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vreinterpretq_s32_f32(float32x4_t __a)
{
    return (int32x4_t)__a;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vreinterpretq_s32_f64(float64x2_t __a)
{
    return (int32x4_t)__a;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vreinterpretq_s32_p8(poly8x16_t __a)
{
    return (int32x4_t)__a;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vreinterpretq_s32_p16(poly16x8_t __a)
{
    return (int32x4_t)__a;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vreinterpretq_s32_p64(poly64x2_t __a)
{
    return (int32x4_t)__a;
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vreinterpretq_u64_u8(uint8x16_t __a)
{
    return (uint64x2_t)__a;
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vreinterpretq_u64_s8(int8x16_t __a)
{
    return (uint64x2_t)__a;
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vreinterpretq_u64_u16(uint16x8_t __a)
{
    return (uint64x2_t)__a;
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vreinterpretq_u64_s16(int16x8_t __a)
{
    return (uint64x2_t)__a;
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vreinterpretq_u64_u32(uint32x4_t __a)
{
    return (uint64x2_t)__a;
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vreinterpretq_u64_s32(int32x4_t __a)
{
    return (uint64x2_t)__a;
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vreinterpretq_u64_s64(int64x2_t __a)
{
    return (uint64x2_t)__a;
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vreinterpretq_u64_f32(float32x4_t __a)
{
    return (uint64x2_t)__a;
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vreinterpretq_u64_f64(float64x2_t __a)
{
    return (uint64x2_t)__a;
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vreinterpretq_u64_p8(poly8x16_t __a)
{
    return (uint64x2_t)__a;
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vreinterpretq_u64_p16(poly16x8_t __a)
{
    return (uint64x2_t)__a;
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vreinterpretq_u64_p64(poly64x2_t __a)
{
    return (uint64x2_t)__a;
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vreinterpretq_s64_u8(uint8x16_t __a)
{
    return (int64x2_t)__a;
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vreinterpretq_s64_s8(int8x16_t __a)
{
    return (int64x2_t)__a;
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vreinterpretq_s64_u16(uint16x8_t __a)
{
    return (int64x2_t)__a;
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vreinterpretq_s64_s16(int16x8_t __a)
{
    return (int64x2_t)__a;
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vreinterpretq_s64_u32(uint32x4_t __a)
{
    return (int64x2_t)__a;
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vreinterpretq_s64_s32(int32x4_t __a)
{
    return (int64x2_t)__a;
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vreinterpretq_s64_u64(uint64x2_t __a)
{
    return (int64x2_t)__a;
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vreinterpretq_s64_f32(float32x4_t __a)
{
    return (int64x2_t)__a;
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vreinterpretq_s64_f64(float64x2_t __a)
{
    return (int64x2_t)__a;
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vreinterpretq_s64_p8(poly8x16_t __a)
{
    return (int64x2_t)__a;
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vreinterpretq_s64_p16(poly16x8_t __a)
{
    return (int64x2_t)__a;
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vreinterpretq_s64_p64(poly64x2_t __a)
{
    return (int64x2_t)__a;
}

static __inline__ float32x4_t __attribute__((__always_inline__))
vreinterpretq_f32_u8(uint8x16_t __a)
{
    return (float32x4_t)__a;
}

static __inline__ float32x4_t __attribute__((__always_inline__))
vreinterpretq_f32_s8(int8x16_t __a)
{
    return (float32x4_t)__a;
}

static __inline__ float32x4_t __attribute__((__always_inline__))
vreinterpretq_f32_u16(uint16x8_t __a)
{
    return (float32x4_t)__a;
}

static __inline__ float32x4_t __attribute__((__always_inline__))
vreinterpretq_f32_s16(int16x8_t __a)
{
    return (float32x4_t)__a;
}

static __inline__ float32x4_t __attribute__((__always_inline__))
vreinterpretq_f32_u32(uint32x4_t __a)
{
    return (float32x4_t)__a;
}

static __inline__ float32x4_t __attribute__((__always_inline__))
vreinterpretq_f32_s32(int32x4_t __a)
{
    return (float32x4_t)__a;
}

static __inline__ float32x4_t __attribute__((__always_inline__))
vreinterpretq_f32_u64(uint64x2_t __a)
{
    return (float32x4_t)__a;
}

static __inline__ float32x4_t __attribute__((__always_inline__))
vreinterpretq_f32_s64(int64x2_t __a)
{
    return (float32x4_t)__a;
}

static __inline__ float32x4_t __attribute__((__always_inline__))
vreinterpretq_f32_f64(float64x2_t __a)
{
    return (float32x4_t)__a;
}

static __inline__ float32x4_t __attribute__((__always_inline__))
vreinterpretq_f32_p8(poly8x16_t __a)
{
    return (float32x4_t)__a;
}

static __inline__ float32x4_t __attribute__((__always_inline__))
vreinterpretq_f32_p16(poly16x8_t __a)
{
    return (float32x4_t)__a;
}

static __inline__ float32x4_t __attribute__((__always_inline__))
vreinterpretq_f32_p64(poly64x2_t __a)
{
    return (float32x4_t)__a;
}

static __inline__ float64x2_t __attribute__((__always_inline__))
vreinterpretq_f64_u8(uint8x16_t __a)
{
    return (float64x2_t)__a;
}

static __inline__ float64x2_t __attribute__((__always_inline__))
vreinterpretq_f64_s8(int8x16_t __a)
{
    return (float64x2_t)__a;
}

static __inline__ float64x2_t __attribute__((__always_inline__))
vreinterpretq_f64_u16(uint16x8_t __a)
{
    return (float64x2_t)__a;
}

static __inline__ float64x2_t __attribute__((__always_inline__))
vreinterpretq_f64_s16(int16x8_t __a)
{
    return (float64x2_t)__a;
}

static __inline__ float64x2_t __attribute__((__always_inline__))
vreinterpretq_f64_u32(uint32x4_t __a)
{
    return (float64x2_t)__a;
}

static __inline__ float64x2_t __attribute__((__always_inline__))
vreinterpretq_f64_s32(int32x4_t __a)
{
    return (float64x2_t)__a;
}

static __inline__ float64x2_t __attribute__((__always_inline__))
vreinterpretq_f64_u64(uint64x2_t __a)
{
    return (float64x2_t)__a;
}

static __inline__ float64x2_t __attribute__((__always_inline__))
vreinterpretq_f64_s64(int64x2_t __a)
{
    return (float64x2_t)__a;
}

static __inline__ float64x2_t __attribute__((__always_inline__))
vreinterpretq_f64_f32(float32x4_t __a)
{
    return (float64x2_t)__a;
}

static __inline__ float64x2_t __attribute__((__always_inline__))
vreinterpretq_f64_p8(poly8x16_t __a)
{
    return (float64x2_t)__a;
}

static __inline__ float64x2_t __attribute__((__always_inline__))
vreinterpretq_f64_p16(poly16x8_t __a)
{
    return (float64x2_t)__a;
}

static __inline__ float64x2_t __attribute__((__always_inline__))
vreinterpretq_f64_p64(poly64x2_t __a)
{
    return (float64x2_t)__a;
}

static __inline__ poly8x16_t __attribute__((__always_inline__))
vreinterpretq_p8_u8(uint8x16_t __a)
{
    return (poly8x16_t)__a;
}

static __inline__ poly8x16_t __attribute__((__always_inline__))
vreinterpretq_p8_s8(int8x16_t __a)
{
    return (poly8x16_t)__a;
}

static __inline__ poly8x16_t __attribute__((__always_inline__))
vreinterpretq_p8_u16(uint16x8_t __a)
{
    return (poly8x16_t)__a;
}

static __inline__ poly8x16_t __attribute__((__always_inline__))
vreinterpretq_p8_s16(int16x8_t __a)
{
    return (poly8x16_t)__a;
}

static __inline__ poly8x16_t __attribute__((__always_inline__))
vreinterpretq_p8_u32(uint32x4_t __a)
{
    return (poly8x16_t)__a;
}

static __inline__ poly8x16_t __attribute__((__always_inline__))
vreinterpretq_p8_s32(int32x4_t __a)
{
    return (poly8x16_t)__a;
}

static __inline__ poly8x16_t __attribute__((__always_inline__))
vreinterpretq_p8_u64(uint64x2_t __a)
{
    return (poly8x16_t)__a;
}

static __inline__ poly8x16_t __attribute__((__always_inline__))
vreinterpretq_p8_s64(int64x2_t __a)
{
    return (poly8x16_t)__a;
}

static __inline__ poly8x16_t __attribute__((__always_inline__))
vreinterpretq_p8_f32(float32x4_t __a)
{
    return (poly8x16_t)__a;
}

static __inline__ poly8x16_t __attribute__((__always_inline__))
vreinterpretq_p8_f64(float64x2_t __a)
{
    return (poly8x16_t)__a;
}

static __inline__ poly8x16_t __attribute__((__always_inline__))
vreinterpretq_p8_p16(poly16x8_t __a)
{
    return (poly8x16_t)__a;
}

static __inline__ poly8x16_t __attribute__((__always_inline__))
vreinterpretq_p8_p64(poly64x2_t __a)
{
    return (poly8x16_t)__a;
}

static __inline__ poly16x8_t __attribute__((__always_inline__))
vreinterpretq_p16_u8(uint8x16_t __a)
{
    return (poly16x8_t)__a;
}

static __inline__ poly16x8_t __attribute__((__always_inline__))
vreinterpretq_p16_s8(int8x16_t __a)
{
    return (poly16x8_t)__a;
}

static __inline__ poly16x8_t __attribute__((__always_inline__))
vreinterpretq_p16_u16(uint16x8_t __a)
{
    return (poly16x8_t)__a;
}

static __inline__ poly16x8_t __attribute__((__always_inline__))
vreinterpretq_p16_s16(int16x8_t __a)
{
    return (poly16x8_t)__a;
}

static __inline__ poly16x8_t __attribute__((__always_inline__))
vreinterpretq_p16_u32(uint32x4_t __a)
{
    return (poly16x8_t)__a;
}

static __inline__ poly16x8_t __attribute__((__always_inline__))
vreinterpretq_p16_s32(int32x4_t __a)
{
    return (poly16x8_t)__a;
}

static __inline__ poly16x8_t __attribute__((__always_inline__))
vreinterpretq_p16_u64(uint64x2_t __a)
{
    return (poly16x8_t)__a;
}

static __inline__ poly16x8_t __attribute__((__always_inline__))
vreinterpretq_p16_s64(int64x2_t __a)
{
    return (poly16x8_t)__a;
}

static __inline__ poly16x8_t __attribute__((__always_inline__))
vreinterpretq_p16_f32(float32x4_t __a)
{
    return (poly16x8_t)__a;
}

static __inline__ poly16x8_t __attribute__((__always_inline__))
vreinterpretq_p16_f64(float64x2_t __a)
{
    return (poly16x8_t)__a;
}

static __inline__ poly16x8_t __attribute__((__always_inline__))
vreinterpretq_p16_p8(poly8x16_t __a)
{
    return (poly16x8_t)__a;
}

static __inline__ poly16x8_t __attribute__((__always_inline__))
vreinterpretq_p16_p64(poly64x2_t __a)
{
    return (poly16x8_t)__a;
}

static __inline__ poly64x2_t __attribute__((__always_inline__))
vreinterpretq_p64_u8(uint8x16_t __a)
{
    return (poly64x2_t)__a;
}

static __inline__ poly64x2_t __attribute__((__always_inline__))
vreinterpretq_p64_s8(int8x16_t __a)
{
    return (poly64x2_t)__a;
}

static __inline__ poly64x2_t __attribute__((__always_inline__))
vreinterpretq_p64_u16(uint16x8_t __a)
{
    return (poly64x2_t)__a;
}

static __inline__ poly64x2_t __attribute__((__always_inline__))
vreinterpretq_p64_s16(int16x8_t __a)
{
    return (poly64x2_t)__a;
}

static __inline__ poly64x2_t __attribute__((__always_inline__))
vreinterpretq_p64_u32(uint32x4_t __a)
{
    return (poly64x2_t)__a;
}

static __inline__ poly64x2_t __attribute__((__always_inline__))
vreinterpretq_p64_s32(int32x4_t __a)
{
    return (poly64x2_t)__a;
}

static __inline__ poly64x2_t __attribute__((__always_inline__))
vreinterpretq_p64_u64(uint64x2_t __a)
{
    return (poly64x2_t)__a;
}

static __inline__ poly64x2_t __attribute__((__always_inline__))
vreinterpretq_p64_s64(int64x2_t __a)
{
    return (poly64x2_t)__a;
}

static __inline__ poly64x2_t __attribute__((__always_inline__))
vreinterpretq_p64_f32(float32x4_t __a)
{
    return (poly64x2_t)__a;
}

static __inline__ poly64x2_t __attribute__((__always_inline__))
vreinterpretq_p64_f64(float64x2_t __a)
{
    return (poly64x2_t)__a;
}

static __inline__ poly64x2_t __attribute__((__always_inline__))
vreinterpretq_p64_p8(poly8x16_t __a)
{
    return (poly64x2_t)__a;
}

static __inline__ poly64x2_t __attribute__((__always_inline__))
vreinterpretq_p64_p16(poly16x8_t __a)
{
    return (poly64x2_t)__a;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vld1q_dup_u32(const unsigned int *__p)
{
    uint32x4_t __ret;
    unsigned int __v = *__p;
    __ret[0] = __v;
    __ret[1] = __v;
    __ret[2] = __v;
    __ret[3] = __v;
    return __ret;
}

/* --- vld1q_lane: load one lane --- */

static __inline__ uint32x4_t __attribute__((__always_inline__))
vld1q_lane_u32(const unsigned int *__p, uint32x4_t __v, int __lane)
{
    __v[__lane] = *__p;
    return __v;
}

/* --- vld1q multi-load --- */

static __inline__ uint8x16x4_t __attribute__((__always_inline__))
vld1q_u8_x4(const unsigned char *__p)
{
    uint8x16x4_t __ret;
    __builtin_memcpy(&__ret, __p, 64);
    return __ret;
}

/* --- vld1: load one 64-bit vector --- */

/* --- Structure loads (de-interleave) --- */

static __inline__ uint8x16x3_t __attribute__((__always_inline__))
vld3q_u8(const unsigned char *__p)
{
    /* De-interleave 48 bytes into 3 vectors of 16 bytes each */
    uint8x16x3_t __ret;
    for (int __i = 0; __i < 16; __i++) {
        __ret.val[0][__i] = __p[__i * 3 + 0];
        __ret.val[1][__i] = __p[__i * 3 + 1];
        __ret.val[2][__i] = __p[__i * 3 + 2];
    }
    return __ret;
}

static __inline__ uint8x8x3_t __attribute__((__always_inline__))
vld3_dup_u8(const unsigned char *__p)
{
    /* Load 3 bytes and duplicate each into all lanes */
    uint8x8x3_t __ret;
    for (int __i = 0; __i < 8; __i++) {
        __ret.val[0][__i] = __p[0];
        __ret.val[1][__i] = __p[1];
        __ret.val[2][__i] = __p[2];
    }
    return __ret;
}

static __inline__ uint8x8x3_t __attribute__((__always_inline__))
vld3_lane_u8(const unsigned char *__p, uint8x8x3_t __v, int __lane)
{
    __v.val[0][__lane] = __p[0];
    __v.val[1][__lane] = __p[1];
    __v.val[2][__lane] = __p[2];
    return __v;
}

static __inline__ uint32x2x4_t __attribute__((__always_inline__))
vld4_u32(const unsigned int *__p)
{
    /* De-interleave 8 uint32s into 4 vectors of 2 */
    uint32x2x4_t __ret;
    for (int __i = 0; __i < 2; __i++) {
        __ret.val[0][__i] = __p[__i * 4 + 0];
        __ret.val[1][__i] = __p[__i * 4 + 1];
        __ret.val[2][__i] = __p[__i * 4 + 2];
        __ret.val[3][__i] = __p[__i * 4 + 3];
    }
    return __ret;
}

/* ================================================================== */
/*                         STORE INTRINSICS                           */
/* ================================================================== */

/* --- vst1_lane: store one lane --- */

static __inline__ void __attribute__((__always_inline__))
vst1_lane_u32(unsigned int *__p, uint32x2_t __a, int __lane)
{
    *__p = __a[__lane];
}

/* --- Structure stores (interleave) --- */

static __inline__ void __attribute__((__always_inline__))
vst3_u8(unsigned char *__p, uint8x8x3_t __a)
{
    for (int __i = 0; __i < 8; __i++) {
        __p[__i * 3 + 0] = __a.val[0][__i];
        __p[__i * 3 + 1] = __a.val[1][__i];
        __p[__i * 3 + 2] = __a.val[2][__i];
    }
}

static __inline__ void __attribute__((__always_inline__))
vst4q_u8(unsigned char *__p, uint8x16x4_t __a)
{
    for (int __i = 0; __i < 16; __i++) {
        __p[__i * 4 + 0] = __a.val[0][__i];
        __p[__i * 4 + 1] = __a.val[1][__i];
        __p[__i * 4 + 2] = __a.val[2][__i];
        __p[__i * 4 + 3] = __a.val[3][__i];
    }
}

static __inline__ void __attribute__((__always_inline__))
vst4_lane_u32(unsigned int *__p, uint32x2x4_t __a, int __lane)
{
    __p[0] = __a.val[0][__lane];
    __p[1] = __a.val[1][__lane];
    __p[2] = __a.val[2][__lane];
    __p[3] = __a.val[3][__lane];
}

/* ================================================================== */
/*                       BITWISE OPERATIONS                           */
/* ================================================================== */

/* --- 64-bit bitwise --- */

/* ================================================================== */
/*                       SHIFT OPERATIONS                             */
/* ================================================================== */

/* ================================================================== */
/*                    DUPLICATE (BROADCAST)                            */
/* ================================================================== */

/* ================================================================== */
/*                    COMBINE / SPLIT                                  */
/* ================================================================== */

static __inline__ uint8x16_t __attribute__((__always_inline__))
vcombine_u8(uint8x8_t __lo, uint8x8_t __hi)
{
    uint64x2_t __w;
    __w[0] = *(unsigned long long *)&__lo;
    __w[1] = *(unsigned long long *)&__hi;
    return (uint8x16_t)__w;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vcombine_s8(int8x8_t __lo, int8x8_t __hi)
{
    uint64x2_t __w;
    __w[0] = *(unsigned long long *)&__lo;
    __w[1] = *(unsigned long long *)&__hi;
    return (int8x16_t)__w;
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vcombine_u64(uint64x1_t __lo, uint64x1_t __hi)
{
    uint64x2_t __w;
    __w[0] = *(unsigned long long *)&__lo;
    __w[1] = *(unsigned long long *)&__hi;
    return (uint64x2_t)__w;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vcombine_u16(uint16x4_t __lo, uint16x4_t __hi)
{
    uint64x2_t __w;
    __w[0] = *(unsigned long long *)&__lo;
    __w[1] = *(unsigned long long *)&__hi;
    return (uint16x8_t)__w;
}

/* --- Get high/low halves --- */

static __inline__ uint8x8_t __attribute__((__always_inline__))
vget_low_u8(uint8x16_t __a)
{
    uint64x2_t __w = (uint64x2_t)__a;
    unsigned long long __h = __w[0];
    return *(uint8x8_t *)&__h;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vget_high_u8(uint8x16_t __a)
{
    uint64x2_t __w = (uint64x2_t)__a;
    unsigned long long __h = __w[1];
    return *(uint8x8_t *)&__h;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vget_low_s8(int8x16_t __a)
{
    uint64x2_t __w = (uint64x2_t)__a;
    unsigned long long __h = __w[0];
    return *(int8x8_t *)&__h;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vget_high_s8(int8x16_t __a)
{
    uint64x2_t __w = (uint64x2_t)__a;
    unsigned long long __h = __w[1];
    return *(int8x8_t *)&__h;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vget_low_u64(uint64x2_t __a)
{
    uint64x2_t __w = (uint64x2_t)__a;
    unsigned long long __h = __w[0];
    return *(uint64x1_t *)&__h;
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vget_high_u64(uint64x2_t __a)
{
    uint64x2_t __w = (uint64x2_t)__a;
    unsigned long long __h = __w[1];
    return *(uint64x1_t *)&__h;
}

static __inline__ poly64x1_t __attribute__((__always_inline__))
vget_low_p64(poly64x2_t __a)
{
    uint64x2_t __w = (uint64x2_t)__a;
    unsigned long long __h = __w[0];
    return *(poly64x1_t *)&__h;
}

/* ================================================================== */
/*                       LANE ACCESS                                   */
/* ================================================================== */

/* ================================================================== */
/*                    ARITHMETIC OPERATIONS                            */
/* ================================================================== */

/* --- Widening arithmetic --- */

static __inline__ uint16x8_t __attribute__((__always_inline__))
vaddl_u8(uint8x8_t __a, uint8x8_t __b)
{
    /* Widening add: u8 + u8 -> u16 */
    uint16x8_t __ret;
    for (int __i = 0; __i < 8; __i++)
        __ret[__i] = (unsigned short)__a[__i] + (unsigned short)__b[__i];
    return __ret;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vabdl_u8(uint8x8_t __a, uint8x8_t __b)
{
    /* Widening absolute difference: |a - b| -> u16 */
    uint16x8_t __ret;
    for (int __i = 0; __i < 8; __i++) {
        int __d = (int)__a[__i] - (int)__b[__i];
        __ret[__i] = (unsigned short)(__d < 0 ? -__d : __d);
    }
    return __ret;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vabdq_u16(uint16x8_t __a, uint16x8_t __b)
{
    uint16x8_t __ret;
    for (int __i = 0; __i < 8; __i++) {
        int __d = (int)__a[__i] - (int)__b[__i];
        __ret[__i] = (unsigned short)(__d < 0 ? -__d : __d);
    }
    return __ret;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vhadd_u8(uint8x8_t __a, uint8x8_t __b)
{
    /* Halving add: (a + b) >> 1 without overflow */
    uint8x8_t __ret;
    for (int __i = 0; __i < 8; __i++)
        __ret[__i] = ((unsigned short)__a[__i] + (unsigned short)__b[__i]) >> 1;
    return __ret;
}

/* --- Narrowing --- */

static __inline__ uint8x8_t __attribute__((__always_inline__))
vmovn_u16(uint16x8_t __a)
{
    /* Narrow: take low 8 bits of each u16 */
    uint8x8_t __ret;
    for (int __i = 0; __i < 8; __i++)
        __ret[__i] = (unsigned char)__a[__i];
    return __ret;
}

/* ================================================================== */
/*                    COMPARISON OPERATIONS                            */
/* ================================================================== */

/* ================================================================== */
/*                    EXTRACT / SHUFFLE                                */
/* ================================================================== */

static __inline__ uint8x16_t __attribute__((__always_inline__))
vextq_u8(uint8x16_t __a, uint8x16_t __b, int __n)
{
    /* Extract: concatenate a and b, then extract 16 bytes starting at byte __n */
    uint8x16_t __ret;
    for (int __i = 0; __i < 16; __i++) {
        int __idx = __i + __n;
        __ret[__i] = (__idx < 16) ? __a[__idx] : __b[__idx - 16];
    }
    return __ret;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vext_u8(uint8x8_t __a, uint8x8_t __b, int __n)
{
    uint8x8_t __ret;
    for (int __i = 0; __i < 8; __i++) {
        int __idx = __i + __n;
        __ret[__i] = (__idx < 8) ? __a[__idx] : __b[__idx - 8];
    }
    return __ret;
}

/* ================================================================== */
/*                 POLYNOMIAL MULTIPLICATION                           */
/* ================================================================== */

static __inline__ poly8x16_t __attribute__((__always_inline__))
vmulq_p8(poly8x16_t __a, poly8x16_t __b)
{
    /* Polynomial (carry-less) multiply per byte */
    poly8x16_t __ret;
    for (int __i = 0; __i < 16; __i++) {
        unsigned char __r = 0;
        unsigned char __av = __a[__i];
        unsigned char __bv = __b[__i];
        for (int __j = 0; __j < 8; __j++) {
            if (__bv & (1 << __j))
                __r ^= __av << __j;
        }
        __ret[__i] = __r;
    }
    return __ret;
}

/* 64-bit polynomial multiply (for crypto/GHASH).
 * Scalar C implementation of carry-less multiplication - functionally correct
 * but much slower than the hardware PMULL instruction. */
static __inline__ poly128_t __attribute__((__always_inline__))
vmull_p64(poly64_t __a, poly64_t __b)
{
    /* Carry-less multiply of two 64-bit polynomials -> 128-bit result */
    __uint128_t __r = 0;
    for (int __j = 0; __j < 64; __j++) {
        if (__b & (1ULL << __j))
            __r ^= (__uint128_t)__a << __j;
    }
    return (poly128_t)__r;
}

static __inline__ poly128_t __attribute__((__always_inline__))
vmull_high_p64(poly64x2_t __a, poly64x2_t __b)
{
    return vmull_p64(__a[1], __b[1]);
}

/* ================================================================== */
/*                    REVERSE OPERATIONS                               */
/* ================================================================== */

static __inline__ uint8x16_t __attribute__((__always_inline__))
vrbitq_u8(uint8x16_t __a)
{
    /* Reverse bits within each byte */
    uint8x16_t __ret;
    for (int __i = 0; __i < 16; __i++) {
        unsigned char __v = __a[__i];
        unsigned char __r = 0;
        for (int __j = 0; __j < 8; __j++)
            __r |= ((__v >> __j) & 1) << (7 - __j);
        __ret[__i] = __r;
    }
    return __ret;
}

/* ================================================================== */
/*                   TABLE LOOKUP OPERATIONS                           */
/* ================================================================== */

static __inline__ uint8x16_t __attribute__((__always_inline__))
vqtbl1q_u8(uint8x16_t __a, uint8x16_t __b)
{
    uint8x16_t __ret;
    for (int __i = 0; __i < 16; __i++) {
        unsigned char __idx = __b[__i];
        __ret[__i] = (__idx < 16) ? __a[__idx] : 0;
    }
    return __ret;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vqtbx1q_u8(uint8x16_t __def, uint8x16_t __a, uint8x16_t __b)
{
    uint8x16_t __ret;
    for (int __i = 0; __i < 16; __i++) {
        unsigned char __idx = __b[__i];
        __ret[__i] = (__idx < 16) ? __a[__idx] : __def[__i];
    }
    return __ret;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vqtbl4q_u8(uint8x16x4_t __a, uint8x16_t __b)
{
    uint8x16_t __ret;
    for (int __i = 0; __i < 16; __i++) {
        unsigned char __idx = __b[__i];
        if (__idx < 16)
            __ret[__i] = __a.val[0][__idx];
        else if (__idx < 32)
            __ret[__i] = __a.val[1][__idx - 16];
        else if (__idx < 48)
            __ret[__i] = __a.val[2][__idx - 32];
        else if (__idx < 64)
            __ret[__i] = __a.val[3][__idx - 48];
        else
            __ret[__i] = 0;
    }
    return __ret;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vqtbx4q_u8(uint8x16_t __def, uint8x16x4_t __a, uint8x16_t __b)
{
    uint8x16_t __ret;
    for (int __i = 0; __i < 16; __i++) {
        unsigned char __idx = __b[__i];
        if (__idx < 16)
            __ret[__i] = __a.val[0][__idx];
        else if (__idx < 32)
            __ret[__i] = __a.val[1][__idx - 16];
        else if (__idx < 48)
            __ret[__i] = __a.val[2][__idx - 32];
        else if (__idx < 64)
            __ret[__i] = __a.val[3][__idx - 48];
        else
            __ret[__i] = __def[__i];
    }
    return __ret;
}

/* 64-bit table lookup (AArch32 compat) */

static __inline__ uint8x8_t __attribute__((__always_inline__))
vtbl2_u8(uint8x8x2_t __a, uint8x8_t __b)
{
    uint8x8_t __ret;
    for (int __i = 0; __i < 8; __i++) {
        unsigned char __idx = __b[__i];
        if (__idx < 8)
            __ret[__i] = __a.val[0][__idx];
        else if (__idx < 16)
            __ret[__i] = __a.val[1][__idx - 8];
        else
            __ret[__i] = 0;
    }
    return __ret;
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vtbx2_u8(uint8x8_t __def, uint8x8x2_t __a, uint8x8_t __b)
{
    uint8x8_t __ret;
    for (int __i = 0; __i < 8; __i++) {
        unsigned char __idx = __b[__i];
        if (__idx < 8)
            __ret[__i] = __a.val[0][__idx];
        else if (__idx < 16)
            __ret[__i] = __a.val[1][__idx - 8];
        else
            __ret[__i] = __def[__i];
    }
    return __ret;
}

/* ================================================================== */
/*                   PAIRWISE / ACROSS-LANE                            */
/* ================================================================== */

static __inline__ int8x8_t __attribute__((__always_inline__))
vpmin_s8(int8x8_t __a, int8x8_t __b)
{
    int8x8_t __ret;
    for (int __i = 0; __i < 4; __i++) {
        signed char __x = __a[2 * __i];
        signed char __y = __a[2 * __i + 1];
        __ret[__i] = (__x < __y) ? __x : __y;
    }
    for (int __i = 0; __i < 4; __i++) {
        signed char __x = __b[2 * __i];
        signed char __y = __b[2 * __i + 1];
        __ret[4 + __i] = (__x < __y) ? __x : __y;
    }
    return __ret;
}

static __inline__ signed char __attribute__((__always_inline__))
vminvq_s8(int8x16_t __a)
{
    signed char __min = __a[0];
    for (int __i = 1; __i < 16; __i++) {
        if (__a[__i] < __min)
            __min = __a[__i];
    }
    return __min;
}

/* vminvq_u32: horizontal minimum across uint32x4_t */
static __inline__ unsigned int __attribute__((__always_inline__))
vminvq_u32(uint32x4_t __a)
{
    unsigned int __min = __a[0];
    for (int __i = 1; __i < 4; __i++) {
        if (__a[__i] < __min)
            __min = __a[__i];
    }
    return __min;
}

/* ================================================================== */
/*                       AES INTRINSICS                                */
/* ================================================================== */
/* ARM Crypto Extension AES intrinsics using inline assembly.          */

static __inline__ uint8x16_t __attribute__((__always_inline__))
vaeseq_u8(uint8x16_t __a, uint8x16_t __b)
{
    uint8x16_t __ret;
    __asm__ __volatile__(
        "ldr q0, [%[a]]\n\t"
        "ldr q1, [%[b]]\n\t"
        "aese v0.16b, v1.16b\n\t"
        "str q0, [%[ret]]\n\t"
        :
        : [a] "r" (&__a), [b] "r" (&__b), [ret] "r" (&__ret)
        : "v0", "v1", "memory"
    );
    return __ret;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vaesmcq_u8(uint8x16_t __a)
{
    uint8x16_t __ret;
    __asm__ __volatile__(
        "ldr q0, [%[a]]\n\t"
        "aesmc v0.16b, v0.16b\n\t"
        "str q0, [%[ret]]\n\t"
        :
        : [a] "r" (&__a), [ret] "r" (&__ret)
        : "v0", "memory"
    );
    return __ret;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vaesdq_u8(uint8x16_t __a, uint8x16_t __b)
{
    uint8x16_t __ret;
    __asm__ __volatile__(
        "ldr q0, [%[a]]\n\t"
        "ldr q1, [%[b]]\n\t"
        "aesd v0.16b, v1.16b\n\t"
        "str q0, [%[ret]]\n\t"
        :
        : [a] "r" (&__a), [b] "r" (&__b), [ret] "r" (&__ret)
        : "v0", "v1", "memory"
    );
    return __ret;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vaesimcq_u8(uint8x16_t __a)
{
    uint8x16_t __ret;
    __asm__ __volatile__(
        "ldr q0, [%[a]]\n\t"
        "aesimc v0.16b, v0.16b\n\t"
        "str q0, [%[ret]]\n\t"
        :
        : [a] "r" (&__a), [ret] "r" (&__ret)
        : "v0", "memory"
    );
    return __ret;
}

/* ================================================================== */
/*                  TYPE REINTERPRET CASTS                              */
/* ================================================================== */

static __inline__ uint8x16_t __attribute__((__always_inline__))
vreinterpretq_u8_p128(poly128_t __a)
{
    uint8x16_t __ret;
    __builtin_memcpy(&__ret, &__a, 16);
    return __ret;
}

/* ================================================================
 * Additional u32/u64 intrinsics for mbedtls, redis, libsodium
 * ================================================================ */

/* === Create / Duplicate === */

/* vcreate_u32: create uint32x2_t from a raw uint64 value */
static __inline__ uint32x2_t __attribute__((__always_inline__))
vcreate_u32(unsigned long long __a)
{
    uint32x2_t __ret;
    __builtin_memcpy(&__ret, &__a, 8);
    return __ret;
}

/* vcreate_u64: create uint64x1_t from a raw uint64 value */
static __inline__ uint64x1_t __attribute__((__always_inline__))
vcreate_u64(unsigned long long __a)
{
    uint64x1_t __ret;
    __ret[0] = __a;
    return __ret;
}

/* === Combine (two D-registers -> one Q-register) === */

/* vcombine_u32: combine two uint32x2_t into uint32x4_t */
static __inline__ uint32x4_t __attribute__((__always_inline__))
vcombine_u32(uint32x2_t __lo, uint32x2_t __hi)
{
    uint64x2_t __w;
    __w[0] = *(unsigned long long *)&__lo;
    __w[1] = *(unsigned long long *)&__hi;
    return (uint32x4_t)__w;
}

/* === Get low/high halves === */

/* vget_low_u32: get low 64-bit half of uint32x4_t */
static __inline__ uint32x2_t __attribute__((__always_inline__))
vget_low_u32(uint32x4_t __a)
{
    uint64x2_t __w = (uint64x2_t)__a;
    unsigned long long __h = __w[0];
    return *(uint32x2_t *)&__h;
}

/* vget_high_u32: get high 64-bit half of uint32x4_t */
static __inline__ uint32x2_t __attribute__((__always_inline__))
vget_high_u32(uint32x4_t __a)
{
    uint64x2_t __w = (uint64x2_t)__a;
    unsigned long long __h = __w[1];
    return *(uint32x2_t *)&__h;
}

/* === Lane access === */

/* === Arithmetic: u32 === */

/* === Arithmetic: u64 === */

/* === Bitwise: u32 === */

/* === Shift: u32 === */

/* === Compare: u8 === */

/* vmaxq_u8: element-wise maximum of uint8x16_t */
static __inline__ uint8x16_t __attribute__((__always_inline__))
vmaxq_u8(uint8x16_t __a, uint8x16_t __b)
{
    uint8x16_t __ret;
    for (int __i = 0; __i < 16; __i++)
        __ret[__i] = __a[__i] > __b[__i] ? __a[__i] : __b[__i];
    return __ret;
}

/* === Population count === */

/* vcntq_u8: population count per byte */
static __inline__ uint8x16_t __attribute__((__always_inline__))
vcntq_u8(uint8x16_t __a)
{
    uint8x16_t __ret;
    for (int __i = 0; __i < 16; __i++) {
        unsigned char __v = __a[__i];
        unsigned char __c = 0;
        while (__v) { __c += __v & 1; __v >>= 1; }
        __ret[__i] = __c;
    }
    return __ret;
}

/* === Pairwise add long === */

/* vpaddlq_u8: pairwise add adjacent u8 pairs, result as u16 */
static __inline__ uint16x8_t __attribute__((__always_inline__))
vpaddlq_u8(uint8x16_t __a)
{
    uint16x8_t __ret;
    for (int __i = 0; __i < 8; __i++)
        __ret[__i] = (unsigned short)__a[__i * 2] + (unsigned short)__a[__i * 2 + 1];
    return __ret;
}

/* vpaddlq_u16: pairwise add adjacent u16 pairs, result as u32 */
static __inline__ uint32x4_t __attribute__((__always_inline__))
vpaddlq_u16(uint16x8_t __a)
{
    uint32x4_t __ret;
    for (int __i = 0; __i < 4; __i++)
        __ret[__i] = (unsigned int)__a[__i * 2] + (unsigned int)__a[__i * 2 + 1];
    return __ret;
}

/* vpaddlq_u32: pairwise add adjacent u32 pairs, result as u64 */
static __inline__ uint64x2_t __attribute__((__always_inline__))
vpaddlq_u32(uint32x4_t __a)
{
    uint64x2_t __ret;
    __ret[0] = (unsigned long long)__a[0] + (unsigned long long)__a[1];
    __ret[1] = (unsigned long long)__a[2] + (unsigned long long)__a[3];
    return __ret;
}

/* vpadalq_u8: pairwise add and accumulate long u8 -> u16 */
static __inline__ uint16x8_t __attribute__((__always_inline__))
vpadalq_u8(uint16x8_t __acc, uint8x16_t __a)
{
    uint16x8_t __ret;
    for (int __i = 0; __i < 8; __i++)
        __ret[__i] = __acc[__i] + (unsigned short)__a[__i * 2] + (unsigned short)__a[__i * 2 + 1];
    return __ret;
}

/* === Extract / Rotate === */

/* vextq_u64: extract from pair of uint64x2_t */
#define vextq_u64(__a, __b, __n) __extension__ ({ \
    uint64x2_t __r; \
    if ((__n) == 0) { \
        __r = (__a); \
    } else { \
        __r[0] = (__a)[1]; \
        __r[1] = (__b)[0]; \
    } \
    __r; \
})

/* vextq_u32: extract from pair of uint32x4_t */
#define vextq_u32(__a, __b, __n) __extension__ ({ \
    uint32x4_t __r; \
    unsigned int __tmp[8]; \
    __tmp[0] = (__a)[0]; __tmp[1] = (__a)[1]; \
    __tmp[2] = (__a)[2]; __tmp[3] = (__a)[3]; \
    __tmp[4] = (__b)[0]; __tmp[5] = (__b)[1]; \
    __tmp[6] = (__b)[2]; __tmp[7] = (__b)[3]; \
    __r[0] = __tmp[(__n)]; __r[1] = __tmp[(__n) + 1]; \
    __r[2] = __tmp[(__n) + 2]; __r[3] = __tmp[(__n) + 3]; \
    __r; \
})

/* === Narrowing === */

/* vmovn_u64: narrow uint64x2_t to uint32x2_t (take low 32 bits of each lane) */
static __inline__ uint32x2_t __attribute__((__always_inline__))
vmovn_u64(uint64x2_t __a)
{
    uint32x2_t __ret;
    __ret[0] = (unsigned int)__a[0];
    __ret[1] = (unsigned int)__a[1];
    return __ret;
}

/* vmovn_u32: narrow uint32x4_t to uint16x4_t (take low 16 bits of each lane) */
static __inline__ uint16x4_t __attribute__((__always_inline__))
vmovn_u32(uint32x4_t __a)
{
    uint16x4_t __ret;
    __ret[0] = (unsigned short)__a[0];
    __ret[1] = (unsigned short)__a[1];
    __ret[2] = (unsigned short)__a[2];
    __ret[3] = (unsigned short)__a[3];
    return __ret;
}

/* vshrn_n_u64: shift right and narrow uint64x2_t to uint32x2_t */
#define vshrn_n_u64(__a, __n) __extension__ ({ \
    uint32x2_t __r; \
    __r[0] = (unsigned int)((__a)[0] >> (__n)); \
    __r[1] = (unsigned int)((__a)[1] >> (__n)); \
    __r; \
})

/* vshrn_n_u32: shift right and narrow uint32x4_t to uint16x4_t */
#define vshrn_n_u32(__a, __n) __extension__ ({ \
    uint16x4_t __r; \
    __r[0] = (unsigned short)((__a)[0] >> (__n)); \
    __r[1] = (unsigned short)((__a)[1] >> (__n)); \
    __r[2] = (unsigned short)((__a)[2] >> (__n)); \
    __r[3] = (unsigned short)((__a)[3] >> (__n)); \
    __r; \
})

/* === Widening multiply-accumulate === */

/* vmlal_u32: widening multiply-accumulate u32 -> u64
 * result[i] = acc[i] + (u64)a[i] * (u64)b[i] */
static __inline__ uint64x2_t __attribute__((__always_inline__))
vmlal_u32(uint64x2_t __acc, uint32x2_t __a, uint32x2_t __b)
{
    uint64x2_t __ret;
    __ret[0] = __acc[0] + (unsigned long long)__a[0] * (unsigned long long)__b[0];
    __ret[1] = __acc[1] + (unsigned long long)__a[1] * (unsigned long long)__b[1];
    return __ret;
}

/* vmlal_high_u32: widening multiply-accumulate of high halves */
static __inline__ uint64x2_t __attribute__((__always_inline__))
vmlal_high_u32(uint64x2_t __acc, uint32x4_t __a, uint32x4_t __b)
{
    uint64x2_t __ret;
    __ret[0] = __acc[0] + (unsigned long long)__a[2] * (unsigned long long)__b[2];
    __ret[1] = __acc[1] + (unsigned long long)__a[3] * (unsigned long long)__b[3];
    return __ret;
}

/* vmlal_low_u32: widening multiply-accumulate of low halves */
static __inline__ uint64x2_t __attribute__((__always_inline__))
vmlal_low_u32(uint64x2_t __acc, uint32x4_t __a, uint32x4_t __b)
{
    uint64x2_t __ret;
    __ret[0] = __acc[0] + (unsigned long long)__a[0] * (unsigned long long)__b[0];
    __ret[1] = __acc[1] + (unsigned long long)__a[1] * (unsigned long long)__b[1];
    return __ret;
}

/* === Unzip / De-interleave === */

/* vuzpq_u32: unzip (de-interleave) two uint32x4_t vectors
 * result.val[0] = {a[0], a[2], b[0], b[2]}  (even elements)
 * result.val[1] = {a[1], a[3], b[1], b[3]}  (odd elements) */
static __inline__ uint32x4x2_t __attribute__((__always_inline__))
vuzpq_u32(uint32x4_t __a, uint32x4_t __b)
{
    uint32x4x2_t __ret;
    __ret.val[0][0] = __a[0];
    __ret.val[0][1] = __a[2];
    __ret.val[0][2] = __b[0];
    __ret.val[0][3] = __b[2];
    __ret.val[1][0] = __a[1];
    __ret.val[1][1] = __a[3];
    __ret.val[1][2] = __b[1];
    __ret.val[1][3] = __b[3];
    return __ret;
}

static __inline__ int32x4x2_t __attribute__((__always_inline__))
vuzpq_s32(int32x4_t __a, int32x4_t __b)
{
    int32x4x2_t __ret;
    __ret.val[0][0] = __a[0]; __ret.val[0][1] = __a[2];
    __ret.val[0][2] = __b[0]; __ret.val[0][3] = __b[2];
    __ret.val[1][0] = __a[1]; __ret.val[1][1] = __a[3];
    __ret.val[1][2] = __b[1]; __ret.val[1][3] = __b[3];
    return __ret;
}

static __inline__ int16x8x2_t __attribute__((__always_inline__))
vuzpq_s16(int16x8_t __a, int16x8_t __b)
{
    int16x8x2_t __ret;
    for (int __i = 0; __i < 4; __i++) {
        __ret.val[0][__i]     = __a[2 * __i];
        __ret.val[0][__i + 4] = __b[2 * __i];
        __ret.val[1][__i]     = __a[2 * __i + 1];
        __ret.val[1][__i + 4] = __b[2 * __i + 1];
    }
    return __ret;
}

static __inline__ uint16x8x2_t __attribute__((__always_inline__))
vuzpq_u16(uint16x8_t __a, uint16x8_t __b)
{
    uint16x8x2_t __ret;
    for (int __i = 0; __i < 4; __i++) {
        __ret.val[0][__i]     = __a[2 * __i];
        __ret.val[0][__i + 4] = __b[2 * __i];
        __ret.val[1][__i]     = __a[2 * __i + 1];
        __ret.val[1][__i + 4] = __b[2 * __i + 1];
    }
    return __ret;
}

static __inline__ int8x16x2_t __attribute__((__always_inline__))
vuzpq_s8(int8x16_t __a, int8x16_t __b)
{
    int8x16x2_t __ret;
    for (int __i = 0; __i < 8; __i++) {
        __ret.val[0][__i]     = __a[2 * __i];
        __ret.val[0][__i + 8] = __b[2 * __i];
        __ret.val[1][__i]     = __a[2 * __i + 1];
        __ret.val[1][__i + 8] = __b[2 * __i + 1];
    }
    return __ret;
}

static __inline__ uint8x16x2_t __attribute__((__always_inline__))
vuzpq_u8(uint8x16_t __a, uint8x16_t __b)
{
    uint8x16x2_t __ret;
    for (int __i = 0; __i < 8; __i++) {
        __ret.val[0][__i]     = __a[2 * __i];
        __ret.val[0][__i + 8] = __b[2 * __i];
        __ret.val[1][__i]     = __a[2 * __i + 1];
        __ret.val[1][__i + 8] = __b[2 * __i + 1];
    }
    return __ret;
}

/* === Zip / Interleave (2-vector) === */

static __inline__ int32x4x2_t __attribute__((__always_inline__))
vzipq_s32(int32x4_t __a, int32x4_t __b)
{
    int32x4x2_t __ret;
    __ret.val[0][0] = __a[0]; __ret.val[0][1] = __b[0];
    __ret.val[0][2] = __a[1]; __ret.val[0][3] = __b[1];
    __ret.val[1][0] = __a[2]; __ret.val[1][1] = __b[2];
    __ret.val[1][2] = __a[3]; __ret.val[1][3] = __b[3];
    return __ret;
}

static __inline__ uint32x4x2_t __attribute__((__always_inline__))
vzipq_u32(uint32x4_t __a, uint32x4_t __b)
{
    uint32x4x2_t __ret;
    __ret.val[0][0] = __a[0]; __ret.val[0][1] = __b[0];
    __ret.val[0][2] = __a[1]; __ret.val[0][3] = __b[1];
    __ret.val[1][0] = __a[2]; __ret.val[1][1] = __b[2];
    __ret.val[1][2] = __a[3]; __ret.val[1][3] = __b[3];
    return __ret;
}

static __inline__ int16x8x2_t __attribute__((__always_inline__))
vzipq_s16(int16x8_t __a, int16x8_t __b)
{
    int16x8x2_t __ret;
    for (int __i = 0; __i < 4; __i++) {
        __ret.val[0][2 * __i]     = __a[__i];
        __ret.val[0][2 * __i + 1] = __b[__i];
        __ret.val[1][2 * __i]     = __a[__i + 4];
        __ret.val[1][2 * __i + 1] = __b[__i + 4];
    }
    return __ret;
}

static __inline__ uint16x8x2_t __attribute__((__always_inline__))
vzipq_u16(uint16x8_t __a, uint16x8_t __b)
{
    uint16x8x2_t __ret;
    for (int __i = 0; __i < 4; __i++) {
        __ret.val[0][2 * __i]     = __a[__i];
        __ret.val[0][2 * __i + 1] = __b[__i];
        __ret.val[1][2 * __i]     = __a[__i + 4];
        __ret.val[1][2 * __i + 1] = __b[__i + 4];
    }
    return __ret;
}

static __inline__ int8x16x2_t __attribute__((__always_inline__))
vzipq_s8(int8x16_t __a, int8x16_t __b)
{
    int8x16x2_t __ret;
    for (int __i = 0; __i < 8; __i++) {
        __ret.val[0][2 * __i]     = __a[__i];
        __ret.val[0][2 * __i + 1] = __b[__i];
        __ret.val[1][2 * __i]     = __a[__i + 8];
        __ret.val[1][2 * __i + 1] = __b[__i + 8];
    }
    return __ret;
}

static __inline__ uint8x16x2_t __attribute__((__always_inline__))
vzipq_u8(uint8x16_t __a, uint8x16_t __b)
{
    uint8x16x2_t __ret;
    for (int __i = 0; __i < 8; __i++) {
        __ret.val[0][2 * __i]     = __a[__i];
        __ret.val[0][2 * __i + 1] = __b[__i];
        __ret.val[1][2 * __i]     = __a[__i + 8];
        __ret.val[1][2 * __i + 1] = __b[__i + 8];
    }
    return __ret;
}

/* === Reinterpret casts: u32 <-> u64 === */

/* === SHA-256 crypto intrinsics (software implementation) === */
/* Used by mbedtls SHA-256 hardware acceleration. */

/* SHA-1 (FEAT_SHA1), as the Arm architecture defines SHA1C/SHA1P/SHA1M:
 * four rounds over hash_abcd (lanes a..d) and hash_e, with the choose,
 * parity or majority function; each round rotates the 160-bit state. */
#define __CCC_SHA1_ROUNDS(__abcd, __e, __wk, __F)                              \
    do {                                                                     \
        for (int __i = 0; __i < 4; __i++) {                                  \
            unsigned int __b = __abcd[1], __c = __abcd[2], __d = __abcd[3];  \
            unsigned int __t = (__F);                                        \
            unsigned int __y = __e + ((__abcd[0] << 5) | (__abcd[0] >> 27)) + __t + __wk[__i]; \
            unsigned int __b30 = (__b << 30) | (__b >> 2);                   \
            __e = __d;                                                       \
            __abcd[3] = __c;                                                 \
            __abcd[2] = __b30;                                               \
            __abcd[1] = __abcd[0];                                           \
            __abcd[0] = __y;                                                 \
        }                                                                    \
    } while (0)

/* vsha1cq_u32: SHA-1 hash update, choose function */
static __inline__ uint32x4_t __attribute__((__always_inline__))
vsha1cq_u32(uint32x4_t __hash_abcd, uint32_t __hash_e, uint32x4_t __wk)
{
    __CCC_SHA1_ROUNDS(__hash_abcd, __hash_e, __wk, (__b & __c) | (~__b & __d));
    return __hash_abcd;
}

/* vsha1pq_u32: SHA-1 hash update, parity function */
static __inline__ uint32x4_t __attribute__((__always_inline__))
vsha1pq_u32(uint32x4_t __hash_abcd, uint32_t __hash_e, uint32x4_t __wk)
{
    __CCC_SHA1_ROUNDS(__hash_abcd, __hash_e, __wk, __b ^ __c ^ __d);
    return __hash_abcd;
}

/* vsha1mq_u32: SHA-1 hash update, majority function */
static __inline__ uint32x4_t __attribute__((__always_inline__))
vsha1mq_u32(uint32x4_t __hash_abcd, uint32_t __hash_e, uint32x4_t __wk)
{
    __CCC_SHA1_ROUNDS(__hash_abcd, __hash_e, __wk, (__b & __c) | (__b & __d) | (__c & __d));
    return __hash_abcd;
}

/* vsha1h_u32: SHA-1 fixed rotate (ROL 30) */
static __inline__ uint32_t __attribute__((__always_inline__))
vsha1h_u32(uint32_t __hash_e)
{
    return (__hash_e << 30) | (__hash_e >> 2);
}

/* vsha1su0q_u32: SHA-1 schedule update 0: {w2, w3, w4, w5} ^ w0_3 ^ w8_11 */
static __inline__ uint32x4_t __attribute__((__always_inline__))
vsha1su0q_u32(uint32x4_t __w0_3, uint32x4_t __w4_7, uint32x4_t __w8_11)
{
    uint32x4_t __t = { __w0_3[2], __w0_3[3], __w4_7[0], __w4_7[1] };
    return __t ^ __w0_3 ^ __w8_11;
}

/* vsha1su1q_u32: SHA-1 schedule update 1 */
static __inline__ uint32x4_t __attribute__((__always_inline__))
vsha1su1q_u32(uint32x4_t __tw0_3, uint32x4_t __w12_15)
{
    uint32x4_t __t = { __tw0_3[0] ^ __w12_15[1], __tw0_3[1] ^ __w12_15[2],
                       __tw0_3[2] ^ __w12_15[3], __tw0_3[3] };
    uint32x4_t __ret;
    for (int __i = 0; __i < 3; __i++)
        __ret[__i] = (__t[__i] << 1) | (__t[__i] >> 31);
    __ret[3] = ((__t[3] << 1) | (__t[3] >> 31)) ^ ((__t[0] << 2) | (__t[0] >> 30));
    return __ret;
}

/* vsha256su0q_u32: SHA-256 schedule update 0 */
static __inline__ uint32x4_t __attribute__((__always_inline__))
vsha256su0q_u32(uint32x4_t __w0_3, uint32x4_t __w4_7)
{
    uint32x4_t __ret;
    for (int __i = 0; __i < 4; __i++) {
        unsigned int __w = (__i < 3) ? __w0_3[__i + 1] : __w4_7[0];
        /* sigma0: ROTR(7) ^ ROTR(18) ^ SHR(3) */
        unsigned int __s0 = ((__w >> 7) | (__w << 25)) ^ ((__w >> 18) | (__w << 14)) ^ (__w >> 3);
        __ret[__i] = __w0_3[__i] + __s0;
    }
    return __ret;
}

/* vsha256su1q_u32: SHA-256 schedule update 1. The upper two lanes use the
 * lower two results. */
static __inline__ uint32x4_t __attribute__((__always_inline__))
vsha256su1q_u32(uint32x4_t __tw0_3, uint32x4_t __w8_11, uint32x4_t __w12_15)
{
    uint32x4_t __ret;
    unsigned int __t0[4] = { __w8_11[1], __w8_11[2], __w8_11[3], __w12_15[0] };
    for (int __i = 0; __i < 4; __i++) {
        unsigned int __w = __i < 2 ? __w12_15[__i + 2] : __ret[__i - 2];
        /* sigma1: ROTR(17) ^ ROTR(19) ^ SHR(10) */
        unsigned int __s1 = ((__w >> 17) | (__w << 15)) ^ ((__w >> 19) | (__w << 13)) ^ (__w >> 10);
        __ret[__i] = __s1 + __tw0_3[__i] + __t0[__i];
    }
    return __ret;
}

/* vsha256hq_u32: SHA-256 hash update (part 1) */
static __inline__ uint32x4_t __attribute__((__always_inline__))
vsha256hq_u32(uint32x4_t __hash_abcd, uint32x4_t __hash_efgh, uint32x4_t __wk)
{
    unsigned int __a = __hash_abcd[0], __b = __hash_abcd[1];
    unsigned int __c = __hash_abcd[2], __d = __hash_abcd[3];
    unsigned int __e = __hash_efgh[0], __f = __hash_efgh[1];
    unsigned int __g = __hash_efgh[2], __h = __hash_efgh[3];
    for (int __i = 0; __i < 4; __i++) {
        unsigned int __S1 = ((__e >> 6) | (__e << 26)) ^ ((__e >> 11) | (__e << 21)) ^ ((__e >> 25) | (__e << 7));
        unsigned int __ch = (__e & __f) ^ (~__e & __g);
        unsigned int __temp1 = __h + __S1 + __ch + __wk[__i];
        unsigned int __S0 = ((__a >> 2) | (__a << 30)) ^ ((__a >> 13) | (__a << 19)) ^ ((__a >> 22) | (__a << 10));
        unsigned int __maj = (__a & __b) ^ (__a & __c) ^ (__b & __c);
        unsigned int __temp2 = __S0 + __maj;
        __h = __g; __g = __f; __f = __e; __e = __d + __temp1;
        __d = __c; __c = __b; __b = __a; __a = __temp1 + __temp2;
    }
    uint32x4_t __ret;
    __ret[0] = __a; __ret[1] = __b;
    __ret[2] = __c; __ret[3] = __d;
    return __ret;
}

/* vsha256h2q_u32: SHA-256 hash update (part 2) */
static __inline__ uint32x4_t __attribute__((__always_inline__))
vsha256h2q_u32(uint32x4_t __hash_efgh, uint32x4_t __hash_abcd, uint32x4_t __wk)
{
    unsigned int __a = __hash_abcd[0], __b = __hash_abcd[1];
    unsigned int __c = __hash_abcd[2], __d = __hash_abcd[3];
    unsigned int __e = __hash_efgh[0], __f = __hash_efgh[1];
    unsigned int __g = __hash_efgh[2], __h = __hash_efgh[3];
    for (int __i = 0; __i < 4; __i++) {
        unsigned int __S1 = ((__e >> 6) | (__e << 26)) ^ ((__e >> 11) | (__e << 21)) ^ ((__e >> 25) | (__e << 7));
        unsigned int __ch = (__e & __f) ^ (~__e & __g);
        unsigned int __temp1 = __h + __S1 + __ch + __wk[__i];
        unsigned int __S0 = ((__a >> 2) | (__a << 30)) ^ ((__a >> 13) | (__a << 19)) ^ ((__a >> 22) | (__a << 10));
        unsigned int __maj = (__a & __b) ^ (__a & __c) ^ (__b & __c);
        unsigned int __temp2 = __S0 + __maj;
        __h = __g; __g = __f; __f = __e; __e = __d + __temp1;
        __d = __c; __c = __b; __b = __a; __a = __temp1 + __temp2;
    }
    uint32x4_t __ret;
    __ret[0] = __e; __ret[1] = __f;
    __ret[2] = __g; __ret[3] = __h;
    return __ret;
}

/* === Load/Store u64 (64-bit / D-register) === */

/* === Load/Store u32 (64-bit / D-register) === */

/* === Store 8x8 (64-bit / D-register) === */

/* === Reinterpret casts === */

/* === Get lane === */

/* === Narrowing shifts === */

/* vshrn_n_u16: shift right narrow (u16 -> u8) */
static __inline__ uint8x8_t __attribute__((__always_inline__))
vshrn_n_u16(uint16x8_t __a, int __n)
{
    uint8x8_t __ret;
    for (int __i = 0; __i < 8; __i++) {
        __ret[__i] = (unsigned char)(__a[__i] >> __n);
    }
    return __ret;
}

/* === Shift and insert === */

/* === Multi-element structure loads === */

/* vld2q_u16: load 2-element interleaved u16 (128-bit x 2) */
static __inline__ uint16x8x2_t __attribute__((__always_inline__))
vld2q_u16(unsigned short const *__p)
{
    uint16x8x2_t __ret;
    for (int __i = 0; __i < 8; __i++) {
        __ret.val[0][__i] = __p[__i * 2];
        __ret.val[1][__i] = __p[__i * 2 + 1];
    }
    return __ret;
}

/* vld4q_u8: load 4-element interleaved u8 (128-bit x 4) */
static __inline__ uint8x16x4_t __attribute__((__always_inline__))
vld4q_u8(unsigned char const *__p)
{
    uint8x16x4_t __ret;
    for (int __i = 0; __i < 16; __i++) {
        __ret.val[0][__i] = __p[__i * 4];
        __ret.val[1][__i] = __p[__i * 4 + 1];
        __ret.val[2][__i] = __p[__i * 4 + 2];
        __ret.val[3][__i] = __p[__i * 4 + 3];
    }
    return __ret;
}

/* ================================================================== */
/*          REINTERPRET CASTS: signed <-> unsigned                     */
/* ================================================================== */

/* ================================================================== */
/*          DUPLICATE (BROADCAST): signed types                        */
/* ================================================================== */

/* ================================================================== */
/*           HORIZONTAL REDUCTION OPERATIONS                           */
/* ================================================================== */

/* vmaxvq_u8: horizontal max of all uint8x16_t lanes -> scalar uint8_t */
static __inline__ unsigned char __attribute__((__always_inline__))
vmaxvq_u8(uint8x16_t __a)
{
    unsigned char __ret = __a[0];
    for (int __i = 1; __i < 16; __i++)
        if (__a[__i] > __ret) __ret = __a[__i];
    return __ret;
}

/* vminvq_u8: horizontal min of all uint8x16_t lanes -> scalar uint8_t */
static __inline__ unsigned char __attribute__((__always_inline__))
vminvq_u8(uint8x16_t __a)
{
    unsigned char __ret = __a[0];
    for (int __i = 1; __i < 16; __i++)
        if (__a[__i] < __ret) __ret = __a[__i];
    return __ret;
}

/* vmaxvq_u32: horizontal max of all uint32x4_t lanes -> scalar uint32_t */
static __inline__ unsigned int __attribute__((__always_inline__))
vmaxvq_u32(uint32x4_t __a)
{
    unsigned int __ret = __a[0];
    for (int __i = 1; __i < 4; __i++)
        if (__a[__i] > __ret) __ret = __a[__i];
    return __ret;
}

/* vmaxvq_s16: horizontal max across int16x8_t */
static __inline__ short __attribute__((__always_inline__))
vmaxvq_s16(int16x8_t __a)
{
    short __max = __a[0];
    for (int __i = 1; __i < 8; __i++) {
        if (__a[__i] > __max)
            __max = __a[__i];
    }
    return __max;
}

/* vmaxvq_u16: horizontal max across uint16x8_t */
static __inline__ unsigned short __attribute__((__always_inline__))
vmaxvq_u16(uint16x8_t __a)
{
    unsigned short __max = __a[0];
    for (int __i = 1; __i < 8; __i++) {
        if (__a[__i] > __max)
            __max = __a[__i];
    }
    return __max;
}

/* ================================================================== */
/*           SATURATING ARITHMETIC                                     */
/* ================================================================== */

/* vqsubq_u8: saturating subtract uint8x16_t (clamp at 0) */
static __inline__ uint8x16_t __attribute__((__always_inline__))
vqsubq_u8(uint8x16_t __s0, uint8x16_t __s1)
{
    uint8x16_t __ret;
    __asm__("uqsub %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

/* vqaddq_u8: saturating add uint8x16_t (clamp at 255) */
static __inline__ uint8x16_t __attribute__((__always_inline__))
vqaddq_u8(uint8x16_t __s0, uint8x16_t __s1)
{
    uint8x16_t __ret;
    __asm__("uqadd %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

/* ================================================================== */
/*           ADDITIONAL COMPARISON OPERATIONS                          */
/* ================================================================== */

/* vqaddq_s16: saturating add int16x8_t */
static __inline__ int16x8_t __attribute__((__always_inline__))
vqaddq_s16(int16x8_t __s0, int16x8_t __s1)
{
    int16x8_t __ret;
    __asm__("sqadd %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

/* vqsubq_u16: saturating subtract uint16x8_t */
static __inline__ uint16x8_t __attribute__((__always_inline__))
vqsubq_u16(uint16x8_t __s0, uint16x8_t __s1)
{
    uint16x8_t __ret;
    __asm__("uqsub %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

/* vmaxq_s16: element-wise maximum of int16x8_t */
static __inline__ int16x8_t __attribute__((__always_inline__))
vmaxq_s16(int16x8_t __a, int16x8_t __b)
{
    int16x8_t __ret;
    for (int __i = 0; __i < 8; __i++)
        __ret[__i] = __a[__i] > __b[__i] ? __a[__i] : __b[__i];
    return __ret;
}

/* ===== Float32 NEON intrinsics ===== */

/* vget_low_f32: get low 64-bit half of float32x4_t as float32x2_t */
static __inline__ float32x2_t __attribute__((__always_inline__))
vget_low_f32(float32x4_t __a)
{
    uint64x2_t __w = (uint64x2_t)__a;
    unsigned long long __h = __w[0];
    return *(float32x2_t *)&__h;
}

/* vget_high_f32: get high 64-bit half of float32x4_t as float32x2_t */
static __inline__ float32x2_t __attribute__((__always_inline__))
vget_high_f32(float32x4_t __a)
{
    uint64x2_t __w = (uint64x2_t)__a;
    unsigned long long __h = __w[1];
    return *(float32x2_t *)&__h;
}

/* vcombine_f32: combine two float32x2_t into float32x4_t */
static __inline__ float32x4_t __attribute__((__always_inline__))
vcombine_f32(float32x2_t __lo, float32x2_t __hi)
{
    uint64x2_t __w;
    __w[0] = *(unsigned long long *)&__lo;
    __w[1] = *(unsigned long long *)&__hi;
    return (float32x4_t)__w;
}

/* vrev64q_f32: reverse floats within each 64-bit lane */
static __inline__ float32x4_t __attribute__((__always_inline__))
vrev64q_f32(float32x4_t __a)
{
    float32x4_t __ret;
    __ret[0] = __a[1];
    __ret[1] = __a[0];
    __ret[2] = __a[3];
    __ret[3] = __a[2];
    return __ret;
}

/* vcvtq_s32_f32: convert float32x4_t to int32x4_t (round toward zero) */
static __inline__ int32x4_t __attribute__((__always_inline__))
vcvtq_s32_f32(float32x4_t __a)
{
    int32x4_t __ret;
    __ret[0] = (int)__a[0];
    __ret[1] = (int)__a[1];
    __ret[2] = (int)__a[2];
    __ret[3] = (int)__a[3];
    return __ret;
}

/* vqaddq_s32: saturating add int32x4_t */
static __inline__ int32x4_t __attribute__((__always_inline__))
vqaddq_s32(int32x4_t __s0, int32x4_t __s1)
{
    int32x4_t __ret;
    __asm__("sqadd %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

/* vqmovn_s32: saturating narrow int32x4_t to int16x4_t */
static __inline__ int16x4_t __attribute__((__always_inline__))
vqmovn_s32(int32x4_t __s0)
{
    int16x4_t __ret;
    __asm__("sqxtn %0.4h, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

/* vst1_lane_s16: store one lane from int16x4_t */
static __inline__ void __attribute__((__always_inline__))
vst1_lane_s16(short *__p, int16x4_t __a, int __lane)
{
    *__p = __a[__lane];
}

/* ================================================================== */
/*              u16 ARITHMETIC / COMPARE / BITWISE                    */
/* ================================================================== */

/* vmaxq_u16: element-wise unsigned max uint16x8_t */
static __inline__ uint16x8_t __attribute__((__always_inline__))
vmaxq_u16(uint16x8_t __a, uint16x8_t __b)
{
    uint16x8_t __ret;
    for (int __i = 0; __i < 8; __i++)
        __ret[__i] = __a[__i] > __b[__i] ? __a[__i] : __b[__i];
    return __ret;
}

/* vminq_u16: element-wise unsigned min uint16x8_t */
static __inline__ uint16x8_t __attribute__((__always_inline__))
vminq_u16(uint16x8_t __a, uint16x8_t __b)
{
    uint16x8_t __ret;
    for (int __i = 0; __i < 8; __i++)
        __ret[__i] = __a[__i] < __b[__i] ? __a[__i] : __b[__i];
    return __ret;
}

/* vminq_s16: element-wise signed min int16x8_t */
static __inline__ int16x8_t __attribute__((__always_inline__))
vminq_s16(int16x8_t __a, int16x8_t __b)
{
    int16x8_t __ret;
    for (int __i = 0; __i < 8; __i++)
        __ret[__i] = __a[__i] < __b[__i] ? __a[__i] : __b[__i];
    return __ret;
}

/* ================================================================== */
/*              u16 COMPARE INTRINSICS                                */
/* ================================================================== */

/* vcgtzq_s16: compare greater than zero, int16x8_t -> uint16x8_t */
static __inline__ uint16x8_t __attribute__((__always_inline__))
vcgtzq_s16(int16x8_t __a)
{
    uint16x8_t __ret;
    for (int __i = 0; __i < 8; __i++)
        __ret[__i] = (__a[__i] > 0) ? 0xFFFF : 0x0000;
    return __ret;
}

/* vcgtzq_s32: compare greater than zero, int32x4_t -> uint32x4_t */
static __inline__ uint32x4_t __attribute__((__always_inline__))
vcgtzq_s32(int32x4_t __a)
{
    uint32x4_t __ret;
    for (int __i = 0; __i < 4; __i++)
        __ret[__i] = (__a[__i] > 0) ? 0xFFFFFFFF : 0x00000000;
    return __ret;
}

/* vcltzq_s16: compare less than zero, int16x8_t -> uint16x8_t */
static __inline__ uint16x8_t __attribute__((__always_inline__))
vcltzq_s16(int16x8_t __a)
{
    uint16x8_t __ret;
    for (int __i = 0; __i < 8; __i++)
        __ret[__i] = (__a[__i] < 0) ? 0xFFFF : 0x0000;
    return __ret;
}

/* ================================================================== */
/*              BITWISE SELECT (vbslq)                                */
/* ================================================================== */

/* ================================================================== */
/*              EXTRACT (vextq_u16)                                   */
/* ================================================================== */

/* vextq_u16: extract from pair of uint16x8_t */
#define vextq_u16(__a, __b, __n) __extension__ ({ \
    uint16x8_t __r; \
    unsigned short __tmp[16]; \
    __tmp[0] = (__a)[0]; __tmp[1] = (__a)[1]; \
    __tmp[2] = (__a)[2]; __tmp[3] = (__a)[3]; \
    __tmp[4] = (__a)[4]; __tmp[5] = (__a)[5]; \
    __tmp[6] = (__a)[6]; __tmp[7] = (__a)[7]; \
    __tmp[8] = (__b)[0]; __tmp[9] = (__b)[1]; \
    __tmp[10] = (__b)[2]; __tmp[11] = (__b)[3]; \
    __tmp[12] = (__b)[4]; __tmp[13] = (__b)[5]; \
    __tmp[14] = (__b)[6]; __tmp[15] = (__b)[7]; \
    __r[0] = __tmp[(__n)]; __r[1] = __tmp[(__n) + 1]; \
    __r[2] = __tmp[(__n) + 2]; __r[3] = __tmp[(__n) + 3]; \
    __r[4] = __tmp[(__n) + 4]; __r[5] = __tmp[(__n) + 5]; \
    __r[6] = __tmp[(__n) + 6]; __r[7] = __tmp[(__n) + 7]; \
    __r; \
})

/* vextq_s16: extract from pair of int16x8_t */
#define vextq_s16(__a, __b, __n) __extension__ ({ \
    int16x8_t __r; \
    short __tmp[16]; \
    __tmp[0] = (__a)[0]; __tmp[1] = (__a)[1]; \
    __tmp[2] = (__a)[2]; __tmp[3] = (__a)[3]; \
    __tmp[4] = (__a)[4]; __tmp[5] = (__a)[5]; \
    __tmp[6] = (__a)[6]; __tmp[7] = (__a)[7]; \
    __tmp[8] = (__b)[0]; __tmp[9] = (__b)[1]; \
    __tmp[10] = (__b)[2]; __tmp[11] = (__b)[3]; \
    __tmp[12] = (__b)[4]; __tmp[13] = (__b)[5]; \
    __tmp[14] = (__b)[6]; __tmp[15] = (__b)[7]; \
    __r[0] = __tmp[(__n)]; __r[1] = __tmp[(__n) + 1]; \
    __r[2] = __tmp[(__n) + 2]; __r[3] = __tmp[(__n) + 3]; \
    __r[4] = __tmp[(__n) + 4]; __r[5] = __tmp[(__n) + 5]; \
    __r[6] = __tmp[(__n) + 6]; __r[7] = __tmp[(__n) + 7]; \
    __r; \
})

/* ================================================================== */
/*              TABLE LOOKUP (vqtbl2q)                                */
/* ================================================================== */

/* vqtbl2q_u8: table lookup across 2 registers (32 bytes) */
static __inline__ uint8x16_t __attribute__((__always_inline__))
vqtbl2q_u8(uint8x16x2_t __a, uint8x16_t __b)
{
    uint8x16_t __ret;
    for (int __i = 0; __i < 16; __i++) {
        unsigned char __idx = __b[__i];
        if (__idx < 16)
            __ret[__i] = __a.val[0][__idx];
        else if (__idx < 32)
            __ret[__i] = __a.val[1][__idx - 16];
        else
            __ret[__i] = 0;
    }
    return __ret;
}

/* vqtbx2q_u8: table lookup extend across 2 registers */
static __inline__ uint8x16_t __attribute__((__always_inline__))
vqtbx2q_u8(uint8x16_t __def, uint8x16x2_t __a, uint8x16_t __b)
{
    uint8x16_t __ret;
    for (int __i = 0; __i < 16; __i++) {
        unsigned char __idx = __b[__i];
        if (__idx < 16)
            __ret[__i] = __a.val[0][__idx];
        else if (__idx < 32)
            __ret[__i] = __a.val[1][__idx - 16];
        else
            __ret[__i] = __def[__i];
    }
    return __ret;
}

/* vqtbl3q_u8: table lookup across 3 registers (48 bytes) */
static __inline__ uint8x16_t __attribute__((__always_inline__))
vqtbl3q_u8(uint8x16x3_t __a, uint8x16_t __b)
{
    uint8x16_t __ret;
    for (int __i = 0; __i < 16; __i++) {
        unsigned char __idx = __b[__i];
        if (__idx < 16)
            __ret[__i] = __a.val[0][__idx];
        else if (__idx < 32)
            __ret[__i] = __a.val[1][__idx - 16];
        else if (__idx < 48)
            __ret[__i] = __a.val[2][__idx - 32];
        else
            __ret[__i] = 0;
    }
    return __ret;
}

/* ================================================================== */
/*              UNZIP / DE-INTERLEAVE (AArch64 vuzp1/vuzp2)          */
/* ================================================================== */

/* vuzp1q_u16: unzip even elements from two uint16x8_t
 * result = {a[0], a[2], a[4], a[6], b[0], b[2], b[4], b[6]} */
static __inline__ uint16x8_t __attribute__((__always_inline__))
vuzp1q_u16(uint16x8_t __a, uint16x8_t __b)
{
    return __builtin_shufflevector(__a, __b, 0, 2, 4, 6, 8, 10, 12, 14);
}

/* vuzp2q_u16: unzip odd elements from two uint16x8_t
 * result = {a[1], a[3], a[5], a[7], b[1], b[3], b[5], b[7]} */
static __inline__ uint16x8_t __attribute__((__always_inline__))
vuzp2q_u16(uint16x8_t __a, uint16x8_t __b)
{
    return __builtin_shufflevector(__a, __b, 1, 3, 5, 7, 9, 11, 13, 15);
}

/* vuzp1q_u8: unzip even elements from two uint8x16_t */
static __inline__ uint8x16_t __attribute__((__always_inline__))
vuzp1q_u8(uint8x16_t __a, uint8x16_t __b)
{
    return __builtin_shufflevector(__a, __b, 0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30);
}

/* vuzp2q_u8: unzip odd elements from two uint8x16_t */
static __inline__ uint8x16_t __attribute__((__always_inline__))
vuzp2q_u8(uint8x16_t __a, uint8x16_t __b)
{
    return __builtin_shufflevector(__a, __b, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31);
}

/* vuzp1q_u32: unzip even elements from two uint32x4_t */
static __inline__ uint32x4_t __attribute__((__always_inline__))
vuzp1q_u32(uint32x4_t __a, uint32x4_t __b)
{
    return __builtin_shufflevector(__a, __b, 0, 2, 4, 6);
}

/* vuzp2q_u32: unzip odd elements from two uint32x4_t */
static __inline__ uint32x4_t __attribute__((__always_inline__))
vuzp2q_u32(uint32x4_t __a, uint32x4_t __b)
{
    return __builtin_shufflevector(__a, __b, 1, 3, 5, 7);
}

/* vzip1q_u16: zip/interleave low halves of two uint16x8_t
 * result = {a[0], b[0], a[1], b[1], a[2], b[2], a[3], b[3]} */
static __inline__ uint16x8_t __attribute__((__always_inline__))
vzip1q_u16(uint16x8_t __a, uint16x8_t __b)
{
    return __builtin_shufflevector(__a, __b, 0, 8, 1, 9, 2, 10, 3, 11);
}

/* vzip2q_u16: zip/interleave high halves of two uint16x8_t
 * result = {a[4], b[4], a[5], b[5], a[6], b[6], a[7], b[7]} */
static __inline__ uint16x8_t __attribute__((__always_inline__))
vzip2q_u16(uint16x8_t __a, uint16x8_t __b)
{
    return __builtin_shufflevector(__a, __b, 4, 12, 5, 13, 6, 14, 7, 15);
}

/* vzip1q_u32: zip/interleave low halves of two uint32x4_t */
static __inline__ uint32x4_t __attribute__((__always_inline__))
vzip1q_u32(uint32x4_t __a, uint32x4_t __b)
{
    return __builtin_shufflevector(__a, __b, 0, 4, 1, 5);
}

/* vzip2q_u32: zip/interleave high halves of two uint32x4_t */
static __inline__ uint32x4_t __attribute__((__always_inline__))
vzip2q_u32(uint32x4_t __a, uint32x4_t __b)
{
    return __builtin_shufflevector(__a, __b, 2, 6, 3, 7);
}

/* ================================================================== */
/*              ADDITIONAL REINTERPRET CASTS                          */
/* ================================================================== */

/* ================================================================== */
/*              ADDITIONAL SHIFT INTRINSICS                           */
/* ================================================================== */

/* ================================================================== */
/*         ADDITIONAL WIDENING / NARROWING INTRINSICS                 */
/* ================================================================== */

/* vmovl_u16: widen uint16x4_t to uint32x4_t */
static __inline__ uint32x4_t __attribute__((__always_inline__))
vmovl_u16(uint16x4_t __a)
{
    uint32x4_t __ret;
    __ret[0] = __a[0];
    __ret[1] = __a[1];
    __ret[2] = __a[2];
    __ret[3] = __a[3];
    return __ret;
}

/* vmovl_s16: widen int16x4_t to int32x4_t */
static __inline__ int32x4_t __attribute__((__always_inline__))
vmovl_s16(int16x4_t __a)
{
    int32x4_t __ret;
    __ret[0] = __a[0];
    __ret[1] = __a[1];
    __ret[2] = __a[2];
    __ret[3] = __a[3];
    return __ret;
}

/* vmovl_high_u16: widen high half of uint16x8_t to uint32x4_t */
static __inline__ uint32x4_t __attribute__((__always_inline__))
vmovl_high_u16(uint16x8_t __a)
{
    uint32x4_t __ret;
    __ret[0] = __a[4];
    __ret[1] = __a[5];
    __ret[2] = __a[6];
    __ret[3] = __a[7];
    return __ret;
}

/* vmovl_high_u8: widen high half of uint8x16_t to uint16x8_t */
static __inline__ uint16x8_t __attribute__((__always_inline__))
vmovl_high_u8(uint8x16_t __a)
{
    uint16x8_t __ret;
    for (int __i = 0; __i < 8; __i++)
        __ret[__i] = __a[__i + 8];
    return __ret;
}

/* ================================================================== */
/*              LANE / HALF / COMBINE INTRINSICS (s16)                */
/* ================================================================== */

/* vget_low_u16: get low half of uint16x8_t as uint16x4_t */
static __inline__ uint16x4_t __attribute__((__always_inline__))
vget_low_u16(uint16x8_t __a)
{
    uint64x2_t __w = (uint64x2_t)__a;
    unsigned long long __h = __w[0];
    return *(uint16x4_t *)&__h;
}

/* vget_high_u16: get high half of uint16x8_t as uint16x4_t */
static __inline__ uint16x4_t __attribute__((__always_inline__))
vget_high_u16(uint16x8_t __a)
{
    uint64x2_t __w = (uint64x2_t)__a;
    unsigned long long __h = __w[1];
    return *(uint16x4_t *)&__h;
}


/* ===== Shift and insert, and reversal ===== */

static __inline__ uint8x8_t __attribute__((__always_inline__))
vsri_n_u8(uint8x8_t __a, uint8x8_t __b, int __n)
{
    unsigned char __keep = (unsigned char)(__n == 8 ? -1 : ~(~0ull >> (64 - 8) >> __n));
    return (uint8x8_t)(((uint8x8_t)__a & (uint8x8_t){ __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep }) | (__n == 8 ? (uint8x8_t)__a ^ (uint8x8_t)__a : (uint8x8_t)__b >> __n));
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vsli_n_u8(uint8x8_t __a, uint8x8_t __b, int __n)
{
    unsigned char __keep = (unsigned char)(__n == 0 ? 0 : ~(~0ull << __n));
    return (uint8x8_t)(((uint8x8_t)__a & (uint8x8_t){ __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep }) | ((uint8x8_t)__b << __n));
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vsri_n_s8(int8x8_t __a, int8x8_t __b, int __n)
{
    unsigned char __keep = (unsigned char)(__n == 8 ? -1 : ~(~0ull >> (64 - 8) >> __n));
    return (int8x8_t)(((uint8x8_t)__a & (uint8x8_t){ __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep }) | (__n == 8 ? (uint8x8_t)__a ^ (uint8x8_t)__a : (uint8x8_t)__b >> __n));
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vsli_n_s8(int8x8_t __a, int8x8_t __b, int __n)
{
    unsigned char __keep = (unsigned char)(__n == 0 ? 0 : ~(~0ull << __n));
    return (int8x8_t)(((uint8x8_t)__a & (uint8x8_t){ __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep }) | ((uint8x8_t)__b << __n));
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vsri_n_u16(uint16x4_t __a, uint16x4_t __b, int __n)
{
    unsigned short __keep = (unsigned short)(__n == 16 ? -1 : ~(~0ull >> (64 - 16) >> __n));
    return (uint16x4_t)(((uint16x4_t)__a & (uint16x4_t){ __keep, __keep, __keep, __keep }) | (__n == 16 ? (uint16x4_t)__a ^ (uint16x4_t)__a : (uint16x4_t)__b >> __n));
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vsli_n_u16(uint16x4_t __a, uint16x4_t __b, int __n)
{
    unsigned short __keep = (unsigned short)(__n == 0 ? 0 : ~(~0ull << __n));
    return (uint16x4_t)(((uint16x4_t)__a & (uint16x4_t){ __keep, __keep, __keep, __keep }) | ((uint16x4_t)__b << __n));
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vsri_n_s16(int16x4_t __a, int16x4_t __b, int __n)
{
    unsigned short __keep = (unsigned short)(__n == 16 ? -1 : ~(~0ull >> (64 - 16) >> __n));
    return (int16x4_t)(((uint16x4_t)__a & (uint16x4_t){ __keep, __keep, __keep, __keep }) | (__n == 16 ? (uint16x4_t)__a ^ (uint16x4_t)__a : (uint16x4_t)__b >> __n));
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vsli_n_s16(int16x4_t __a, int16x4_t __b, int __n)
{
    unsigned short __keep = (unsigned short)(__n == 0 ? 0 : ~(~0ull << __n));
    return (int16x4_t)(((uint16x4_t)__a & (uint16x4_t){ __keep, __keep, __keep, __keep }) | ((uint16x4_t)__b << __n));
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vsri_n_u32(uint32x2_t __a, uint32x2_t __b, int __n)
{
    unsigned int __keep = (unsigned int)(__n == 32 ? -1 : ~(~0ull >> (64 - 32) >> __n));
    return (uint32x2_t)(((uint32x2_t)__a & (uint32x2_t){ __keep, __keep }) | (__n == 32 ? (uint32x2_t)__a ^ (uint32x2_t)__a : (uint32x2_t)__b >> __n));
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vsli_n_u32(uint32x2_t __a, uint32x2_t __b, int __n)
{
    unsigned int __keep = (unsigned int)(__n == 0 ? 0 : ~(~0ull << __n));
    return (uint32x2_t)(((uint32x2_t)__a & (uint32x2_t){ __keep, __keep }) | ((uint32x2_t)__b << __n));
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vsri_n_s32(int32x2_t __a, int32x2_t __b, int __n)
{
    unsigned int __keep = (unsigned int)(__n == 32 ? -1 : ~(~0ull >> (64 - 32) >> __n));
    return (int32x2_t)(((uint32x2_t)__a & (uint32x2_t){ __keep, __keep }) | (__n == 32 ? (uint32x2_t)__a ^ (uint32x2_t)__a : (uint32x2_t)__b >> __n));
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vsli_n_s32(int32x2_t __a, int32x2_t __b, int __n)
{
    unsigned int __keep = (unsigned int)(__n == 0 ? 0 : ~(~0ull << __n));
    return (int32x2_t)(((uint32x2_t)__a & (uint32x2_t){ __keep, __keep }) | ((uint32x2_t)__b << __n));
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vsri_n_u64(uint64x1_t __a, uint64x1_t __b, int __n)
{
    unsigned long long __keep = (unsigned long long)(__n == 64 ? -1 : ~(~0ull >> (64 - 64) >> __n));
    return (uint64x1_t)(((uint64x1_t)__a & (uint64x1_t){ __keep }) | (__n == 64 ? (uint64x1_t)__a ^ (uint64x1_t)__a : (uint64x1_t)__b >> __n));
}

static __inline__ uint64x1_t __attribute__((__always_inline__))
vsli_n_u64(uint64x1_t __a, uint64x1_t __b, int __n)
{
    unsigned long long __keep = (unsigned long long)(__n == 0 ? 0 : ~(~0ull << __n));
    return (uint64x1_t)(((uint64x1_t)__a & (uint64x1_t){ __keep }) | ((uint64x1_t)__b << __n));
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vsri_n_s64(int64x1_t __a, int64x1_t __b, int __n)
{
    unsigned long long __keep = (unsigned long long)(__n == 64 ? -1 : ~(~0ull >> (64 - 64) >> __n));
    return (int64x1_t)(((uint64x1_t)__a & (uint64x1_t){ __keep }) | (__n == 64 ? (uint64x1_t)__a ^ (uint64x1_t)__a : (uint64x1_t)__b >> __n));
}

static __inline__ int64x1_t __attribute__((__always_inline__))
vsli_n_s64(int64x1_t __a, int64x1_t __b, int __n)
{
    unsigned long long __keep = (unsigned long long)(__n == 0 ? 0 : ~(~0ull << __n));
    return (int64x1_t)(((uint64x1_t)__a & (uint64x1_t){ __keep }) | ((uint64x1_t)__b << __n));
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vrev32_u16(uint16x4_t __a)
{
    uint32x2_t __w = (uint32x2_t)__a;
    return (uint16x4_t)((__w << 16) | (__w >> 16));
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vrev32_s16(int16x4_t __a)
{
    uint32x2_t __w = (uint32x2_t)__a;
    return (int16x4_t)((__w << 16) | (__w >> 16));
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vrev16_u8(uint8x8_t __a)
{
    uint16x4_t __w = (uint16x4_t)__a;
    return (uint8x8_t)((__w << 8) | (__w >> 8));
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vrev16_s8(int8x8_t __a)
{
    uint16x4_t __w = (uint16x4_t)__a;
    return (int8x8_t)((__w << 8) | (__w >> 8));
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vrev64_u32(uint32x2_t __a)
{
    uint64x1_t __w = (uint64x1_t)__a;
    return (uint32x2_t)((__w << 32) | (__w >> 32));
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vrev64_s32(int32x2_t __a)
{
    uint64x1_t __w = (uint64x1_t)__a;
    return (int32x2_t)((__w << 32) | (__w >> 32));
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vsriq_n_u8(uint8x16_t __a, uint8x16_t __b, int __n)
{
    unsigned char __keep = (unsigned char)(__n == 8 ? -1 : ~(~0ull >> (64 - 8) >> __n));
    return (uint8x16_t)(((uint8x16_t)__a & (uint8x16_t){ __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep }) | (__n == 8 ? (uint8x16_t)__a ^ (uint8x16_t)__a : (uint8x16_t)__b >> __n));
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vsliq_n_u8(uint8x16_t __a, uint8x16_t __b, int __n)
{
    unsigned char __keep = (unsigned char)(__n == 0 ? 0 : ~(~0ull << __n));
    return (uint8x16_t)(((uint8x16_t)__a & (uint8x16_t){ __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep }) | ((uint8x16_t)__b << __n));
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vsriq_n_s8(int8x16_t __a, int8x16_t __b, int __n)
{
    unsigned char __keep = (unsigned char)(__n == 8 ? -1 : ~(~0ull >> (64 - 8) >> __n));
    return (int8x16_t)(((uint8x16_t)__a & (uint8x16_t){ __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep }) | (__n == 8 ? (uint8x16_t)__a ^ (uint8x16_t)__a : (uint8x16_t)__b >> __n));
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vsliq_n_s8(int8x16_t __a, int8x16_t __b, int __n)
{
    unsigned char __keep = (unsigned char)(__n == 0 ? 0 : ~(~0ull << __n));
    return (int8x16_t)(((uint8x16_t)__a & (uint8x16_t){ __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep }) | ((uint8x16_t)__b << __n));
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vsriq_n_u16(uint16x8_t __a, uint16x8_t __b, int __n)
{
    unsigned short __keep = (unsigned short)(__n == 16 ? -1 : ~(~0ull >> (64 - 16) >> __n));
    return (uint16x8_t)(((uint16x8_t)__a & (uint16x8_t){ __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep }) | (__n == 16 ? (uint16x8_t)__a ^ (uint16x8_t)__a : (uint16x8_t)__b >> __n));
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vsliq_n_u16(uint16x8_t __a, uint16x8_t __b, int __n)
{
    unsigned short __keep = (unsigned short)(__n == 0 ? 0 : ~(~0ull << __n));
    return (uint16x8_t)(((uint16x8_t)__a & (uint16x8_t){ __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep }) | ((uint16x8_t)__b << __n));
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vsriq_n_s16(int16x8_t __a, int16x8_t __b, int __n)
{
    unsigned short __keep = (unsigned short)(__n == 16 ? -1 : ~(~0ull >> (64 - 16) >> __n));
    return (int16x8_t)(((uint16x8_t)__a & (uint16x8_t){ __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep }) | (__n == 16 ? (uint16x8_t)__a ^ (uint16x8_t)__a : (uint16x8_t)__b >> __n));
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vsliq_n_s16(int16x8_t __a, int16x8_t __b, int __n)
{
    unsigned short __keep = (unsigned short)(__n == 0 ? 0 : ~(~0ull << __n));
    return (int16x8_t)(((uint16x8_t)__a & (uint16x8_t){ __keep, __keep, __keep, __keep, __keep, __keep, __keep, __keep }) | ((uint16x8_t)__b << __n));
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vsriq_n_u32(uint32x4_t __a, uint32x4_t __b, int __n)
{
    unsigned int __keep = (unsigned int)(__n == 32 ? -1 : ~(~0ull >> (64 - 32) >> __n));
    return (uint32x4_t)(((uint32x4_t)__a & (uint32x4_t){ __keep, __keep, __keep, __keep }) | (__n == 32 ? (uint32x4_t)__a ^ (uint32x4_t)__a : (uint32x4_t)__b >> __n));
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vsliq_n_u32(uint32x4_t __a, uint32x4_t __b, int __n)
{
    unsigned int __keep = (unsigned int)(__n == 0 ? 0 : ~(~0ull << __n));
    return (uint32x4_t)(((uint32x4_t)__a & (uint32x4_t){ __keep, __keep, __keep, __keep }) | ((uint32x4_t)__b << __n));
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vsriq_n_s32(int32x4_t __a, int32x4_t __b, int __n)
{
    unsigned int __keep = (unsigned int)(__n == 32 ? -1 : ~(~0ull >> (64 - 32) >> __n));
    return (int32x4_t)(((uint32x4_t)__a & (uint32x4_t){ __keep, __keep, __keep, __keep }) | (__n == 32 ? (uint32x4_t)__a ^ (uint32x4_t)__a : (uint32x4_t)__b >> __n));
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vsliq_n_s32(int32x4_t __a, int32x4_t __b, int __n)
{
    unsigned int __keep = (unsigned int)(__n == 0 ? 0 : ~(~0ull << __n));
    return (int32x4_t)(((uint32x4_t)__a & (uint32x4_t){ __keep, __keep, __keep, __keep }) | ((uint32x4_t)__b << __n));
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vsriq_n_u64(uint64x2_t __a, uint64x2_t __b, int __n)
{
    unsigned long long __keep = (unsigned long long)(__n == 64 ? -1 : ~(~0ull >> (64 - 64) >> __n));
    return (uint64x2_t)(((uint64x2_t)__a & (uint64x2_t){ __keep, __keep }) | (__n == 64 ? (uint64x2_t)__a ^ (uint64x2_t)__a : (uint64x2_t)__b >> __n));
}

static __inline__ uint64x2_t __attribute__((__always_inline__))
vsliq_n_u64(uint64x2_t __a, uint64x2_t __b, int __n)
{
    unsigned long long __keep = (unsigned long long)(__n == 0 ? 0 : ~(~0ull << __n));
    return (uint64x2_t)(((uint64x2_t)__a & (uint64x2_t){ __keep, __keep }) | ((uint64x2_t)__b << __n));
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vsriq_n_s64(int64x2_t __a, int64x2_t __b, int __n)
{
    unsigned long long __keep = (unsigned long long)(__n == 64 ? -1 : ~(~0ull >> (64 - 64) >> __n));
    return (int64x2_t)(((uint64x2_t)__a & (uint64x2_t){ __keep, __keep }) | (__n == 64 ? (uint64x2_t)__a ^ (uint64x2_t)__a : (uint64x2_t)__b >> __n));
}

static __inline__ int64x2_t __attribute__((__always_inline__))
vsliq_n_s64(int64x2_t __a, int64x2_t __b, int __n)
{
    unsigned long long __keep = (unsigned long long)(__n == 0 ? 0 : ~(~0ull << __n));
    return (int64x2_t)(((uint64x2_t)__a & (uint64x2_t){ __keep, __keep }) | ((uint64x2_t)__b << __n));
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vrev32q_u16(uint16x8_t __a)
{
    uint32x4_t __w = (uint32x4_t)__a;
    return (uint16x8_t)((__w << 16) | (__w >> 16));
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vrev32q_s16(int16x8_t __a)
{
    uint32x4_t __w = (uint32x4_t)__a;
    return (int16x8_t)((__w << 16) | (__w >> 16));
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vrev16q_u8(uint8x16_t __a)
{
    uint16x8_t __w = (uint16x8_t)__a;
    return (uint8x16_t)((__w << 8) | (__w >> 8));
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vrev16q_s8(int8x16_t __a)
{
    uint16x8_t __w = (uint16x8_t)__a;
    return (int8x16_t)((__w << 8) | (__w >> 8));
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vrev64q_u32(uint32x4_t __a)
{
    uint64x2_t __w = (uint64x2_t)__a;
    return (uint32x4_t)((__w << 32) | (__w >> 32));
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vrev64q_s32(int32x4_t __a)
{
    uint64x2_t __w = (uint64x2_t)__a;
    return (int32x4_t)((__w << 32) | (__w >> 32));
}

/* ===== Transposes ===== */

static __inline__ uint8x8_t __attribute__((__always_inline__))
vtrn1_u8(uint8x8_t __a, uint8x8_t __b)
{
    return __builtin_shufflevector(__a, __b, 0, 8, 2, 10, 4, 12, 6, 14);
}

static __inline__ uint8x8_t __attribute__((__always_inline__))
vtrn2_u8(uint8x8_t __a, uint8x8_t __b)
{
    return __builtin_shufflevector(__a, __b, 1, 9, 3, 11, 5, 13, 7, 15);
}

static __inline__ uint8x8x2_t __attribute__((__always_inline__))
vtrn_u8(uint8x8_t __a, uint8x8_t __b)
{
    uint8x8x2_t __ret;
    __ret.val[0] = vtrn1_u8(__a, __b);
    __ret.val[1] = vtrn2_u8(__a, __b);
    return __ret;
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vtrn1_s8(int8x8_t __a, int8x8_t __b)
{
    return __builtin_shufflevector(__a, __b, 0, 8, 2, 10, 4, 12, 6, 14);
}

static __inline__ int8x8_t __attribute__((__always_inline__))
vtrn2_s8(int8x8_t __a, int8x8_t __b)
{
    return __builtin_shufflevector(__a, __b, 1, 9, 3, 11, 5, 13, 7, 15);
}

static __inline__ int8x8x2_t __attribute__((__always_inline__))
vtrn_s8(int8x8_t __a, int8x8_t __b)
{
    int8x8x2_t __ret;
    __ret.val[0] = vtrn1_s8(__a, __b);
    __ret.val[1] = vtrn2_s8(__a, __b);
    return __ret;
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vtrn1_u16(uint16x4_t __a, uint16x4_t __b)
{
    return __builtin_shufflevector(__a, __b, 0, 4, 2, 6);
}

static __inline__ uint16x4_t __attribute__((__always_inline__))
vtrn2_u16(uint16x4_t __a, uint16x4_t __b)
{
    return __builtin_shufflevector(__a, __b, 1, 5, 3, 7);
}

static __inline__ uint16x4x2_t __attribute__((__always_inline__))
vtrn_u16(uint16x4_t __a, uint16x4_t __b)
{
    uint16x4x2_t __ret;
    __ret.val[0] = vtrn1_u16(__a, __b);
    __ret.val[1] = vtrn2_u16(__a, __b);
    return __ret;
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vtrn1_s16(int16x4_t __a, int16x4_t __b)
{
    return __builtin_shufflevector(__a, __b, 0, 4, 2, 6);
}

static __inline__ int16x4_t __attribute__((__always_inline__))
vtrn2_s16(int16x4_t __a, int16x4_t __b)
{
    return __builtin_shufflevector(__a, __b, 1, 5, 3, 7);
}

static __inline__ int16x4x2_t __attribute__((__always_inline__))
vtrn_s16(int16x4_t __a, int16x4_t __b)
{
    int16x4x2_t __ret;
    __ret.val[0] = vtrn1_s16(__a, __b);
    __ret.val[1] = vtrn2_s16(__a, __b);
    return __ret;
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vtrn1_u32(uint32x2_t __a, uint32x2_t __b)
{
    return __builtin_shufflevector(__a, __b, 0, 2);
}

static __inline__ uint32x2_t __attribute__((__always_inline__))
vtrn2_u32(uint32x2_t __a, uint32x2_t __b)
{
    return __builtin_shufflevector(__a, __b, 1, 3);
}

static __inline__ uint32x2x2_t __attribute__((__always_inline__))
vtrn_u32(uint32x2_t __a, uint32x2_t __b)
{
    uint32x2x2_t __ret;
    __ret.val[0] = vtrn1_u32(__a, __b);
    __ret.val[1] = vtrn2_u32(__a, __b);
    return __ret;
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vtrn1_s32(int32x2_t __a, int32x2_t __b)
{
    return __builtin_shufflevector(__a, __b, 0, 2);
}

static __inline__ int32x2_t __attribute__((__always_inline__))
vtrn2_s32(int32x2_t __a, int32x2_t __b)
{
    return __builtin_shufflevector(__a, __b, 1, 3);
}

static __inline__ int32x2x2_t __attribute__((__always_inline__))
vtrn_s32(int32x2_t __a, int32x2_t __b)
{
    int32x2x2_t __ret;
    __ret.val[0] = vtrn1_s32(__a, __b);
    __ret.val[1] = vtrn2_s32(__a, __b);
    return __ret;
}

static __inline__ float32x2_t __attribute__((__always_inline__))
vtrn1_f32(float32x2_t __a, float32x2_t __b)
{
    return __builtin_shufflevector(__a, __b, 0, 2);
}

static __inline__ float32x2_t __attribute__((__always_inline__))
vtrn2_f32(float32x2_t __a, float32x2_t __b)
{
    return __builtin_shufflevector(__a, __b, 1, 3);
}

static __inline__ float32x2x2_t __attribute__((__always_inline__))
vtrn_f32(float32x2_t __a, float32x2_t __b)
{
    float32x2x2_t __ret;
    __ret.val[0] = vtrn1_f32(__a, __b);
    __ret.val[1] = vtrn2_f32(__a, __b);
    return __ret;
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vtrn1q_u8(uint8x16_t __a, uint8x16_t __b)
{
    return __builtin_shufflevector(__a, __b, 0, 16, 2, 18, 4, 20, 6, 22, 8, 24, 10, 26, 12, 28, 14, 30);
}

static __inline__ uint8x16_t __attribute__((__always_inline__))
vtrn2q_u8(uint8x16_t __a, uint8x16_t __b)
{
    return __builtin_shufflevector(__a, __b, 1, 17, 3, 19, 5, 21, 7, 23, 9, 25, 11, 27, 13, 29, 15, 31);
}

static __inline__ uint8x16x2_t __attribute__((__always_inline__))
vtrnq_u8(uint8x16_t __a, uint8x16_t __b)
{
    uint8x16x2_t __ret;
    __ret.val[0] = vtrn1q_u8(__a, __b);
    __ret.val[1] = vtrn2q_u8(__a, __b);
    return __ret;
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vtrn1q_s8(int8x16_t __a, int8x16_t __b)
{
    return __builtin_shufflevector(__a, __b, 0, 16, 2, 18, 4, 20, 6, 22, 8, 24, 10, 26, 12, 28, 14, 30);
}

static __inline__ int8x16_t __attribute__((__always_inline__))
vtrn2q_s8(int8x16_t __a, int8x16_t __b)
{
    return __builtin_shufflevector(__a, __b, 1, 17, 3, 19, 5, 21, 7, 23, 9, 25, 11, 27, 13, 29, 15, 31);
}

static __inline__ int8x16x2_t __attribute__((__always_inline__))
vtrnq_s8(int8x16_t __a, int8x16_t __b)
{
    int8x16x2_t __ret;
    __ret.val[0] = vtrn1q_s8(__a, __b);
    __ret.val[1] = vtrn2q_s8(__a, __b);
    return __ret;
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vtrn1q_u16(uint16x8_t __a, uint16x8_t __b)
{
    return __builtin_shufflevector(__a, __b, 0, 8, 2, 10, 4, 12, 6, 14);
}

static __inline__ uint16x8_t __attribute__((__always_inline__))
vtrn2q_u16(uint16x8_t __a, uint16x8_t __b)
{
    return __builtin_shufflevector(__a, __b, 1, 9, 3, 11, 5, 13, 7, 15);
}

static __inline__ uint16x8x2_t __attribute__((__always_inline__))
vtrnq_u16(uint16x8_t __a, uint16x8_t __b)
{
    uint16x8x2_t __ret;
    __ret.val[0] = vtrn1q_u16(__a, __b);
    __ret.val[1] = vtrn2q_u16(__a, __b);
    return __ret;
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vtrn1q_s16(int16x8_t __a, int16x8_t __b)
{
    return __builtin_shufflevector(__a, __b, 0, 8, 2, 10, 4, 12, 6, 14);
}

static __inline__ int16x8_t __attribute__((__always_inline__))
vtrn2q_s16(int16x8_t __a, int16x8_t __b)
{
    return __builtin_shufflevector(__a, __b, 1, 9, 3, 11, 5, 13, 7, 15);
}

static __inline__ int16x8x2_t __attribute__((__always_inline__))
vtrnq_s16(int16x8_t __a, int16x8_t __b)
{
    int16x8x2_t __ret;
    __ret.val[0] = vtrn1q_s16(__a, __b);
    __ret.val[1] = vtrn2q_s16(__a, __b);
    return __ret;
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vtrn1q_u32(uint32x4_t __a, uint32x4_t __b)
{
    return __builtin_shufflevector(__a, __b, 0, 4, 2, 6);
}

static __inline__ uint32x4_t __attribute__((__always_inline__))
vtrn2q_u32(uint32x4_t __a, uint32x4_t __b)
{
    return __builtin_shufflevector(__a, __b, 1, 5, 3, 7);
}

static __inline__ uint32x4x2_t __attribute__((__always_inline__))
vtrnq_u32(uint32x4_t __a, uint32x4_t __b)
{
    uint32x4x2_t __ret;
    __ret.val[0] = vtrn1q_u32(__a, __b);
    __ret.val[1] = vtrn2q_u32(__a, __b);
    return __ret;
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vtrn1q_s32(int32x4_t __a, int32x4_t __b)
{
    return __builtin_shufflevector(__a, __b, 0, 4, 2, 6);
}

static __inline__ int32x4_t __attribute__((__always_inline__))
vtrn2q_s32(int32x4_t __a, int32x4_t __b)
{
    return __builtin_shufflevector(__a, __b, 1, 5, 3, 7);
}

static __inline__ int32x4x2_t __attribute__((__always_inline__))
vtrnq_s32(int32x4_t __a, int32x4_t __b)
{
    int32x4x2_t __ret;
    __ret.val[0] = vtrn1q_s32(__a, __b);
    __ret.val[1] = vtrn2q_s32(__a, __b);
    return __ret;
}

static __inline__ float32x4_t __attribute__((__always_inline__))
vtrn1q_f32(float32x4_t __a, float32x4_t __b)
{
    return __builtin_shufflevector(__a, __b, 0, 4, 2, 6);
}

static __inline__ float32x4_t __attribute__((__always_inline__))
vtrn2q_f32(float32x4_t __a, float32x4_t __b)
{
    return __builtin_shufflevector(__a, __b, 1, 5, 3, 7);
}

static __inline__ float32x4x2_t __attribute__((__always_inline__))
vtrnq_f32(float32x4_t __a, float32x4_t __b)
{
    float32x4x2_t __ret;
    __ret.val[0] = vtrn1q_f32(__a, __b);
    __ret.val[1] = vtrn2q_f32(__a, __b);
    return __ret;
}

/* ================================================================== */
/*              ONE-INSTRUCTION INTRINSICS (INLINE ASM)               */
/* ================================================================== */

/*
 * Each of these is the instruction (or the short sequence) that the ACLE
 * names for it, so saturation also sets FPSR.QC as the hardware does. An
 * intrinsic with an immediate or lane operand is a macro, because the "i"
 * constraint needs a constant even at -O0. ld2/ld3/ld4, st2/st3/st4 and
 * tbl/tbx take consecutive registers, so they go through v16-v19.
 */

typedef struct { uint16x4_t val[3]; } uint16x4x3_t;
typedef struct { uint16x8_t val[3]; } uint16x8x3_t;
typedef struct { uint32x2_t val[3]; } uint32x2x3_t;
typedef struct { uint32x4_t val[3]; } uint32x4x3_t;
typedef struct { uint64x1_t val[2]; } uint64x1x2_t;
typedef struct { uint64x1_t val[3]; } uint64x1x3_t;
typedef struct { uint64x1_t val[4]; } uint64x1x4_t;
typedef struct { uint64x2_t val[2]; } uint64x2x2_t;
typedef struct { uint64x2_t val[3]; } uint64x2x3_t;
typedef struct { uint64x2_t val[4]; } uint64x2x4_t;
typedef struct { int8x8_t val[3]; } int8x8x3_t;
typedef struct { int8x8_t val[4]; } int8x8x4_t;
typedef struct { int8x16_t val[3]; } int8x16x3_t;
typedef struct { int8x16_t val[4]; } int8x16x4_t;
typedef struct { int16x4_t val[3]; } int16x4x3_t;
typedef struct { int16x4_t val[4]; } int16x4x4_t;
typedef struct { int16x8_t val[3]; } int16x8x3_t;
typedef struct { int16x8_t val[4]; } int16x8x4_t;
typedef struct { int32x2_t val[3]; } int32x2x3_t;
typedef struct { int32x2_t val[4]; } int32x2x4_t;
typedef struct { int32x4_t val[3]; } int32x4x3_t;
typedef struct { int32x4_t val[4]; } int32x4x4_t;
typedef struct { int64x1_t val[2]; } int64x1x2_t;
typedef struct { int64x1_t val[3]; } int64x1x3_t;
typedef struct { int64x1_t val[4]; } int64x1x4_t;
typedef struct { int64x2_t val[2]; } int64x2x2_t;
typedef struct { int64x2_t val[3]; } int64x2x3_t;
typedef struct { int64x2_t val[4]; } int64x2x4_t;
typedef struct { float32x2_t val[3]; } float32x2x3_t;
typedef struct { float32x2_t val[4]; } float32x2x4_t;
typedef struct { float32x4_t val[3]; } float32x4x3_t;
typedef struct { float32x4_t val[4]; } float32x4x4_t;
typedef struct { float64x1_t val[2]; } float64x1x2_t;
typedef struct { float64x1_t val[3]; } float64x1x3_t;
typedef struct { float64x1_t val[4]; } float64x1x4_t;
typedef struct { float64x2_t val[2]; } float64x2x2_t;
typedef struct { float64x2_t val[3]; } float64x2x3_t;
typedef struct { float64x2_t val[4]; } float64x2x4_t;
typedef struct { poly8x8_t val[2]; } poly8x8x2_t;
typedef struct { poly8x8_t val[3]; } poly8x8x3_t;
typedef struct { poly8x8_t val[4]; } poly8x8x4_t;
typedef struct { poly8x16_t val[2]; } poly8x16x2_t;
typedef struct { poly8x16_t val[3]; } poly8x16x3_t;
typedef struct { poly8x16_t val[4]; } poly8x16x4_t;
typedef struct { poly16x4_t val[2]; } poly16x4x2_t;
typedef struct { poly16x4_t val[3]; } poly16x4x3_t;
typedef struct { poly16x4_t val[4]; } poly16x4x4_t;
typedef struct { poly16x8_t val[2]; } poly16x8x2_t;
typedef struct { poly16x8_t val[3]; } poly16x8x3_t;
typedef struct { poly16x8_t val[4]; } poly16x8x4_t;
typedef struct { poly64x1_t val[2]; } poly64x1x2_t;
typedef struct { poly64x1_t val[3]; } poly64x1x3_t;
typedef struct { poly64x1_t val[4]; } poly64x1x4_t;
typedef struct { poly64x2_t val[2]; } poly64x2x2_t;
typedef struct { poly64x2_t val[3]; } poly64x2x3_t;
typedef struct { poly64x2_t val[4]; } poly64x2x4_t;

#define __CCC_NEON_FN static __inline__ __attribute__((__always_inline__))

__CCC_NEON_FN int16x4_t
vaba_s16(int16x4_t __s0, int16x4_t __s1, int16x4_t __s2)
{
    __asm__("saba %0.4h, %1.4h, %2.4h" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int32x2_t
vaba_s32(int32x2_t __s0, int32x2_t __s1, int32x2_t __s2)
{
    __asm__("saba %0.2s, %1.2s, %2.2s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int8x8_t
vaba_s8(int8x8_t __s0, int8x8_t __s1, int8x8_t __s2)
{
    __asm__("saba %0.8b, %1.8b, %2.8b" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN uint16x4_t
vaba_u16(uint16x4_t __s0, uint16x4_t __s1, uint16x4_t __s2)
{
    __asm__("uaba %0.4h, %1.4h, %2.4h" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN uint32x2_t
vaba_u32(uint32x2_t __s0, uint32x2_t __s1, uint32x2_t __s2)
{
    __asm__("uaba %0.2s, %1.2s, %2.2s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN uint8x8_t
vaba_u8(uint8x8_t __s0, uint8x8_t __s1, uint8x8_t __s2)
{
    __asm__("uaba %0.8b, %1.8b, %2.8b" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int32x4_t
vabal_high_s16(int32x4_t __s0, int16x8_t __s1, int16x8_t __s2)
{
    __asm__("sabal2 %0.4s, %1.8h, %2.8h" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int64x2_t
vabal_high_s32(int64x2_t __s0, int32x4_t __s1, int32x4_t __s2)
{
    __asm__("sabal2 %0.2d, %1.4s, %2.4s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int16x8_t
vabal_high_s8(int16x8_t __s0, int8x16_t __s1, int8x16_t __s2)
{
    __asm__("sabal2 %0.8h, %1.16b, %2.16b" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN uint32x4_t
vabal_high_u16(uint32x4_t __s0, uint16x8_t __s1, uint16x8_t __s2)
{
    __asm__("uabal2 %0.4s, %1.8h, %2.8h" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN uint64x2_t
vabal_high_u32(uint64x2_t __s0, uint32x4_t __s1, uint32x4_t __s2)
{
    __asm__("uabal2 %0.2d, %1.4s, %2.4s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN uint16x8_t
vabal_high_u8(uint16x8_t __s0, uint8x16_t __s1, uint8x16_t __s2)
{
    __asm__("uabal2 %0.8h, %1.16b, %2.16b" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int32x4_t
vabal_s16(int32x4_t __s0, int16x4_t __s1, int16x4_t __s2)
{
    __asm__("sabal %0.4s, %1.4h, %2.4h" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int64x2_t
vabal_s32(int64x2_t __s0, int32x2_t __s1, int32x2_t __s2)
{
    __asm__("sabal %0.2d, %1.2s, %2.2s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int16x8_t
vabal_s8(int16x8_t __s0, int8x8_t __s1, int8x8_t __s2)
{
    __asm__("sabal %0.8h, %1.8b, %2.8b" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN uint32x4_t
vabal_u16(uint32x4_t __s0, uint16x4_t __s1, uint16x4_t __s2)
{
    __asm__("uabal %0.4s, %1.4h, %2.4h" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN uint64x2_t
vabal_u32(uint64x2_t __s0, uint32x2_t __s1, uint32x2_t __s2)
{
    __asm__("uabal %0.2d, %1.2s, %2.2s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN uint16x8_t
vabal_u8(uint16x8_t __s0, uint8x8_t __s1, uint8x8_t __s2)
{
    __asm__("uabal %0.8h, %1.8b, %2.8b" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int16x8_t
vabaq_s16(int16x8_t __s0, int16x8_t __s1, int16x8_t __s2)
{
    __asm__("saba %0.8h, %1.8h, %2.8h" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int32x4_t
vabaq_s32(int32x4_t __s0, int32x4_t __s1, int32x4_t __s2)
{
    __asm__("saba %0.4s, %1.4s, %2.4s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int8x16_t
vabaq_s8(int8x16_t __s0, int8x16_t __s1, int8x16_t __s2)
{
    __asm__("saba %0.16b, %1.16b, %2.16b" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN uint16x8_t
vabaq_u16(uint16x8_t __s0, uint16x8_t __s1, uint16x8_t __s2)
{
    __asm__("uaba %0.8h, %1.8h, %2.8h" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN uint32x4_t
vabaq_u32(uint32x4_t __s0, uint32x4_t __s1, uint32x4_t __s2)
{
    __asm__("uaba %0.4s, %1.4s, %2.4s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN uint8x16_t
vabaq_u8(uint8x16_t __s0, uint8x16_t __s1, uint8x16_t __s2)
{
    __asm__("uaba %0.16b, %1.16b, %2.16b" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN float32x2_t
vabd_f32(float32x2_t __s0, float32x2_t __s1)
{
    float32x2_t __ret;
    __asm__("fabd %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x1_t
vabd_f64(float64x1_t __s0, float64x1_t __s1)
{
    float64x1_t __ret;
    __asm__("fabd %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vabd_s16(int16x4_t __s0, int16x4_t __s1)
{
    int16x4_t __ret;
    __asm__("sabd %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vabd_s32(int32x2_t __s0, int32x2_t __s1)
{
    int32x2_t __ret;
    __asm__("sabd %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vabd_s8(int8x8_t __s0, int8x8_t __s1)
{
    int8x8_t __ret;
    __asm__("sabd %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vabd_u16(uint16x4_t __s0, uint16x4_t __s1)
{
    uint16x4_t __ret;
    __asm__("uabd %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vabd_u32(uint32x2_t __s0, uint32x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("uabd %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vabd_u8(uint8x8_t __s0, uint8x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("uabd %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64_t
vabdd_f64(float64_t __s0, float64_t __s1)
{
    float64_t __ret;
    __asm__("fabd %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vabdl_high_s16(int16x8_t __s0, int16x8_t __s1)
{
    int32x4_t __ret;
    __asm__("sabdl2 %0.4s, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vabdl_high_s32(int32x4_t __s0, int32x4_t __s1)
{
    int64x2_t __ret;
    __asm__("sabdl2 %0.2d, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vabdl_high_s8(int8x16_t __s0, int8x16_t __s1)
{
    int16x8_t __ret;
    __asm__("sabdl2 %0.8h, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vabdl_high_u16(uint16x8_t __s0, uint16x8_t __s1)
{
    uint32x4_t __ret;
    __asm__("uabdl2 %0.4s, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vabdl_high_u32(uint32x4_t __s0, uint32x4_t __s1)
{
    uint64x2_t __ret;
    __asm__("uabdl2 %0.2d, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vabdl_high_u8(uint8x16_t __s0, uint8x16_t __s1)
{
    uint16x8_t __ret;
    __asm__("uabdl2 %0.8h, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vabdl_s16(int16x4_t __s0, int16x4_t __s1)
{
    int32x4_t __ret;
    __asm__("sabdl %0.4s, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vabdl_s32(int32x2_t __s0, int32x2_t __s1)
{
    int64x2_t __ret;
    __asm__("sabdl %0.2d, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vabdl_s8(int8x8_t __s0, int8x8_t __s1)
{
    int16x8_t __ret;
    __asm__("sabdl %0.8h, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vabdl_u16(uint16x4_t __s0, uint16x4_t __s1)
{
    uint32x4_t __ret;
    __asm__("uabdl %0.4s, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vabdl_u32(uint32x2_t __s0, uint32x2_t __s1)
{
    uint64x2_t __ret;
    __asm__("uabdl %0.2d, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vabdq_f32(float32x4_t __s0, float32x4_t __s1)
{
    float32x4_t __ret;
    __asm__("fabd %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vabdq_f64(float64x2_t __s0, float64x2_t __s1)
{
    float64x2_t __ret;
    __asm__("fabd %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vabdq_s16(int16x8_t __s0, int16x8_t __s1)
{
    int16x8_t __ret;
    __asm__("sabd %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vabdq_s32(int32x4_t __s0, int32x4_t __s1)
{
    int32x4_t __ret;
    __asm__("sabd %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vabdq_s8(int8x16_t __s0, int8x16_t __s1)
{
    int8x16_t __ret;
    __asm__("sabd %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vabdq_u32(uint32x4_t __s0, uint32x4_t __s1)
{
    uint32x4_t __ret;
    __asm__("uabd %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vabdq_u8(uint8x16_t __s0, uint8x16_t __s1)
{
    uint8x16_t __ret;
    __asm__("uabd %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32_t
vabds_f32(float32_t __s0, float32_t __s1)
{
    float32_t __ret;
    __asm__("fabd %s0, %s1, %s2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32x2_t
vabs_f32(float32x2_t __s0)
{
    float32x2_t __ret;
    __asm__("fabs %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x1_t
vabs_f64(float64x1_t __s0)
{
    float64x1_t __ret;
    __asm__("fabs %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vabs_s16(int16x4_t __s0)
{
    int16x4_t __ret;
    __asm__("abs %0.4h, %1.4h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vabs_s32(int32x2_t __s0)
{
    int32x2_t __ret;
    __asm__("abs %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64x1_t
vabs_s64(int64x1_t __s0)
{
    int64x1_t __ret;
    __asm__("abs %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vabs_s8(int8x8_t __s0)
{
    int8x8_t __ret;
    __asm__("abs %0.8b, %1.8b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vabsq_f32(float32x4_t __s0)
{
    float32x4_t __ret;
    __asm__("fabs %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vabsq_f64(float64x2_t __s0)
{
    float64x2_t __ret;
    __asm__("fabs %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vabsq_s16(int16x8_t __s0)
{
    int16x8_t __ret;
    __asm__("abs %0.8h, %1.8h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vabsq_s32(int32x4_t __s0)
{
    int32x4_t __ret;
    __asm__("abs %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vabsq_s64(int64x2_t __s0)
{
    int64x2_t __ret;
    __asm__("abs %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vabsq_s8(int8x16_t __s0)
{
    int8x16_t __ret;
    __asm__("abs %0.16b, %1.16b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64_t
vaddd_s64(int64_t __s0, int64_t __s1)
{
    unsigned long long __ret;
    __asm__("add %0, %2, %1" : "=r"(__ret) : "r"(__s0), "r"(__s1));
    return (int64_t)__ret;
}

__CCC_NEON_FN uint64_t
vaddd_u64(uint64_t __s0, uint64_t __s1)
{
    unsigned long long __ret;
    __asm__("add %0, %2, %1" : "=r"(__ret) : "r"(__s0), "r"(__s1));
    return (uint64_t)__ret;
}

__CCC_NEON_FN int8x16_t
vaddhn_high_s16(int8x8_t __s0, int16x8_t __s1, int16x8_t __s2)
{
    int8x16_t __ret;
    __asm__("fmov %d0, %d1\n\taddhn2 %0.16b, %3.8h, %2.8h" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vaddhn_high_s32(int16x4_t __s0, int32x4_t __s1, int32x4_t __s2)
{
    int16x8_t __ret;
    __asm__("fmov %d0, %d1\n\taddhn2 %0.8h, %3.4s, %2.4s" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vaddhn_high_s64(int32x2_t __s0, int64x2_t __s1, int64x2_t __s2)
{
    int32x4_t __ret;
    __asm__("fmov %d0, %d1\n\taddhn2 %0.4s, %3.2d, %2.2d" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vaddhn_high_u16(uint8x8_t __s0, uint16x8_t __s1, uint16x8_t __s2)
{
    uint8x16_t __ret;
    __asm__("fmov %d0, %d1\n\taddhn2 %0.16b, %3.8h, %2.8h" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vaddhn_high_u32(uint16x4_t __s0, uint32x4_t __s1, uint32x4_t __s2)
{
    uint16x8_t __ret;
    __asm__("fmov %d0, %d1\n\taddhn2 %0.8h, %3.4s, %2.4s" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vaddhn_high_u64(uint32x2_t __s0, uint64x2_t __s1, uint64x2_t __s2)
{
    uint32x4_t __ret;
    __asm__("fmov %d0, %d1\n\taddhn2 %0.4s, %3.2d, %2.2d" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vaddhn_s16(int16x8_t __s0, int16x8_t __s1)
{
    int8x8_t __ret;
    __asm__("addhn %0.8b, %2.8h, %1.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vaddhn_s32(int32x4_t __s0, int32x4_t __s1)
{
    int16x4_t __ret;
    __asm__("addhn %0.4h, %2.4s, %1.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vaddhn_s64(int64x2_t __s0, int64x2_t __s1)
{
    int32x2_t __ret;
    __asm__("addhn %0.2s, %2.2d, %1.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vaddhn_u16(uint16x8_t __s0, uint16x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("addhn %0.8b, %2.8h, %1.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vaddhn_u32(uint32x4_t __s0, uint32x4_t __s1)
{
    uint16x4_t __ret;
    __asm__("addhn %0.4h, %2.4s, %1.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vaddhn_u64(uint64x2_t __s0, uint64x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("addhn %0.2s, %2.2d, %1.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vaddl_high_s16(int16x8_t __s0, int16x8_t __s1)
{
    int32x4_t __ret;
    __asm__("saddl2 %0.4s, %2.8h, %1.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vaddl_high_s32(int32x4_t __s0, int32x4_t __s1)
{
    int64x2_t __ret;
    __asm__("saddl2 %0.2d, %2.4s, %1.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vaddl_high_s8(int8x16_t __s0, int8x16_t __s1)
{
    int16x8_t __ret;
    __asm__("saddl2 %0.8h, %2.16b, %1.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vaddl_high_u16(uint16x8_t __s0, uint16x8_t __s1)
{
    uint32x4_t __ret;
    __asm__("uaddl2 %0.4s, %2.8h, %1.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vaddl_high_u32(uint32x4_t __s0, uint32x4_t __s1)
{
    uint64x2_t __ret;
    __asm__("uaddl2 %0.2d, %2.4s, %1.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vaddl_high_u8(uint8x16_t __s0, uint8x16_t __s1)
{
    uint16x8_t __ret;
    __asm__("uaddl2 %0.8h, %2.16b, %1.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vaddl_s16(int16x4_t __s0, int16x4_t __s1)
{
    int32x4_t __ret;
    __asm__("saddl %0.4s, %2.4h, %1.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vaddl_s32(int32x2_t __s0, int32x2_t __s1)
{
    int64x2_t __ret;
    __asm__("saddl %0.2d, %2.2s, %1.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vaddl_s8(int8x8_t __s0, int8x8_t __s1)
{
    int16x8_t __ret;
    __asm__("saddl %0.8h, %2.8b, %1.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vaddl_u16(uint16x4_t __s0, uint16x4_t __s1)
{
    uint32x4_t __ret;
    __asm__("uaddl %0.4s, %2.4h, %1.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vaddl_u32(uint32x2_t __s0, uint32x2_t __s1)
{
    uint64x2_t __ret;
    __asm__("uaddl %0.2d, %2.2s, %1.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32_t
vaddlv_s16(int16x4_t __s0)
{
    int __ret;
    __asm__("saddlv %s1, %1.4h\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : );
    return (int32_t)__ret;
}

__CCC_NEON_FN int64_t
vaddlv_s32(int32x2_t __s0)
{
    unsigned long long __ret;
    __asm__("saddlp %1.1d, %1.2s\n\tfmov %0, %d1" : "=&r"(__ret), "+&w"(__s0) : );
    return (int64_t)__ret;
}

__CCC_NEON_FN int16_t
vaddlv_s8(int8x8_t __s0)
{
    int __ret;
    unsigned long long __t0;
    __asm__("saddlv %h1, %1.8b\n\tsmov %w2, %1.h[0]\n\tsxth %w0, %w2" : "=&r"(__ret), "+&w"(__s0), "=&r"(__t0) : );
    return (int16_t)__ret;
}

__CCC_NEON_FN uint32_t
vaddlv_u16(uint16x4_t __s0)
{
    int __ret;
    __asm__("uaddlv %s1, %1.4h\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : );
    return (uint32_t)__ret;
}

__CCC_NEON_FN uint64_t
vaddlv_u32(uint32x2_t __s0)
{
    unsigned long long __ret;
    __asm__("uaddlp %1.1d, %1.2s\n\tfmov %0, %d1" : "=&r"(__ret), "+&w"(__s0) : );
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint16_t
vaddlv_u8(uint8x8_t __s0)
{
    int __ret;
    unsigned long long __t0;
    __asm__("uaddlv %h1, %1.8b\n\tfmov %w2, %s1\n\tand %w0, %w2, #0xffff" : "=&r"(__ret), "+&w"(__s0), "=&r"(__t0) : );
    return (uint16_t)__ret;
}

__CCC_NEON_FN int32_t
vaddlvq_s16(int16x8_t __s0)
{
    int __ret;
    __asm__("saddlv %s1, %1.8h\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : );
    return (int32_t)__ret;
}

__CCC_NEON_FN int64_t
vaddlvq_s32(int32x4_t __s0)
{
    unsigned long long __ret;
    __asm__("saddlv %d1, %1.4s\n\tfmov %0, %d1" : "=&r"(__ret), "+&w"(__s0) : );
    return (int64_t)__ret;
}

__CCC_NEON_FN int16_t
vaddlvq_s8(int8x16_t __s0)
{
    int __ret;
    unsigned long long __t0;
    __asm__("saddlv %h1, %1.16b\n\tsmov %w2, %1.h[0]\n\tsxth %w0, %w2" : "=&r"(__ret), "+&w"(__s0), "=&r"(__t0) : );
    return (int16_t)__ret;
}

__CCC_NEON_FN uint32_t
vaddlvq_u16(uint16x8_t __s0)
{
    int __ret;
    __asm__("uaddlv %s1, %1.8h\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : );
    return (uint32_t)__ret;
}

__CCC_NEON_FN uint64_t
vaddlvq_u32(uint32x4_t __s0)
{
    unsigned long long __ret;
    __asm__("uaddlv %d1, %1.4s\n\tfmov %0, %d1" : "=&r"(__ret), "+&w"(__s0) : );
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint16_t
vaddlvq_u8(uint8x16_t __s0)
{
    int __ret;
    unsigned long long __t0;
    __asm__("uaddlv %h1, %1.16b\n\tfmov %w2, %s1\n\tand %w0, %w2, #0xffff" : "=&r"(__ret), "+&w"(__s0), "=&r"(__t0) : );
    return (uint16_t)__ret;
}

__CCC_NEON_FN float32_t
vaddv_f32(float32x2_t __s0)
{
    float32_t __ret;
    __asm__("faddp %s0, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int16_t
vaddv_s16(int16x4_t __s0)
{
    int __ret;
    __asm__("addv %h1, %1.4h\n\tsmov %w0, %1.h[0]" : "=&r"(__ret), "+&w"(__s0) : );
    return (int16_t)__ret;
}

__CCC_NEON_FN int32_t
vaddv_s32(int32x2_t __s0)
{
    int __ret;
    __asm__("addp %1.2s, %1.2s, %1.2s\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : );
    return (int32_t)__ret;
}

__CCC_NEON_FN int8_t
vaddv_s8(int8x8_t __s0)
{
    int __ret;
    __asm__("addv %b1, %1.8b\n\tsmov %w0, %1.b[0]" : "=&r"(__ret), "+&w"(__s0) : );
    return (int8_t)__ret;
}

__CCC_NEON_FN uint16_t
vaddv_u16(uint16x4_t __s0)
{
    int __ret;
    __asm__("addv %h1, %1.4h\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : );
    return (uint16_t)__ret;
}

__CCC_NEON_FN uint32_t
vaddv_u32(uint32x2_t __s0)
{
    int __ret;
    __asm__("addp %1.2s, %1.2s, %1.2s\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : );
    return (uint32_t)__ret;
}

__CCC_NEON_FN uint8_t
vaddv_u8(uint8x8_t __s0)
{
    int __ret;
    __asm__("addv %b1, %1.8b\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : );
    return (uint8_t)__ret;
}

__CCC_NEON_FN float32_t
vaddvq_f32(float32x4_t __s0)
{
    float32_t __ret;
    __asm__("faddp %0.4s, %1.4s, %1.4s\n\tfaddp %s0, %0.2s" : "=&w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64_t
vaddvq_f64(float64x2_t __s0)
{
    float64_t __ret;
    __asm__("faddp %d0, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int16_t
vaddvq_s16(int16x8_t __s0)
{
    int __ret;
    __asm__("addv %h1, %1.8h\n\tsmov %w0, %1.h[0]" : "=&r"(__ret), "+&w"(__s0) : );
    return (int16_t)__ret;
}

__CCC_NEON_FN int32_t
vaddvq_s32(int32x4_t __s0)
{
    int __ret;
    __asm__("addv %s1, %1.4s\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : );
    return (int32_t)__ret;
}

__CCC_NEON_FN int64_t
vaddvq_s64(int64x2_t __s0)
{
    unsigned long long __ret;
    __asm__("addp %d1, %1.2d\n\tfmov %0, %d1" : "=&r"(__ret), "+&w"(__s0) : );
    return (int64_t)__ret;
}

__CCC_NEON_FN int8_t
vaddvq_s8(int8x16_t __s0)
{
    int __ret;
    __asm__("addv %b1, %1.16b\n\tsmov %w0, %1.b[0]" : "=&r"(__ret), "+&w"(__s0) : );
    return (int8_t)__ret;
}

__CCC_NEON_FN uint16_t
vaddvq_u16(uint16x8_t __s0)
{
    int __ret;
    __asm__("addv %h1, %1.8h\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : );
    return (uint16_t)__ret;
}

__CCC_NEON_FN uint32_t
vaddvq_u32(uint32x4_t __s0)
{
    int __ret;
    __asm__("addv %s1, %1.4s\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : );
    return (uint32_t)__ret;
}

__CCC_NEON_FN uint64_t
vaddvq_u64(uint64x2_t __s0)
{
    unsigned long long __ret;
    __asm__("addp %d1, %1.2d\n\tfmov %0, %d1" : "=&r"(__ret), "+&w"(__s0) : );
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint8_t
vaddvq_u8(uint8x16_t __s0)
{
    int __ret;
    __asm__("addv %b1, %1.16b\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : );
    return (uint8_t)__ret;
}

__CCC_NEON_FN int32x4_t
vaddw_high_s16(int32x4_t __s0, int16x8_t __s1)
{
    int32x4_t __ret;
    __asm__("saddw2 %0.4s, %1.4s, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vaddw_high_s32(int64x2_t __s0, int32x4_t __s1)
{
    int64x2_t __ret;
    __asm__("saddw2 %0.2d, %1.2d, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vaddw_high_s8(int16x8_t __s0, int8x16_t __s1)
{
    int16x8_t __ret;
    __asm__("saddw2 %0.8h, %1.8h, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vaddw_high_u16(uint32x4_t __s0, uint16x8_t __s1)
{
    uint32x4_t __ret;
    __asm__("uaddw2 %0.4s, %1.4s, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vaddw_high_u32(uint64x2_t __s0, uint32x4_t __s1)
{
    uint64x2_t __ret;
    __asm__("uaddw2 %0.2d, %1.2d, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vaddw_high_u8(uint16x8_t __s0, uint8x16_t __s1)
{
    uint16x8_t __ret;
    __asm__("uaddw2 %0.8h, %1.8h, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vaddw_s16(int32x4_t __s0, int16x4_t __s1)
{
    int32x4_t __ret;
    __asm__("saddw %0.4s, %1.4s, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vaddw_s32(int64x2_t __s0, int32x2_t __s1)
{
    int64x2_t __ret;
    __asm__("saddw %0.2d, %1.2d, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vaddw_s8(int16x8_t __s0, int8x8_t __s1)
{
    int16x8_t __ret;
    __asm__("saddw %0.8h, %1.8h, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vaddw_u16(uint32x4_t __s0, uint16x4_t __s1)
{
    uint32x4_t __ret;
    __asm__("uaddw %0.4s, %1.4s, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vaddw_u32(uint64x2_t __s0, uint32x2_t __s1)
{
    uint64x2_t __ret;
    __asm__("uaddw %0.2d, %1.2d, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vaddw_u8(uint16x8_t __s0, uint8x8_t __s1)
{
    uint16x8_t __ret;
    __asm__("uaddw %0.8h, %1.8h, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly16x4_t
vbsl_p16(uint16x4_t __s0, poly16x4_t __s1, poly16x4_t __s2)
{
    poly16x4_t __ret;
    __asm__("mov %0.8b, %1.8b\n\tbsl %0.8b, %2.8b, %3.8b" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vbsl_p8(uint8x8_t __s0, poly8x8_t __s1, poly8x8_t __s2)
{
    poly8x8_t __ret;
    __asm__("mov %0.8b, %1.8b\n\tbsl %0.8b, %2.8b, %3.8b" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN poly16x8_t
vbslq_p16(uint16x8_t __s0, poly16x8_t __s1, poly16x8_t __s2)
{
    poly16x8_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tbsl %0.16b, %2.16b, %3.16b" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN poly8x16_t
vbslq_p8(uint8x16_t __s0, poly8x16_t __s1, poly8x16_t __s2)
{
    poly8x16_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tbsl %0.16b, %2.16b, %3.16b" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vcage_f32(float32x2_t __s0, float32x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("facge %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vcage_f64(float64x1_t __s0, float64x1_t __s1)
{
    uint64x1_t __ret;
    __asm__("facge %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64_t
vcaged_f64(float64_t __s0, float64_t __s1)
{
    unsigned long long __ret;
    __asm__("facge %d1, %d1, %d2\n\tfmov %0, %d1" : "=&r"(__ret), "+&w"(__s0) : "w"(__s1));
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint32x4_t
vcageq_f32(float32x4_t __s0, float32x4_t __s1)
{
    uint32x4_t __ret;
    __asm__("facge %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vcageq_f64(float64x2_t __s0, float64x2_t __s1)
{
    uint64x2_t __ret;
    __asm__("facge %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32_t
vcages_f32(float32_t __s0, float32_t __s1)
{
    int __ret;
    __asm__("facge %s1, %s1, %s2\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : "w"(__s1));
    return (uint32_t)__ret;
}

__CCC_NEON_FN uint32x2_t
vcagt_f32(float32x2_t __s0, float32x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("facgt %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vcagt_f64(float64x1_t __s0, float64x1_t __s1)
{
    uint64x1_t __ret;
    __asm__("facgt %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64_t
vcagtd_f64(float64_t __s0, float64_t __s1)
{
    unsigned long long __ret;
    __asm__("facgt %d1, %d1, %d2\n\tfmov %0, %d1" : "=&r"(__ret), "+&w"(__s0) : "w"(__s1));
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint32x4_t
vcagtq_f32(float32x4_t __s0, float32x4_t __s1)
{
    uint32x4_t __ret;
    __asm__("facgt %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vcagtq_f64(float64x2_t __s0, float64x2_t __s1)
{
    uint64x2_t __ret;
    __asm__("facgt %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32_t
vcagts_f32(float32_t __s0, float32_t __s1)
{
    int __ret;
    __asm__("facgt %s1, %s1, %s2\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : "w"(__s1));
    return (uint32_t)__ret;
}

__CCC_NEON_FN uint32x2_t
vcale_f32(float32x2_t __s0, float32x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("facge %0.2s, %2.2s, %1.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vcale_f64(float64x1_t __s0, float64x1_t __s1)
{
    uint64x1_t __ret;
    __asm__("facge %d0, %d2, %d1" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64_t
vcaled_f64(float64_t __s0, float64_t __s1)
{
    unsigned long long __ret;
    __asm__("facge %d1, %d2, %d1\n\tfmov %0, %d1" : "=&r"(__ret), "+&w"(__s0) : "w"(__s1));
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint32x4_t
vcaleq_f32(float32x4_t __s0, float32x4_t __s1)
{
    uint32x4_t __ret;
    __asm__("facge %0.4s, %2.4s, %1.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vcaleq_f64(float64x2_t __s0, float64x2_t __s1)
{
    uint64x2_t __ret;
    __asm__("facge %0.2d, %2.2d, %1.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32_t
vcales_f32(float32_t __s0, float32_t __s1)
{
    int __ret;
    __asm__("facge %s1, %s2, %s1\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : "w"(__s1));
    return (uint32_t)__ret;
}

__CCC_NEON_FN uint32x2_t
vcalt_f32(float32x2_t __s0, float32x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("facgt %0.2s, %2.2s, %1.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vcalt_f64(float64x1_t __s0, float64x1_t __s1)
{
    uint64x1_t __ret;
    __asm__("facgt %d0, %d2, %d1" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64_t
vcaltd_f64(float64_t __s0, float64_t __s1)
{
    unsigned long long __ret;
    __asm__("facgt %d1, %d2, %d1\n\tfmov %0, %d1" : "=&r"(__ret), "+&w"(__s0) : "w"(__s1));
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint32x4_t
vcaltq_f32(float32x4_t __s0, float32x4_t __s1)
{
    uint32x4_t __ret;
    __asm__("facgt %0.4s, %2.4s, %1.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vcaltq_f64(float64x2_t __s0, float64x2_t __s1)
{
    uint64x2_t __ret;
    __asm__("facgt %0.2d, %2.2d, %1.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32_t
vcalts_f32(float32_t __s0, float32_t __s1)
{
    int __ret;
    __asm__("facgt %s1, %s2, %s1\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : "w"(__s1));
    return (uint32_t)__ret;
}

__CCC_NEON_FN uint8x8_t
vceq_p8(poly8x8_t __s0, poly8x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("cmeq %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64_t
vceqd_f64(float64_t __s0, float64_t __s1)
{
    unsigned long long __ret;
    __asm__("fcmp %d1, %d2\n\tcsetm %0, eq" : "=&r"(__ret), "+&w"(__s0) : "w"(__s1) : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint64_t
vceqd_s64(int64_t __s0, int64_t __s1)
{
    unsigned long long __ret;
    __asm__("cmp %1, %2\n\tcsetm %0, eq" : "=&r"(__ret), "+&r"(__s0) : "r"(__s1) : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint64_t
vceqd_u64(uint64_t __s0, uint64_t __s1)
{
    unsigned long long __ret;
    __asm__("cmp %1, %2\n\tcsetm %0, eq" : "=&r"(__ret), "+&r"(__s0) : "r"(__s1) : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint8x16_t
vceqq_p8(poly8x16_t __s0, poly8x16_t __s1)
{
    uint8x16_t __ret;
    __asm__("cmeq %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32_t
vceqs_f32(float32_t __s0, float32_t __s1)
{
    int __ret;
    __asm__("fcmp %s1, %s2\n\tcsetm %w0, eq" : "=&r"(__ret), "+&w"(__s0) : "w"(__s1) : "cc");
    return (uint32_t)__ret;
}

__CCC_NEON_FN uint32x2_t
vceqz_f32(float32x2_t __s0)
{
    uint32x2_t __ret;
    __asm__("fcmeq %0.2s, %1.2s, #0.0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vceqz_f64(float64x1_t __s0)
{
    uint64x1_t __ret;
    __asm__("fcmeq %d0, %d1, #0.0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vceqz_p8(poly8x8_t __s0)
{
    uint8x8_t __ret;
    __asm__("cmeq %0.8b, %1.8b, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vceqz_s16(int16x4_t __s0)
{
    uint16x4_t __ret;
    __asm__("cmeq %0.4h, %1.4h, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vceqz_s32(int32x2_t __s0)
{
    uint32x2_t __ret;
    __asm__("cmeq %0.2s, %1.2s, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vceqz_s64(int64x1_t __s0)
{
    uint64x1_t __ret;
    __asm__("cmeq %d0, %d1, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vceqz_s8(int8x8_t __s0)
{
    uint8x8_t __ret;
    __asm__("cmeq %0.8b, %1.8b, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vceqz_u16(uint16x4_t __s0)
{
    uint16x4_t __ret;
    __asm__("cmeq %0.4h, %1.4h, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vceqz_u32(uint32x2_t __s0)
{
    uint32x2_t __ret;
    __asm__("cmeq %0.2s, %1.2s, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vceqz_u64(uint64x1_t __s0)
{
    uint64x1_t __ret;
    __asm__("cmeq %d0, %d1, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vceqz_u8(uint8x8_t __s0)
{
    uint8x8_t __ret;
    __asm__("cmeq %0.8b, %1.8b, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64_t
vceqzd_f64(float64_t __s0)
{
    unsigned long long __ret;
    __asm__("fcmp %d1, #0.0\n\tcsetm %0, eq" : "=&r"(__ret), "+&w"(__s0) :  : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint64_t
vceqzd_s64(int64_t __s0)
{
    unsigned long long __ret;
    __asm__("cmp %1, #0\n\tcsetm %0, eq" : "=&r"(__ret), "+&r"(__s0) :  : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint64_t
vceqzd_u64(uint64_t __s0)
{
    unsigned long long __ret;
    __asm__("cmp %1, #0\n\tcsetm %0, eq" : "=&r"(__ret), "+&r"(__s0) :  : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint32x4_t
vceqzq_f32(float32x4_t __s0)
{
    uint32x4_t __ret;
    __asm__("fcmeq %0.4s, %1.4s, #0.0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vceqzq_f64(float64x2_t __s0)
{
    uint64x2_t __ret;
    __asm__("fcmeq %0.2d, %1.2d, #0.0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vceqzq_p8(poly8x16_t __s0)
{
    uint8x16_t __ret;
    __asm__("cmeq %0.16b, %1.16b, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vceqzq_s16(int16x8_t __s0)
{
    uint16x8_t __ret;
    __asm__("cmeq %0.8h, %1.8h, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vceqzq_s32(int32x4_t __s0)
{
    uint32x4_t __ret;
    __asm__("cmeq %0.4s, %1.4s, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vceqzq_s64(int64x2_t __s0)
{
    uint64x2_t __ret;
    __asm__("cmeq %0.2d, %1.2d, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vceqzq_s8(int8x16_t __s0)
{
    uint8x16_t __ret;
    __asm__("cmeq %0.16b, %1.16b, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vceqzq_u16(uint16x8_t __s0)
{
    uint16x8_t __ret;
    __asm__("cmeq %0.8h, %1.8h, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vceqzq_u32(uint32x4_t __s0)
{
    uint32x4_t __ret;
    __asm__("cmeq %0.4s, %1.4s, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vceqzq_u64(uint64x2_t __s0)
{
    uint64x2_t __ret;
    __asm__("cmeq %0.2d, %1.2d, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vceqzq_u8(uint8x16_t __s0)
{
    uint8x16_t __ret;
    __asm__("cmeq %0.16b, %1.16b, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32_t
vceqzs_f32(float32_t __s0)
{
    int __ret;
    __asm__("fcmp %s1, #0.0\n\tcsetm %w0, eq" : "=&r"(__ret), "+&w"(__s0) :  : "cc");
    return (uint32_t)__ret;
}

__CCC_NEON_FN uint64_t
vcged_f64(float64_t __s0, float64_t __s1)
{
    unsigned long long __ret;
    __asm__("fcmp %d1, %d2\n\tcsetm %0, ge" : "=&r"(__ret), "+&w"(__s0) : "w"(__s1) : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint64_t
vcged_s64(int64_t __s0, int64_t __s1)
{
    unsigned long long __ret;
    __asm__("cmp %1, %2\n\tcsetm %0, ge" : "=&r"(__ret), "+&r"(__s0) : "r"(__s1) : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint64_t
vcged_u64(uint64_t __s0, uint64_t __s1)
{
    unsigned long long __ret;
    __asm__("cmp %1, %2\n\tcsetm %0, hs" : "=&r"(__ret), "+&r"(__s0) : "r"(__s1) : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint32_t
vcges_f32(float32_t __s0, float32_t __s1)
{
    int __ret;
    __asm__("fcmp %s1, %s2\n\tcsetm %w0, ge" : "=&r"(__ret), "+&w"(__s0) : "w"(__s1) : "cc");
    return (uint32_t)__ret;
}

__CCC_NEON_FN uint32x2_t
vcgez_f32(float32x2_t __s0)
{
    uint32x2_t __ret;
    __asm__("fcmge %0.2s, %1.2s, #0.0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vcgez_f64(float64x1_t __s0)
{
    uint64x1_t __ret;
    __asm__("fcmge %d0, %d1, #0.0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vcgez_s16(int16x4_t __s0)
{
    uint16x4_t __ret;
    __asm__("movi %0.2d, #0xffffffffffffffff\n\tcmgt %0.4h, %1.4h, %0.4h" : "=&w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vcgez_s32(int32x2_t __s0)
{
    uint32x2_t __ret;
    __asm__("movi %0.2d, #0xffffffffffffffff\n\tcmgt %0.2s, %1.2s, %0.2s" : "=&w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vcgez_s64(int64x1_t __s0)
{
    uint64x1_t __ret;
    __asm__("movi %0.2d, #0xffffffffffffffff\n\tcmgt %d0, %d1, %d0" : "=&w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vcgez_s8(int8x8_t __s0)
{
    uint8x8_t __ret;
    __asm__("movi %0.2d, #0xffffffffffffffff\n\tcmgt %0.8b, %1.8b, %0.8b" : "=&w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64_t
vcgezd_f64(float64_t __s0)
{
    unsigned long long __ret;
    __asm__("fcmp %d1, #0.0\n\tcsetm %0, ge" : "=&r"(__ret), "+&w"(__s0) :  : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint64_t
vcgezd_s64(int64_t __s0)
{
    unsigned long long __ret;
    unsigned long long __t0;
    __asm__("mvn %1, %2\n\tasr %0, %1, #63" : "=&r"(__ret), "=&r"(__t0) : "r"(__s0));
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint32x4_t
vcgezq_f32(float32x4_t __s0)
{
    uint32x4_t __ret;
    __asm__("fcmge %0.4s, %1.4s, #0.0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vcgezq_f64(float64x2_t __s0)
{
    uint64x2_t __ret;
    __asm__("fcmge %0.2d, %1.2d, #0.0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vcgezq_s16(int16x8_t __s0)
{
    uint16x8_t __ret;
    __asm__("movi %0.2d, #0xffffffffffffffff\n\tcmgt %0.8h, %1.8h, %0.8h" : "=&w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vcgezq_s32(int32x4_t __s0)
{
    uint32x4_t __ret;
    __asm__("movi %0.2d, #0xffffffffffffffff\n\tcmgt %0.4s, %1.4s, %0.4s" : "=&w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vcgezq_s64(int64x2_t __s0)
{
    uint64x2_t __ret;
    __asm__("movi %0.2d, #0xffffffffffffffff\n\tcmgt %0.2d, %1.2d, %0.2d" : "=&w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vcgezq_s8(int8x16_t __s0)
{
    uint8x16_t __ret;
    __asm__("movi %0.2d, #0xffffffffffffffff\n\tcmgt %0.16b, %1.16b, %0.16b" : "=&w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32_t
vcgezs_f32(float32_t __s0)
{
    int __ret;
    __asm__("fcmp %s1, #0.0\n\tcsetm %w0, ge" : "=&r"(__ret), "+&w"(__s0) :  : "cc");
    return (uint32_t)__ret;
}

__CCC_NEON_FN uint64_t
vcgtd_f64(float64_t __s0, float64_t __s1)
{
    unsigned long long __ret;
    __asm__("fcmp %d1, %d2\n\tcsetm %0, gt" : "=&r"(__ret), "+&w"(__s0) : "w"(__s1) : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint64_t
vcgtd_s64(int64_t __s0, int64_t __s1)
{
    unsigned long long __ret;
    __asm__("cmp %1, %2\n\tcsetm %0, gt" : "=&r"(__ret), "+&r"(__s0) : "r"(__s1) : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint64_t
vcgtd_u64(uint64_t __s0, uint64_t __s1)
{
    unsigned long long __ret;
    __asm__("cmp %1, %2\n\tcsetm %0, hi" : "=&r"(__ret), "+&r"(__s0) : "r"(__s1) : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint32_t
vcgts_f32(float32_t __s0, float32_t __s1)
{
    int __ret;
    __asm__("fcmp %s1, %s2\n\tcsetm %w0, gt" : "=&r"(__ret), "+&w"(__s0) : "w"(__s1) : "cc");
    return (uint32_t)__ret;
}

__CCC_NEON_FN uint32x2_t
vcgtz_f32(float32x2_t __s0)
{
    uint32x2_t __ret;
    __asm__("fcmgt %0.2s, %1.2s, #0.0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vcgtz_f64(float64x1_t __s0)
{
    uint64x1_t __ret;
    __asm__("fcmgt %d0, %d1, #0.0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vcgtz_s16(int16x4_t __s0)
{
    uint16x4_t __ret;
    __asm__("cmgt %0.4h, %1.4h, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vcgtz_s32(int32x2_t __s0)
{
    uint32x2_t __ret;
    __asm__("cmgt %0.2s, %1.2s, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vcgtz_s64(int64x1_t __s0)
{
    uint64x1_t __ret;
    __asm__("cmgt %d0, %d1, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vcgtz_s8(int8x8_t __s0)
{
    uint8x8_t __ret;
    __asm__("cmgt %0.8b, %1.8b, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64_t
vcgtzd_f64(float64_t __s0)
{
    unsigned long long __ret;
    __asm__("fcmp %d1, #0.0\n\tcsetm %0, gt" : "=&r"(__ret), "+&w"(__s0) :  : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint64_t
vcgtzd_s64(int64_t __s0)
{
    unsigned long long __ret;
    __asm__("cmp %1, #0\n\tcsetm %0, gt" : "=&r"(__ret), "+&r"(__s0) :  : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint32x4_t
vcgtzq_f32(float32x4_t __s0)
{
    uint32x4_t __ret;
    __asm__("fcmgt %0.4s, %1.4s, #0.0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vcgtzq_f64(float64x2_t __s0)
{
    uint64x2_t __ret;
    __asm__("fcmgt %0.2d, %1.2d, #0.0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vcgtzq_s64(int64x2_t __s0)
{
    uint64x2_t __ret;
    __asm__("cmgt %0.2d, %1.2d, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vcgtzq_s8(int8x16_t __s0)
{
    uint8x16_t __ret;
    __asm__("cmgt %0.16b, %1.16b, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32_t
vcgtzs_f32(float32_t __s0)
{
    int __ret;
    __asm__("fcmp %s1, #0.0\n\tcsetm %w0, gt" : "=&r"(__ret), "+&w"(__s0) :  : "cc");
    return (uint32_t)__ret;
}

__CCC_NEON_FN uint64_t
vcled_f64(float64_t __s0, float64_t __s1)
{
    unsigned long long __ret;
    __asm__("fcmp %d1, %d2\n\tcsetm %0, ls" : "=&r"(__ret), "+&w"(__s0) : "w"(__s1) : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint64_t
vcled_s64(int64_t __s0, int64_t __s1)
{
    unsigned long long __ret;
    __asm__("cmp %1, %2\n\tcsetm %0, le" : "=&r"(__ret), "+&r"(__s0) : "r"(__s1) : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint64_t
vcled_u64(uint64_t __s0, uint64_t __s1)
{
    unsigned long long __ret;
    __asm__("cmp %1, %2\n\tcsetm %0, ls" : "=&r"(__ret), "+&r"(__s0) : "r"(__s1) : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint32_t
vcles_f32(float32_t __s0, float32_t __s1)
{
    int __ret;
    __asm__("fcmp %s1, %s2\n\tcsetm %w0, ls" : "=&r"(__ret), "+&w"(__s0) : "w"(__s1) : "cc");
    return (uint32_t)__ret;
}

__CCC_NEON_FN uint32x2_t
vclez_f32(float32x2_t __s0)
{
    uint32x2_t __ret;
    __asm__("fcmle %0.2s, %1.2s, #0.0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vclez_f64(float64x1_t __s0)
{
    uint64x1_t __ret;
    __asm__("fcmle %d0, %d1, #0.0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vclez_s16(int16x4_t __s0)
{
    uint16x4_t __ret;
    __asm__("movi %0.4h, #1\n\tcmgt %0.4h, %0.4h, %1.4h" : "=&w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vclez_s32(int32x2_t __s0)
{
    uint32x2_t __ret;
    __asm__("movi %0.2s, #1\n\tcmgt %0.2s, %0.2s, %1.2s" : "=&w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vclez_s64(int64x1_t __s0)
{
    uint64x1_t __ret;
    unsigned long long __t0;
    __asm__("mov %w1, #1\n\tfmov %d0, %1\n\tcmgt %d0, %d0, %d2" : "=&w"(__ret), "=&r"(__t0) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vclez_s8(int8x8_t __s0)
{
    uint8x8_t __ret;
    __asm__("movi %0.8b, #1\n\tcmgt %0.8b, %0.8b, %1.8b" : "=&w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64_t
vclezd_f64(float64_t __s0)
{
    unsigned long long __ret;
    __asm__("fcmp %d1, #0.0\n\tcsetm %0, ls" : "=&r"(__ret), "+&w"(__s0) :  : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint64_t
vclezd_s64(int64_t __s0)
{
    unsigned long long __ret;
    __asm__("cmp %1, #1\n\tcsetm %0, lt" : "=&r"(__ret), "+&r"(__s0) :  : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint32x4_t
vclezq_f32(float32x4_t __s0)
{
    uint32x4_t __ret;
    __asm__("fcmle %0.4s, %1.4s, #0.0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vclezq_f64(float64x2_t __s0)
{
    uint64x2_t __ret;
    __asm__("fcmle %0.2d, %1.2d, #0.0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vclezq_s16(int16x8_t __s0)
{
    uint16x8_t __ret;
    __asm__("movi %0.8h, #1\n\tcmgt %0.8h, %0.8h, %1.8h" : "=&w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vclezq_s32(int32x4_t __s0)
{
    uint32x4_t __ret;
    __asm__("movi %0.4s, #1\n\tcmgt %0.4s, %0.4s, %1.4s" : "=&w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vclezq_s64(int64x2_t __s0)
{
    uint64x2_t __ret;
    unsigned long long __t0;
    __asm__("mov %w1, #1\n\tdup %0.2d, %1\n\tcmgt %0.2d, %0.2d, %2.2d" : "=&w"(__ret), "=&r"(__t0) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vclezq_s8(int8x16_t __s0)
{
    uint8x16_t __ret;
    __asm__("movi %0.16b, #1\n\tcmgt %0.16b, %0.16b, %1.16b" : "=&w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32_t
vclezs_f32(float32_t __s0)
{
    int __ret;
    __asm__("fcmp %s1, #0.0\n\tcsetm %w0, ls" : "=&r"(__ret), "+&w"(__s0) :  : "cc");
    return (uint32_t)__ret;
}

__CCC_NEON_FN int16x4_t
vcls_s16(int16x4_t __s0)
{
    int16x4_t __ret;
    __asm__("cls %0.4h, %1.4h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vcls_s32(int32x2_t __s0)
{
    int32x2_t __ret;
    __asm__("cls %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vcls_s8(int8x8_t __s0)
{
    int8x8_t __ret;
    __asm__("cls %0.8b, %1.8b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vclsq_s16(int16x8_t __s0)
{
    int16x8_t __ret;
    __asm__("cls %0.8h, %1.8h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vclsq_s32(int32x4_t __s0)
{
    int32x4_t __ret;
    __asm__("cls %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vclsq_s8(int8x16_t __s0)
{
    int8x16_t __ret;
    __asm__("cls %0.16b, %1.16b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64_t
vcltd_f64(float64_t __s0, float64_t __s1)
{
    unsigned long long __ret;
    __asm__("fcmp %d1, %d2\n\tcsetm %0, mi" : "=&r"(__ret), "+&w"(__s0) : "w"(__s1) : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint64_t
vcltd_s64(int64_t __s0, int64_t __s1)
{
    unsigned long long __ret;
    __asm__("cmp %1, %2\n\tcsetm %0, lt" : "=&r"(__ret), "+&r"(__s0) : "r"(__s1) : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint64_t
vcltd_u64(uint64_t __s0, uint64_t __s1)
{
    unsigned long long __ret;
    __asm__("cmp %1, %2\n\tcsetm %0, lo" : "=&r"(__ret), "+&r"(__s0) : "r"(__s1) : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint32_t
vclts_f32(float32_t __s0, float32_t __s1)
{
    int __ret;
    __asm__("fcmp %s1, %s2\n\tcsetm %w0, mi" : "=&r"(__ret), "+&w"(__s0) : "w"(__s1) : "cc");
    return (uint32_t)__ret;
}

__CCC_NEON_FN uint32x2_t
vcltz_f32(float32x2_t __s0)
{
    uint32x2_t __ret;
    __asm__("fcmlt %0.2s, %1.2s, #0.0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vcltz_f64(float64x1_t __s0)
{
    uint64x1_t __ret;
    __asm__("fcmlt %d0, %d1, #0.0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vcltz_s16(int16x4_t __s0)
{
    uint16x4_t __ret;
    __asm__("cmlt %0.4h, %1.4h, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vcltz_s32(int32x2_t __s0)
{
    uint32x2_t __ret;
    __asm__("cmlt %0.2s, %1.2s, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vcltz_s64(int64x1_t __s0)
{
    uint64x1_t __ret;
    __asm__("cmlt %d0, %d1, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vcltz_s8(int8x8_t __s0)
{
    uint8x8_t __ret;
    __asm__("cmlt %0.8b, %1.8b, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64_t
vcltzd_f64(float64_t __s0)
{
    unsigned long long __ret;
    __asm__("fcmp %d1, #0.0\n\tcsetm %0, mi" : "=&r"(__ret), "+&w"(__s0) :  : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint64_t
vcltzd_s64(int64_t __s0)
{
    unsigned long long __ret;
    __asm__("asr %0, %1, #63" : "=r"(__ret) : "r"(__s0));
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint32x4_t
vcltzq_f32(float32x4_t __s0)
{
    uint32x4_t __ret;
    __asm__("fcmlt %0.4s, %1.4s, #0.0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vcltzq_f64(float64x2_t __s0)
{
    uint64x2_t __ret;
    __asm__("fcmlt %0.2d, %1.2d, #0.0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vcltzq_s32(int32x4_t __s0)
{
    uint32x4_t __ret;
    __asm__("cmlt %0.4s, %1.4s, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vcltzq_s64(int64x2_t __s0)
{
    uint64x2_t __ret;
    __asm__("cmlt %0.2d, %1.2d, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vcltzq_s8(int8x16_t __s0)
{
    uint8x16_t __ret;
    __asm__("cmlt %0.16b, %1.16b, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32_t
vcltzs_f32(float32_t __s0)
{
    int __ret;
    __asm__("fcmp %s1, #0.0\n\tcsetm %w0, mi" : "=&r"(__ret), "+&w"(__s0) :  : "cc");
    return (uint32_t)__ret;
}

__CCC_NEON_FN int16x4_t
vclz_s16(int16x4_t __s0)
{
    int16x4_t __ret;
    __asm__("clz %0.4h, %1.4h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vclz_s32(int32x2_t __s0)
{
    int32x2_t __ret;
    __asm__("clz %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vclz_s8(int8x8_t __s0)
{
    int8x8_t __ret;
    __asm__("clz %0.8b, %1.8b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vclz_u16(uint16x4_t __s0)
{
    uint16x4_t __ret;
    __asm__("clz %0.4h, %1.4h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vclz_u32(uint32x2_t __s0)
{
    uint32x2_t __ret;
    __asm__("clz %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vclz_u8(uint8x8_t __s0)
{
    uint8x8_t __ret;
    __asm__("clz %0.8b, %1.8b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vclzq_s16(int16x8_t __s0)
{
    int16x8_t __ret;
    __asm__("clz %0.8h, %1.8h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vclzq_s32(int32x4_t __s0)
{
    int32x4_t __ret;
    __asm__("clz %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vclzq_s8(int8x16_t __s0)
{
    int8x16_t __ret;
    __asm__("clz %0.16b, %1.16b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vclzq_u16(uint16x8_t __s0)
{
    uint16x8_t __ret;
    __asm__("clz %0.8h, %1.8h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vclzq_u32(uint32x4_t __s0)
{
    uint32x4_t __ret;
    __asm__("clz %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vclzq_u8(uint8x16_t __s0)
{
    uint8x16_t __ret;
    __asm__("clz %0.16b, %1.16b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vcnt_p8(poly8x8_t __s0)
{
    poly8x8_t __ret;
    __asm__("cnt %0.8b, %1.8b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vcnt_s8(int8x8_t __s0)
{
    int8x8_t __ret;
    __asm__("cnt %0.8b, %1.8b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vcnt_u8(uint8x8_t __s0)
{
    uint8x8_t __ret;
    __asm__("cnt %0.8b, %1.8b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN poly8x16_t
vcntq_p8(poly8x16_t __s0)
{
    poly8x16_t __ret;
    __asm__("cnt %0.16b, %1.16b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vcntq_s8(int8x16_t __s0)
{
    int8x16_t __ret;
    __asm__("cnt %0.16b, %1.16b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vcombine_f64(float64x1_t __s0, float64x1_t __s1)
{
    float64x2_t __ret;
    __asm__("fmov %d0, %d1\n\tmov %0.d[1], %2.d[0]" : "=&w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly16x8_t
vcombine_p16(poly16x4_t __s0, poly16x4_t __s1)
{
    poly16x8_t __ret;
    __asm__("fmov %d0, %d1\n\tmov %0.d[1], %2.d[0]" : "=&w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly64x2_t
vcombine_p64(poly64x1_t __s0, poly64x1_t __s1)
{
    poly64x2_t __ret;
    __asm__("fmov %d0, %d1\n\tmov %0.d[1], %2.d[0]" : "=&w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly8x16_t
vcombine_p8(poly8x8_t __s0, poly8x8_t __s1)
{
    poly8x16_t __ret;
    __asm__("fmov %d0, %d1\n\tmov %0.d[1], %2.d[0]" : "=&w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vcombine_s16(int16x4_t __s0, int16x4_t __s1)
{
    int16x8_t __ret;
    __asm__("fmov %d0, %d1\n\tmov %0.d[1], %2.d[0]" : "=&w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vcombine_s32(int32x2_t __s0, int32x2_t __s1)
{
    int32x4_t __ret;
    __asm__("fmov %d0, %d1\n\tmov %0.d[1], %2.d[0]" : "=&w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vcombine_s64(int64x1_t __s0, int64x1_t __s1)
{
    int64x2_t __ret;
    __asm__("fmov %d0, %d1\n\tmov %0.d[1], %2.d[0]" : "=&w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

#define vcopy_lane_f32(__p0, __p1, __p2, __p3) __extension__ ({ \
    float32x2_t __s0 = (__p0); \
    float32x2_t __s2 = (__p2); \
    __asm__("mov %0.s[%c2], %1.s[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopy_lane_f64(__p0, __p1, __p2, __p3) __extension__ ({ \
    float64x1_t __s0 = (__p0); \
    float64x1_t __s2 = (__p2); \
    __asm__("mov %0.d[%c2], %1.d[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopy_lane_p16(__p0, __p1, __p2, __p3) __extension__ ({ \
    poly16x4_t __s0 = (__p0); \
    poly16x4_t __s2 = (__p2); \
    __asm__("mov %0.h[%c2], %1.h[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopy_lane_p64(__p0, __p1, __p2, __p3) __extension__ ({ \
    poly64x1_t __s0 = (__p0); \
    poly64x1_t __s2 = (__p2); \
    __asm__("mov %0.d[%c2], %1.d[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopy_lane_p8(__p0, __p1, __p2, __p3) __extension__ ({ \
    poly8x8_t __s0 = (__p0); \
    poly8x8_t __s2 = (__p2); \
    __asm__("mov %0.b[%c2], %1.b[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopy_lane_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int16x4_t __s2 = (__p2); \
    __asm__("mov %0.h[%c2], %1.h[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopy_lane_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int32x2_t __s2 = (__p2); \
    __asm__("mov %0.s[%c2], %1.s[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopy_lane_s64(__p0, __p1, __p2, __p3) __extension__ ({ \
    int64x1_t __s0 = (__p0); \
    int64x1_t __s2 = (__p2); \
    __asm__("mov %0.d[%c2], %1.d[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopy_lane_s8(__p0, __p1, __p2, __p3) __extension__ ({ \
    int8x8_t __s0 = (__p0); \
    int8x8_t __s2 = (__p2); \
    __asm__("mov %0.b[%c2], %1.b[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopy_lane_u16(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint16x4_t __s0 = (__p0); \
    uint16x4_t __s2 = (__p2); \
    __asm__("mov %0.h[%c2], %1.h[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopy_lane_u32(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint32x2_t __s0 = (__p0); \
    uint32x2_t __s2 = (__p2); \
    __asm__("mov %0.s[%c2], %1.s[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopy_lane_u64(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint64x1_t __s0 = (__p0); \
    uint64x1_t __s2 = (__p2); \
    __asm__("mov %0.d[%c2], %1.d[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopy_lane_u8(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint8x8_t __s0 = (__p0); \
    uint8x8_t __s2 = (__p2); \
    __asm__("mov %0.b[%c2], %1.b[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopy_laneq_f32(__p0, __p1, __p2, __p3) __extension__ ({ \
    float32x2_t __s0 = (__p0); \
    float32x4_t __s2 = (__p2); \
    __asm__("mov %0.s[%c2], %1.s[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopy_laneq_f64(__p0, __p1, __p2, __p3) __extension__ ({ \
    float64x1_t __s0 = (__p0); \
    float64x2_t __s2 = (__p2); \
    __asm__("mov %0.d[%c2], %1.d[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopy_laneq_p16(__p0, __p1, __p2, __p3) __extension__ ({ \
    poly16x4_t __s0 = (__p0); \
    poly16x8_t __s2 = (__p2); \
    __asm__("mov %0.h[%c2], %1.h[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopy_laneq_p64(__p0, __p1, __p2, __p3) __extension__ ({ \
    poly64x1_t __s0 = (__p0); \
    poly64x2_t __s2 = (__p2); \
    __asm__("mov %0.d[%c2], %1.d[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopy_laneq_p8(__p0, __p1, __p2, __p3) __extension__ ({ \
    poly8x8_t __s0 = (__p0); \
    poly8x16_t __s2 = (__p2); \
    __asm__("mov %0.b[%c2], %1.b[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopy_laneq_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int16x8_t __s2 = (__p2); \
    __asm__("mov %0.h[%c2], %1.h[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopy_laneq_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int32x4_t __s2 = (__p2); \
    __asm__("mov %0.s[%c2], %1.s[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopy_laneq_s64(__p0, __p1, __p2, __p3) __extension__ ({ \
    int64x1_t __s0 = (__p0); \
    int64x2_t __s2 = (__p2); \
    __asm__("mov %0.d[%c2], %1.d[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopy_laneq_s8(__p0, __p1, __p2, __p3) __extension__ ({ \
    int8x8_t __s0 = (__p0); \
    int8x16_t __s2 = (__p2); \
    __asm__("mov %0.b[%c2], %1.b[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopy_laneq_u16(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint16x4_t __s0 = (__p0); \
    uint16x8_t __s2 = (__p2); \
    __asm__("mov %0.h[%c2], %1.h[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopy_laneq_u32(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint32x2_t __s0 = (__p0); \
    uint32x4_t __s2 = (__p2); \
    __asm__("mov %0.s[%c2], %1.s[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopy_laneq_u64(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint64x1_t __s0 = (__p0); \
    uint64x2_t __s2 = (__p2); \
    __asm__("mov %0.d[%c2], %1.d[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopy_laneq_u8(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint8x8_t __s0 = (__p0); \
    uint8x16_t __s2 = (__p2); \
    __asm__("mov %0.b[%c2], %1.b[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_lane_f32(__p0, __p1, __p2, __p3) __extension__ ({ \
    float32x4_t __s0 = (__p0); \
    float32x2_t __s2 = (__p2); \
    __asm__("mov %0.s[%c2], %1.s[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_lane_f64(__p0, __p1, __p2, __p3) __extension__ ({ \
    float64x2_t __s0 = (__p0); \
    float64x1_t __s2 = (__p2); \
    __asm__("mov %0.d[%c2], %1.d[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_lane_p16(__p0, __p1, __p2, __p3) __extension__ ({ \
    poly16x8_t __s0 = (__p0); \
    poly16x4_t __s2 = (__p2); \
    __asm__("mov %0.h[%c2], %1.h[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_lane_p64(__p0, __p1, __p2, __p3) __extension__ ({ \
    poly64x2_t __s0 = (__p0); \
    poly64x1_t __s2 = (__p2); \
    __asm__("mov %0.d[%c2], %1.d[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_lane_p8(__p0, __p1, __p2, __p3) __extension__ ({ \
    poly8x16_t __s0 = (__p0); \
    poly8x8_t __s2 = (__p2); \
    __asm__("mov %0.b[%c2], %1.b[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_lane_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int16x4_t __s2 = (__p2); \
    __asm__("mov %0.h[%c2], %1.h[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_lane_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int32x2_t __s2 = (__p2); \
    __asm__("mov %0.s[%c2], %1.s[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_lane_s64(__p0, __p1, __p2, __p3) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int64x1_t __s2 = (__p2); \
    __asm__("mov %0.d[%c2], %1.d[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_lane_s8(__p0, __p1, __p2, __p3) __extension__ ({ \
    int8x16_t __s0 = (__p0); \
    int8x8_t __s2 = (__p2); \
    __asm__("mov %0.b[%c2], %1.b[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_lane_u16(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint16x8_t __s0 = (__p0); \
    uint16x4_t __s2 = (__p2); \
    __asm__("mov %0.h[%c2], %1.h[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_lane_u32(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint32x2_t __s2 = (__p2); \
    __asm__("mov %0.s[%c2], %1.s[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_lane_u64(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint64x2_t __s0 = (__p0); \
    uint64x1_t __s2 = (__p2); \
    __asm__("mov %0.d[%c2], %1.d[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_lane_u8(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint8x16_t __s0 = (__p0); \
    uint8x8_t __s2 = (__p2); \
    __asm__("mov %0.b[%c2], %1.b[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_laneq_f32(__p0, __p1, __p2, __p3) __extension__ ({ \
    float32x4_t __s0 = (__p0); \
    float32x4_t __s2 = (__p2); \
    __asm__("mov %0.s[%c2], %1.s[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_laneq_f64(__p0, __p1, __p2, __p3) __extension__ ({ \
    float64x2_t __s0 = (__p0); \
    float64x2_t __s2 = (__p2); \
    __asm__("mov %0.d[%c2], %1.d[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_laneq_p16(__p0, __p1, __p2, __p3) __extension__ ({ \
    poly16x8_t __s0 = (__p0); \
    poly16x8_t __s2 = (__p2); \
    __asm__("mov %0.h[%c2], %1.h[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_laneq_p64(__p0, __p1, __p2, __p3) __extension__ ({ \
    poly64x2_t __s0 = (__p0); \
    poly64x2_t __s2 = (__p2); \
    __asm__("mov %0.d[%c2], %1.d[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_laneq_p8(__p0, __p1, __p2, __p3) __extension__ ({ \
    poly8x16_t __s0 = (__p0); \
    poly8x16_t __s2 = (__p2); \
    __asm__("mov %0.b[%c2], %1.b[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_laneq_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int16x8_t __s2 = (__p2); \
    __asm__("mov %0.h[%c2], %1.h[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_laneq_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int32x4_t __s2 = (__p2); \
    __asm__("mov %0.s[%c2], %1.s[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_laneq_s64(__p0, __p1, __p2, __p3) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int64x2_t __s2 = (__p2); \
    __asm__("mov %0.d[%c2], %1.d[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_laneq_s8(__p0, __p1, __p2, __p3) __extension__ ({ \
    int8x16_t __s0 = (__p0); \
    int8x16_t __s2 = (__p2); \
    __asm__("mov %0.b[%c2], %1.b[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_laneq_u16(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint16x8_t __s0 = (__p0); \
    uint16x8_t __s2 = (__p2); \
    __asm__("mov %0.h[%c2], %1.h[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_laneq_u32(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint32x4_t __s2 = (__p2); \
    __asm__("mov %0.s[%c2], %1.s[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_laneq_u64(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint64x2_t __s0 = (__p0); \
    uint64x2_t __s2 = (__p2); \
    __asm__("mov %0.d[%c2], %1.d[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

#define vcopyq_laneq_u8(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint8x16_t __s0 = (__p0); \
    uint8x16_t __s2 = (__p2); \
    __asm__("mov %0.b[%c2], %1.b[%c3]" : "+w"(__s0) : "w"(__s2), "i"(__p1), "i"(__p3)); \
    __s0; \
})

__CCC_NEON_FN float32x2_t
vcreate_f32(uint64_t __s0)
{
    float32x2_t __ret;
    __asm__("fmov %d0, %1" : "=w"(__ret) : "r"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x1_t
vcreate_f64(uint64_t __s0)
{
    float64x1_t __ret;
    __asm__("fmov %d0, %1" : "=w"(__ret) : "r"(__s0));
    return __ret;
}

__CCC_NEON_FN poly16x4_t
vcreate_p16(uint64_t __s0)
{
    poly16x4_t __ret;
    __asm__("fmov %d0, %1" : "=w"(__ret) : "r"(__s0));
    return __ret;
}

__CCC_NEON_FN poly64x1_t
vcreate_p64(uint64_t __s0)
{
    poly64x1_t __ret;
    __asm__("fmov %d0, %1" : "=w"(__ret) : "r"(__s0));
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vcreate_p8(uint64_t __s0)
{
    poly8x8_t __ret;
    __asm__("fmov %d0, %1" : "=w"(__ret) : "r"(__s0));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vcreate_s16(uint64_t __s0)
{
    int16x4_t __ret;
    __asm__("fmov %d0, %1" : "=w"(__ret) : "r"(__s0));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vcreate_s32(uint64_t __s0)
{
    int32x2_t __ret;
    __asm__("fmov %d0, %1" : "=w"(__ret) : "r"(__s0));
    return __ret;
}

__CCC_NEON_FN int64x1_t
vcreate_s64(uint64_t __s0)
{
    int64x1_t __ret;
    __asm__("fmov %d0, %1" : "=w"(__ret) : "r"(__s0));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vcreate_s8(uint64_t __s0)
{
    int8x8_t __ret;
    __asm__("fmov %d0, %1" : "=w"(__ret) : "r"(__s0));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vcreate_u16(uint64_t __s0)
{
    uint16x4_t __ret;
    __asm__("fmov %d0, %1" : "=w"(__ret) : "r"(__s0));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vcreate_u8(uint64_t __s0)
{
    uint8x8_t __ret;
    __asm__("fmov %d0, %1" : "=w"(__ret) : "r"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x2_t
vcvt_f32_f64(float64x2_t __s0)
{
    float32x2_t __ret;
    __asm__("fcvtn %0.2s, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x2_t
vcvt_f32_s32(int32x2_t __s0)
{
    float32x2_t __ret;
    __asm__("scvtf %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x2_t
vcvt_f32_u32(uint32x2_t __s0)
{
    float32x2_t __ret;
    __asm__("ucvtf %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vcvt_f64_f32(float32x2_t __s0)
{
    float64x2_t __ret;
    __asm__("fcvtl %0.2d, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x1_t
vcvt_f64_s64(int64x1_t __s0)
{
    float64x1_t __ret;
    unsigned long long __t0;
    __asm__("fmov %1, %d2\n\tscvtf %d0, %1" : "=&w"(__ret), "=&r"(__t0) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x1_t
vcvt_f64_u64(uint64x1_t __s0)
{
    float64x1_t __ret;
    unsigned long long __t0;
    __asm__("fmov %1, %d2\n\tucvtf %d0, %1" : "=&w"(__ret), "=&r"(__t0) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vcvt_high_f32_f64(float32x2_t __s0, float64x2_t __s1)
{
    float32x4_t __ret;
    __asm__("fmov %d0, %d1\n\tfcvtn2 %0.4s, %2.2d" : "=&w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vcvt_high_f64_f32(float32x4_t __s0)
{
    float64x2_t __ret;
    __asm__("fcvtl2 %0.2d, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

#define vcvt_n_f32_s32(__p0, __p1) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    float32x2_t __ret; \
    __asm__("scvtf %0.2s, %1.2s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vcvt_n_f32_u32(__p0, __p1) __extension__ ({ \
    uint32x2_t __s0 = (__p0); \
    float32x2_t __ret; \
    __asm__("ucvtf %0.2s, %1.2s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vcvt_n_f64_s64(__p0, __p1) __extension__ ({ \
    int64x1_t __s0 = (__p0); \
    float64x1_t __ret; \
    __asm__("scvtf %d0, %d1, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vcvt_n_f64_u64(__p0, __p1) __extension__ ({ \
    uint64x1_t __s0 = (__p0); \
    float64x1_t __ret; \
    __asm__("ucvtf %d0, %d1, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vcvt_n_s32_f32(__p0, __p1) __extension__ ({ \
    float32x2_t __s0 = (__p0); \
    int32x2_t __ret; \
    __asm__("fcvtzs %0.2s, %1.2s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vcvt_n_s64_f64(__p0, __p1) __extension__ ({ \
    float64x1_t __s0 = (__p0); \
    int64x1_t __ret; \
    __asm__("fcvtzs %d0, %d1, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vcvt_n_u32_f32(__p0, __p1) __extension__ ({ \
    float32x2_t __s0 = (__p0); \
    uint32x2_t __ret; \
    __asm__("fcvtzu %0.2s, %1.2s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vcvt_n_u64_f64(__p0, __p1) __extension__ ({ \
    float64x1_t __s0 = (__p0); \
    uint64x1_t __ret; \
    __asm__("fcvtzu %d0, %d1, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

__CCC_NEON_FN int32x2_t
vcvt_s32_f32(float32x2_t __s0)
{
    int32x2_t __ret;
    __asm__("fcvtzs %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64x1_t
vcvt_s64_f64(float64x1_t __s0)
{
    int64x1_t __ret;
    __asm__("fcvtzs %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vcvt_u32_f32(float32x2_t __s0)
{
    uint32x2_t __ret;
    __asm__("fcvtzu %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vcvt_u64_f64(float64x1_t __s0)
{
    uint64x1_t __ret;
    __asm__("fcvtzu %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vcvta_s32_f32(float32x2_t __s0)
{
    int32x2_t __ret;
    __asm__("fcvtas %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64x1_t
vcvta_s64_f64(float64x1_t __s0)
{
    int64x1_t __ret;
    __asm__("fcvtas %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vcvta_u32_f32(float32x2_t __s0)
{
    uint32x2_t __ret;
    __asm__("fcvtau %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vcvta_u64_f64(float64x1_t __s0)
{
    uint64x1_t __ret;
    __asm__("fcvtau %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64_t
vcvtad_s64_f64(float64_t __s0)
{
    unsigned long long __ret;
    __asm__("fcvtas %0, %d1" : "=r"(__ret) : "w"(__s0));
    return (int64_t)__ret;
}

__CCC_NEON_FN uint64_t
vcvtad_u64_f64(float64_t __s0)
{
    unsigned long long __ret;
    __asm__("fcvtau %0, %d1" : "=r"(__ret) : "w"(__s0));
    return (uint64_t)__ret;
}

__CCC_NEON_FN int32x4_t
vcvtaq_s32_f32(float32x4_t __s0)
{
    int32x4_t __ret;
    __asm__("fcvtas %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vcvtaq_s64_f64(float64x2_t __s0)
{
    int64x2_t __ret;
    __asm__("fcvtas %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vcvtaq_u32_f32(float32x4_t __s0)
{
    uint32x4_t __ret;
    __asm__("fcvtau %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vcvtaq_u64_f64(float64x2_t __s0)
{
    uint64x2_t __ret;
    __asm__("fcvtau %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int32_t
vcvtas_s32_f32(float32_t __s0)
{
    int __ret;
    __asm__("fcvtas %w0, %s1" : "=r"(__ret) : "w"(__s0));
    return (int32_t)__ret;
}

__CCC_NEON_FN uint32_t
vcvtas_u32_f32(float32_t __s0)
{
    int __ret;
    __asm__("fcvtau %w0, %s1" : "=r"(__ret) : "w"(__s0));
    return (uint32_t)__ret;
}

__CCC_NEON_FN float64_t
vcvtd_f64_s64(int64_t __s0)
{
    float64_t __ret;
    __asm__("scvtf %d0, %1" : "=w"(__ret) : "r"(__s0));
    return __ret;
}

__CCC_NEON_FN float64_t
vcvtd_f64_u64(uint64_t __s0)
{
    float64_t __ret;
    __asm__("ucvtf %d0, %1" : "=w"(__ret) : "r"(__s0));
    return __ret;
}

#define vcvtd_n_f64_s64(__p0, __p1) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    float64_t __ret; \
    __asm__("fmov %d0, %1\n\tscvtf %d0, %d0, #%c2" : "=&w"(__ret) : "r"(__s0), "i"((__p1))); \
    __ret; \
})

#define vcvtd_n_f64_u64(__p0, __p1) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    float64_t __ret; \
    __asm__("fmov %d0, %1\n\tucvtf %d0, %d0, #%c2" : "=&w"(__ret) : "r"(__s0), "i"((__p1))); \
    __ret; \
})

#define vcvtd_n_s64_f64(__p0, __p1) __extension__ ({ \
    float64_t __s0 = (__p0); \
    unsigned long long __ret; \
    __asm__("fcvtzs %d1, %d1, #%c2\n\tfmov %0, %d1" : "=&r"(__ret), "+&w"(__s0) : "i"((__p1))); \
    (int64_t)__ret; \
})

#define vcvtd_n_u64_f64(__p0, __p1) __extension__ ({ \
    float64_t __s0 = (__p0); \
    unsigned long long __ret; \
    __asm__("fcvtzu %d1, %d1, #%c2\n\tfmov %0, %d1" : "=&r"(__ret), "+&w"(__s0) : "i"((__p1))); \
    (uint64_t)__ret; \
})

__CCC_NEON_FN int64_t
vcvtd_s64_f64(float64_t __s0)
{
    unsigned long long __ret;
    __asm__("fcvtzs %0, %d1" : "=r"(__ret) : "w"(__s0));
    return (int64_t)__ret;
}

__CCC_NEON_FN uint64_t
vcvtd_u64_f64(float64_t __s0)
{
    unsigned long long __ret;
    __asm__("fcvtzu %0, %d1" : "=r"(__ret) : "w"(__s0));
    return (uint64_t)__ret;
}

__CCC_NEON_FN int32x2_t
vcvtm_s32_f32(float32x2_t __s0)
{
    int32x2_t __ret;
    __asm__("fcvtms %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64x1_t
vcvtm_s64_f64(float64x1_t __s0)
{
    int64x1_t __ret;
    __asm__("fcvtms %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vcvtm_u32_f32(float32x2_t __s0)
{
    uint32x2_t __ret;
    __asm__("fcvtmu %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vcvtm_u64_f64(float64x1_t __s0)
{
    uint64x1_t __ret;
    __asm__("fcvtmu %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64_t
vcvtmd_s64_f64(float64_t __s0)
{
    unsigned long long __ret;
    __asm__("fcvtms %0, %d1" : "=r"(__ret) : "w"(__s0));
    return (int64_t)__ret;
}

__CCC_NEON_FN uint64_t
vcvtmd_u64_f64(float64_t __s0)
{
    unsigned long long __ret;
    __asm__("fcvtmu %0, %d1" : "=r"(__ret) : "w"(__s0));
    return (uint64_t)__ret;
}

__CCC_NEON_FN int32x4_t
vcvtmq_s32_f32(float32x4_t __s0)
{
    int32x4_t __ret;
    __asm__("fcvtms %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vcvtmq_s64_f64(float64x2_t __s0)
{
    int64x2_t __ret;
    __asm__("fcvtms %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vcvtmq_u32_f32(float32x4_t __s0)
{
    uint32x4_t __ret;
    __asm__("fcvtmu %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vcvtmq_u64_f64(float64x2_t __s0)
{
    uint64x2_t __ret;
    __asm__("fcvtmu %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int32_t
vcvtms_s32_f32(float32_t __s0)
{
    int __ret;
    __asm__("fcvtms %w0, %s1" : "=r"(__ret) : "w"(__s0));
    return (int32_t)__ret;
}

__CCC_NEON_FN uint32_t
vcvtms_u32_f32(float32_t __s0)
{
    int __ret;
    __asm__("fcvtmu %w0, %s1" : "=r"(__ret) : "w"(__s0));
    return (uint32_t)__ret;
}

__CCC_NEON_FN int32x2_t
vcvtn_s32_f32(float32x2_t __s0)
{
    int32x2_t __ret;
    __asm__("fcvtns %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64x1_t
vcvtn_s64_f64(float64x1_t __s0)
{
    int64x1_t __ret;
    __asm__("fcvtns %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vcvtn_u32_f32(float32x2_t __s0)
{
    uint32x2_t __ret;
    __asm__("fcvtnu %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vcvtn_u64_f64(float64x1_t __s0)
{
    uint64x1_t __ret;
    __asm__("fcvtnu %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64_t
vcvtnd_s64_f64(float64_t __s0)
{
    unsigned long long __ret;
    __asm__("fcvtns %0, %d1" : "=r"(__ret) : "w"(__s0));
    return (int64_t)__ret;
}

__CCC_NEON_FN uint64_t
vcvtnd_u64_f64(float64_t __s0)
{
    unsigned long long __ret;
    __asm__("fcvtnu %0, %d1" : "=r"(__ret) : "w"(__s0));
    return (uint64_t)__ret;
}

__CCC_NEON_FN int32x4_t
vcvtnq_s32_f32(float32x4_t __s0)
{
    int32x4_t __ret;
    __asm__("fcvtns %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vcvtnq_s64_f64(float64x2_t __s0)
{
    int64x2_t __ret;
    __asm__("fcvtns %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vcvtnq_u32_f32(float32x4_t __s0)
{
    uint32x4_t __ret;
    __asm__("fcvtnu %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vcvtnq_u64_f64(float64x2_t __s0)
{
    uint64x2_t __ret;
    __asm__("fcvtnu %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int32_t
vcvtns_s32_f32(float32_t __s0)
{
    int __ret;
    __asm__("fcvtns %w0, %s1" : "=r"(__ret) : "w"(__s0));
    return (int32_t)__ret;
}

__CCC_NEON_FN uint32_t
vcvtns_u32_f32(float32_t __s0)
{
    int __ret;
    __asm__("fcvtnu %w0, %s1" : "=r"(__ret) : "w"(__s0));
    return (uint32_t)__ret;
}

__CCC_NEON_FN int32x2_t
vcvtp_s32_f32(float32x2_t __s0)
{
    int32x2_t __ret;
    __asm__("fcvtps %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64x1_t
vcvtp_s64_f64(float64x1_t __s0)
{
    int64x1_t __ret;
    __asm__("fcvtps %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vcvtp_u32_f32(float32x2_t __s0)
{
    uint32x2_t __ret;
    __asm__("fcvtpu %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vcvtp_u64_f64(float64x1_t __s0)
{
    uint64x1_t __ret;
    __asm__("fcvtpu %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64_t
vcvtpd_s64_f64(float64_t __s0)
{
    unsigned long long __ret;
    __asm__("fcvtps %0, %d1" : "=r"(__ret) : "w"(__s0));
    return (int64_t)__ret;
}

__CCC_NEON_FN uint64_t
vcvtpd_u64_f64(float64_t __s0)
{
    unsigned long long __ret;
    __asm__("fcvtpu %0, %d1" : "=r"(__ret) : "w"(__s0));
    return (uint64_t)__ret;
}

__CCC_NEON_FN int32x4_t
vcvtpq_s32_f32(float32x4_t __s0)
{
    int32x4_t __ret;
    __asm__("fcvtps %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vcvtpq_s64_f64(float64x2_t __s0)
{
    int64x2_t __ret;
    __asm__("fcvtps %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vcvtpq_u32_f32(float32x4_t __s0)
{
    uint32x4_t __ret;
    __asm__("fcvtpu %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vcvtpq_u64_f64(float64x2_t __s0)
{
    uint64x2_t __ret;
    __asm__("fcvtpu %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int32_t
vcvtps_s32_f32(float32_t __s0)
{
    int __ret;
    __asm__("fcvtps %w0, %s1" : "=r"(__ret) : "w"(__s0));
    return (int32_t)__ret;
}

__CCC_NEON_FN uint32_t
vcvtps_u32_f32(float32_t __s0)
{
    int __ret;
    __asm__("fcvtpu %w0, %s1" : "=r"(__ret) : "w"(__s0));
    return (uint32_t)__ret;
}

__CCC_NEON_FN float32x4_t
vcvtq_f32_s32(int32x4_t __s0)
{
    float32x4_t __ret;
    __asm__("scvtf %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vcvtq_f32_u32(uint32x4_t __s0)
{
    float32x4_t __ret;
    __asm__("ucvtf %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vcvtq_f64_s64(int64x2_t __s0)
{
    float64x2_t __ret;
    __asm__("scvtf %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vcvtq_f64_u64(uint64x2_t __s0)
{
    float64x2_t __ret;
    __asm__("ucvtf %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

#define vcvtq_n_f32_s32(__p0, __p1) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    float32x4_t __ret; \
    __asm__("scvtf %0.4s, %1.4s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vcvtq_n_f32_u32(__p0, __p1) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    float32x4_t __ret; \
    __asm__("ucvtf %0.4s, %1.4s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vcvtq_n_f64_s64(__p0, __p1) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    float64x2_t __ret; \
    __asm__("scvtf %0.2d, %1.2d, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vcvtq_n_f64_u64(__p0, __p1) __extension__ ({ \
    uint64x2_t __s0 = (__p0); \
    float64x2_t __ret; \
    __asm__("ucvtf %0.2d, %1.2d, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vcvtq_n_s32_f32(__p0, __p1) __extension__ ({ \
    float32x4_t __s0 = (__p0); \
    int32x4_t __ret; \
    __asm__("fcvtzs %0.4s, %1.4s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vcvtq_n_s64_f64(__p0, __p1) __extension__ ({ \
    float64x2_t __s0 = (__p0); \
    int64x2_t __ret; \
    __asm__("fcvtzs %0.2d, %1.2d, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vcvtq_n_u32_f32(__p0, __p1) __extension__ ({ \
    float32x4_t __s0 = (__p0); \
    uint32x4_t __ret; \
    __asm__("fcvtzu %0.4s, %1.4s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vcvtq_n_u64_f64(__p0, __p1) __extension__ ({ \
    float64x2_t __s0 = (__p0); \
    uint64x2_t __ret; \
    __asm__("fcvtzu %0.2d, %1.2d, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

__CCC_NEON_FN int64x2_t
vcvtq_s64_f64(float64x2_t __s0)
{
    int64x2_t __ret;
    __asm__("fcvtzs %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vcvtq_u32_f32(float32x4_t __s0)
{
    uint32x4_t __ret;
    __asm__("fcvtzu %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vcvtq_u64_f64(float64x2_t __s0)
{
    uint64x2_t __ret;
    __asm__("fcvtzu %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32_t
vcvts_f32_s32(int32_t __s0)
{
    int __w0 = __s0;
    float32_t __ret;
    __asm__("scvtf %s0, %w1" : "=w"(__ret) : "r"(__w0));
    return __ret;
}

__CCC_NEON_FN float32_t
vcvts_f32_u32(uint32_t __s0)
{
    int __w0 = __s0;
    float32_t __ret;
    __asm__("ucvtf %s0, %w1" : "=w"(__ret) : "r"(__w0));
    return __ret;
}

#define vcvts_n_f32_s32(__p0, __p1) __extension__ ({ \
    int __s0 = (__p0); \
    float32_t __ret; \
    __asm__("fmov %s0, %w1\n\tscvtf %s0, %s0, #%c2" : "=&w"(__ret) : "r"(__s0), "i"((__p1))); \
    __ret; \
})

#define vcvts_n_f32_u32(__p0, __p1) __extension__ ({ \
    int __s0 = (__p0); \
    float32_t __ret; \
    __asm__("fmov %s0, %w1\n\tucvtf %s0, %s0, #%c2" : "=&w"(__ret) : "r"(__s0), "i"((__p1))); \
    __ret; \
})

#define vcvts_n_s32_f32(__p0, __p1) __extension__ ({ \
    float32_t __s0 = (__p0); \
    int __ret; \
    __asm__("fcvtzs %s1, %s1, #%c2\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : "i"((__p1))); \
    (int32_t)__ret; \
})

#define vcvts_n_u32_f32(__p0, __p1) __extension__ ({ \
    float32_t __s0 = (__p0); \
    int __ret; \
    __asm__("fcvtzu %s1, %s1, #%c2\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : "i"((__p1))); \
    (uint32_t)__ret; \
})

__CCC_NEON_FN int32_t
vcvts_s32_f32(float32_t __s0)
{
    int __ret;
    __asm__("fcvtzs %w0, %s1" : "=r"(__ret) : "w"(__s0));
    return (int32_t)__ret;
}

__CCC_NEON_FN uint32_t
vcvts_u32_f32(float32_t __s0)
{
    int __ret;
    __asm__("fcvtzu %w0, %s1" : "=r"(__ret) : "w"(__s0));
    return (uint32_t)__ret;
}

__CCC_NEON_FN float32x2_t
vcvtx_f32_f64(float64x2_t __s0)
{
    float32x2_t __ret;
    __asm__("fcvtxn %0.2s, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vcvtx_high_f32_f64(float32x2_t __s0, float64x2_t __s1)
{
    float32x4_t __ret;
    __asm__("fmov %d0, %d1\n\tfcvtxn2 %0.4s, %2.2d" : "=&w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32_t
vcvtxd_f32_f64(float64_t __s0)
{
    float32_t __ret;
    __asm__("fcvtxn %s0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

#define vdup_lane_f32(__p0, __p1) __extension__ ({ \
    float32x2_t __s0 = (__p0); \
    float32x2_t __ret; \
    __asm__("dup %0.2s, %1.s[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdup_lane_f64(__p0, __p1) __extension__ ({ \
    float64x1_t __s0 = (__p0); \
    float64x1_t __ret; \
    __asm__("fmov %d0, %d1" : "=w"(__ret) : "w"(__s0)); \
    __ret; \
})

#define vdup_lane_p16(__p0, __p1) __extension__ ({ \
    poly16x4_t __s0 = (__p0); \
    poly16x4_t __ret; \
    __asm__("dup %0.4h, %1.h[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdup_lane_p64(__p0, __p1) __extension__ ({ \
    poly64x1_t __s0 = (__p0); \
    poly64x1_t __ret; \
    __asm__("fmov %d0, %d1" : "=w"(__ret) : "w"(__s0)); \
    __ret; \
})

#define vdup_lane_p8(__p0, __p1) __extension__ ({ \
    poly8x8_t __s0 = (__p0); \
    poly8x8_t __ret; \
    __asm__("dup %0.8b, %1.b[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdup_lane_s16(__p0, __p1) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int16x4_t __ret; \
    __asm__("dup %0.4h, %1.h[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdup_lane_s32(__p0, __p1) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int32x2_t __ret; \
    __asm__("dup %0.2s, %1.s[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdup_lane_s64(__p0, __p1) __extension__ ({ \
    int64x1_t __s0 = (__p0); \
    int64x1_t __ret; \
    __asm__("fmov %d0, %d1" : "=w"(__ret) : "w"(__s0)); \
    __ret; \
})

#define vdup_lane_s8(__p0, __p1) __extension__ ({ \
    int8x8_t __s0 = (__p0); \
    int8x8_t __ret; \
    __asm__("dup %0.8b, %1.b[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdup_lane_u16(__p0, __p1) __extension__ ({ \
    uint16x4_t __s0 = (__p0); \
    uint16x4_t __ret; \
    __asm__("dup %0.4h, %1.h[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdup_lane_u32(__p0, __p1) __extension__ ({ \
    uint32x2_t __s0 = (__p0); \
    uint32x2_t __ret; \
    __asm__("dup %0.2s, %1.s[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdup_lane_u64(__p0, __p1) __extension__ ({ \
    uint64x1_t __s0 = (__p0); \
    uint64x1_t __ret; \
    __asm__("fmov %d0, %d1" : "=w"(__ret) : "w"(__s0)); \
    __ret; \
})

#define vdup_lane_u8(__p0, __p1) __extension__ ({ \
    uint8x8_t __s0 = (__p0); \
    uint8x8_t __ret; \
    __asm__("dup %0.8b, %1.b[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdup_laneq_f32(__p0, __p1) __extension__ ({ \
    float32x4_t __s0 = (__p0); \
    float32x2_t __ret; \
    __asm__("dup %0.2s, %1.s[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdup_laneq_f64(__p0, __p1) __extension__ ({ \
    float64x2_t __s0 = (__p0); \
    float64x1_t __ret; \
    __asm__("ext %0.16b, %1.16b, %1.16b, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1) * 8)); \
    __ret; \
})

#define vdup_laneq_p16(__p0, __p1) __extension__ ({ \
    poly16x8_t __s0 = (__p0); \
    poly16x4_t __ret; \
    __asm__("dup %0.4h, %1.h[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdup_laneq_p64(__p0, __p1) __extension__ ({ \
    poly64x2_t __s0 = (__p0); \
    poly64x1_t __ret; \
    __asm__("ext %0.16b, %1.16b, %1.16b, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1) * 8)); \
    __ret; \
})

#define vdup_laneq_p8(__p0, __p1) __extension__ ({ \
    poly8x16_t __s0 = (__p0); \
    poly8x8_t __ret; \
    __asm__("dup %0.8b, %1.b[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdup_laneq_s16(__p0, __p1) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int16x4_t __ret; \
    __asm__("dup %0.4h, %1.h[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdup_laneq_s32(__p0, __p1) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int32x2_t __ret; \
    __asm__("dup %0.2s, %1.s[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdup_laneq_s64(__p0, __p1) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int64x1_t __ret; \
    __asm__("ext %0.16b, %1.16b, %1.16b, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1) * 8)); \
    __ret; \
})

#define vdup_laneq_s8(__p0, __p1) __extension__ ({ \
    int8x16_t __s0 = (__p0); \
    int8x8_t __ret; \
    __asm__("dup %0.8b, %1.b[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdup_laneq_u16(__p0, __p1) __extension__ ({ \
    uint16x8_t __s0 = (__p0); \
    uint16x4_t __ret; \
    __asm__("dup %0.4h, %1.h[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdup_laneq_u32(__p0, __p1) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint32x2_t __ret; \
    __asm__("dup %0.2s, %1.s[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdup_laneq_u64(__p0, __p1) __extension__ ({ \
    uint64x2_t __s0 = (__p0); \
    uint64x1_t __ret; \
    __asm__("ext %0.16b, %1.16b, %1.16b, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1) * 8)); \
    __ret; \
})

#define vdup_laneq_u8(__p0, __p1) __extension__ ({ \
    uint8x16_t __s0 = (__p0); \
    uint8x8_t __ret; \
    __asm__("dup %0.8b, %1.b[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

__CCC_NEON_FN poly16x4_t
vdup_n_p16(poly16_t __s0)
{
    int __w0 = __s0;
    poly16x4_t __ret;
    __asm__("dup %0.4h, %w1" : "=w"(__ret) : "r"(__w0));
    return __ret;
}

__CCC_NEON_FN poly64x1_t
vdup_n_p64(poly64_t __s0)
{
    poly64x1_t __ret;
    __asm__("fmov %d0, %1" : "=w"(__ret) : "r"(__s0));
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vdup_n_p8(poly8_t __s0)
{
    int __w0 = __s0;
    poly8x8_t __ret;
    __asm__("dup %0.8b, %w1" : "=w"(__ret) : "r"(__w0));
    return __ret;
}

#define vdupb_lane_p8(__p0, __p1) __extension__ ({ \
    poly8x8_t __s0 = (__p0); \
    int __ret; \
    __asm__("umov %w0, %1.b[%c2]" : "=r"(__ret) : "w"(__s0), "i"((__p1))); \
    (poly8_t)__ret; \
})

#define vdupb_lane_s8(__p0, __p1) __extension__ ({ \
    int8x8_t __s0 = (__p0); \
    int __ret; \
    __asm__("smov %w0, %1.b[%c2]" : "=r"(__ret) : "w"(__s0), "i"((__p1))); \
    (int8_t)__ret; \
})

#define vdupb_lane_u8(__p0, __p1) __extension__ ({ \
    uint8x8_t __s0 = (__p0); \
    int __ret; \
    __asm__("umov %w0, %1.b[%c2]" : "=r"(__ret) : "w"(__s0), "i"((__p1))); \
    (uint8_t)__ret; \
})

#define vdupb_laneq_p8(__p0, __p1) __extension__ ({ \
    poly8x16_t __s0 = (__p0); \
    int __ret; \
    __asm__("umov %w0, %1.b[%c2]" : "=r"(__ret) : "w"(__s0), "i"((__p1))); \
    (poly8_t)__ret; \
})

#define vdupb_laneq_s8(__p0, __p1) __extension__ ({ \
    int8x16_t __s0 = (__p0); \
    int __ret; \
    __asm__("smov %w0, %1.b[%c2]" : "=r"(__ret) : "w"(__s0), "i"((__p1))); \
    (int8_t)__ret; \
})

#define vdupb_laneq_u8(__p0, __p1) __extension__ ({ \
    uint8x16_t __s0 = (__p0); \
    int __ret; \
    __asm__("umov %w0, %1.b[%c2]" : "=r"(__ret) : "w"(__s0), "i"((__p1))); \
    (uint8_t)__ret; \
})

#define vdupd_lane_f64(__p0, __p1) __extension__ ({ \
    float64x1_t __s0 = (__p0); \
    float64_t __ret; \
    __asm__("fmov %d0, %d1" : "=w"(__ret) : "w"(__s0)); \
    __ret; \
})

#define vdupd_lane_s64(__p0, __p1) __extension__ ({ \
    int64x1_t __s0 = (__p0); \
    unsigned long long __ret; \
    __asm__("fmov %0, %d1" : "=r"(__ret) : "w"(__s0)); \
    (int64_t)__ret; \
})

#define vdupd_lane_u64(__p0, __p1) __extension__ ({ \
    uint64x1_t __s0 = (__p0); \
    unsigned long long __ret; \
    __asm__("fmov %0, %d1" : "=r"(__ret) : "w"(__s0)); \
    (uint64_t)__ret; \
})

#define vdupd_laneq_f64(__p0, __p1) __extension__ ({ \
    float64x2_t __s0 = (__p0); \
    float64_t __ret; \
    __asm__("mov %d0, %1.d[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdupd_laneq_s64(__p0, __p1) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    unsigned long long __ret; \
    __asm__("mov %0, %1.d[%c2]" : "=r"(__ret) : "w"(__s0), "i"((__p1))); \
    (int64_t)__ret; \
})

#define vdupd_laneq_u64(__p0, __p1) __extension__ ({ \
    uint64x2_t __s0 = (__p0); \
    unsigned long long __ret; \
    __asm__("mov %0, %1.d[%c2]" : "=r"(__ret) : "w"(__s0), "i"((__p1))); \
    (uint64_t)__ret; \
})

#define vduph_lane_p16(__p0, __p1) __extension__ ({ \
    poly16x4_t __s0 = (__p0); \
    int __ret; \
    __asm__("umov %w0, %1.h[%c2]" : "=r"(__ret) : "w"(__s0), "i"((__p1))); \
    (poly16_t)__ret; \
})

#define vduph_lane_s16(__p0, __p1) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int __ret; \
    __asm__("smov %w0, %1.h[%c2]" : "=r"(__ret) : "w"(__s0), "i"((__p1))); \
    (int16_t)__ret; \
})

#define vduph_lane_u16(__p0, __p1) __extension__ ({ \
    uint16x4_t __s0 = (__p0); \
    int __ret; \
    __asm__("umov %w0, %1.h[%c2]" : "=r"(__ret) : "w"(__s0), "i"((__p1))); \
    (uint16_t)__ret; \
})

#define vduph_laneq_p16(__p0, __p1) __extension__ ({ \
    poly16x8_t __s0 = (__p0); \
    int __ret; \
    __asm__("umov %w0, %1.h[%c2]" : "=r"(__ret) : "w"(__s0), "i"((__p1))); \
    (poly16_t)__ret; \
})

#define vduph_laneq_s16(__p0, __p1) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int __ret; \
    __asm__("smov %w0, %1.h[%c2]" : "=r"(__ret) : "w"(__s0), "i"((__p1))); \
    (int16_t)__ret; \
})

#define vduph_laneq_u16(__p0, __p1) __extension__ ({ \
    uint16x8_t __s0 = (__p0); \
    int __ret; \
    __asm__("umov %w0, %1.h[%c2]" : "=r"(__ret) : "w"(__s0), "i"((__p1))); \
    (uint16_t)__ret; \
})

#define vdupq_lane_f32(__p0, __p1) __extension__ ({ \
    float32x2_t __s0 = (__p0); \
    float32x4_t __ret; \
    __asm__("dup %0.4s, %1.s[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdupq_lane_f64(__p0, __p1) __extension__ ({ \
    float64x1_t __s0 = (__p0); \
    float64x2_t __ret; \
    __asm__("dup %0.2d, %1.d[0]" : "=w"(__ret) : "w"(__s0)); \
    __ret; \
})

#define vdupq_lane_p16(__p0, __p1) __extension__ ({ \
    poly16x4_t __s0 = (__p0); \
    poly16x8_t __ret; \
    __asm__("dup %0.8h, %1.h[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdupq_lane_p64(__p0, __p1) __extension__ ({ \
    poly64x1_t __s0 = (__p0); \
    poly64x2_t __ret; \
    __asm__("dup %0.2d, %1.d[0]" : "=w"(__ret) : "w"(__s0)); \
    __ret; \
})

#define vdupq_lane_p8(__p0, __p1) __extension__ ({ \
    poly8x8_t __s0 = (__p0); \
    poly8x16_t __ret; \
    __asm__("dup %0.16b, %1.b[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdupq_lane_s16(__p0, __p1) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int16x8_t __ret; \
    __asm__("dup %0.8h, %1.h[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdupq_lane_s32(__p0, __p1) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int32x4_t __ret; \
    __asm__("dup %0.4s, %1.s[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdupq_lane_s64(__p0, __p1) __extension__ ({ \
    int64x1_t __s0 = (__p0); \
    int64x2_t __ret; \
    __asm__("dup %0.2d, %1.d[0]" : "=w"(__ret) : "w"(__s0)); \
    __ret; \
})

#define vdupq_lane_s8(__p0, __p1) __extension__ ({ \
    int8x8_t __s0 = (__p0); \
    int8x16_t __ret; \
    __asm__("dup %0.16b, %1.b[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdupq_lane_u16(__p0, __p1) __extension__ ({ \
    uint16x4_t __s0 = (__p0); \
    uint16x8_t __ret; \
    __asm__("dup %0.8h, %1.h[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdupq_lane_u32(__p0, __p1) __extension__ ({ \
    uint32x2_t __s0 = (__p0); \
    uint32x4_t __ret; \
    __asm__("dup %0.4s, %1.s[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdupq_lane_u64(__p0, __p1) __extension__ ({ \
    uint64x1_t __s0 = (__p0); \
    uint64x2_t __ret; \
    __asm__("dup %0.2d, %1.d[0]" : "=w"(__ret) : "w"(__s0)); \
    __ret; \
})

#define vdupq_lane_u8(__p0, __p1) __extension__ ({ \
    uint8x8_t __s0 = (__p0); \
    uint8x16_t __ret; \
    __asm__("dup %0.16b, %1.b[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdupq_laneq_f32(__p0, __p1) __extension__ ({ \
    float32x4_t __s0 = (__p0); \
    float32x4_t __ret; \
    __asm__("dup %0.4s, %1.s[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdupq_laneq_f64(__p0, __p1) __extension__ ({ \
    float64x2_t __s0 = (__p0); \
    float64x2_t __ret; \
    __asm__("dup %0.2d, %1.d[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdupq_laneq_p16(__p0, __p1) __extension__ ({ \
    poly16x8_t __s0 = (__p0); \
    poly16x8_t __ret; \
    __asm__("dup %0.8h, %1.h[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdupq_laneq_p64(__p0, __p1) __extension__ ({ \
    poly64x2_t __s0 = (__p0); \
    poly64x2_t __ret; \
    __asm__("dup %0.2d, %1.d[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdupq_laneq_p8(__p0, __p1) __extension__ ({ \
    poly8x16_t __s0 = (__p0); \
    poly8x16_t __ret; \
    __asm__("dup %0.16b, %1.b[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdupq_laneq_s16(__p0, __p1) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int16x8_t __ret; \
    __asm__("dup %0.8h, %1.h[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdupq_laneq_s32(__p0, __p1) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int32x4_t __ret; \
    __asm__("dup %0.4s, %1.s[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdupq_laneq_s64(__p0, __p1) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int64x2_t __ret; \
    __asm__("dup %0.2d, %1.d[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdupq_laneq_s8(__p0, __p1) __extension__ ({ \
    int8x16_t __s0 = (__p0); \
    int8x16_t __ret; \
    __asm__("dup %0.16b, %1.b[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdupq_laneq_u16(__p0, __p1) __extension__ ({ \
    uint16x8_t __s0 = (__p0); \
    uint16x8_t __ret; \
    __asm__("dup %0.8h, %1.h[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdupq_laneq_u32(__p0, __p1) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint32x4_t __ret; \
    __asm__("dup %0.4s, %1.s[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdupq_laneq_u64(__p0, __p1) __extension__ ({ \
    uint64x2_t __s0 = (__p0); \
    uint64x2_t __ret; \
    __asm__("dup %0.2d, %1.d[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdupq_laneq_u8(__p0, __p1) __extension__ ({ \
    uint8x16_t __s0 = (__p0); \
    uint8x16_t __ret; \
    __asm__("dup %0.16b, %1.b[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

__CCC_NEON_FN poly16x8_t
vdupq_n_p16(poly16_t __s0)
{
    int __w0 = __s0;
    poly16x8_t __ret;
    __asm__("dup %0.8h, %w1" : "=w"(__ret) : "r"(__w0));
    return __ret;
}

__CCC_NEON_FN poly64x2_t
vdupq_n_p64(poly64_t __s0)
{
    poly64x2_t __ret;
    __asm__("dup %0.2d, %1" : "=w"(__ret) : "r"(__s0));
    return __ret;
}

__CCC_NEON_FN poly8x16_t
vdupq_n_p8(poly8_t __s0)
{
    int __w0 = __s0;
    poly8x16_t __ret;
    __asm__("dup %0.16b, %w1" : "=w"(__ret) : "r"(__w0));
    return __ret;
}

#define vdups_lane_f32(__p0, __p1) __extension__ ({ \
    float32x2_t __s0 = (__p0); \
    float32_t __ret; \
    __asm__("mov %s0, %1.s[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdups_lane_s32(__p0, __p1) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int __ret; \
    __asm__("mov %w0, %1.s[%c2]" : "=r"(__ret) : "w"(__s0), "i"((__p1))); \
    (int32_t)__ret; \
})

#define vdups_lane_u32(__p0, __p1) __extension__ ({ \
    uint32x2_t __s0 = (__p0); \
    int __ret; \
    __asm__("mov %w0, %1.s[%c2]" : "=r"(__ret) : "w"(__s0), "i"((__p1))); \
    (uint32_t)__ret; \
})

#define vdups_laneq_f32(__p0, __p1) __extension__ ({ \
    float32x4_t __s0 = (__p0); \
    float32_t __ret; \
    __asm__("mov %s0, %1.s[%c2]" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vdups_laneq_s32(__p0, __p1) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int __ret; \
    __asm__("mov %w0, %1.s[%c2]" : "=r"(__ret) : "w"(__s0), "i"((__p1))); \
    (int32_t)__ret; \
})

#define vdups_laneq_u32(__p0, __p1) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    int __ret; \
    __asm__("mov %w0, %1.s[%c2]" : "=r"(__ret) : "w"(__s0), "i"((__p1))); \
    (uint32_t)__ret; \
})

#define vext_f32(__p0, __p1, __p2) __extension__ ({ \
    float32x2_t __s0 = (__p0); \
    float32x2_t __s1 = (__p1); \
    float32x2_t __ret; \
    __asm__("ext %0.8b, %1.8b, %2.8b, #%c3" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2) * 4)); \
    __ret; \
})

#define vext_f64(__p0, __p1, __p2) __extension__ ({ \
    float64x1_t __s0 = (__p0); \
    float64x1_t __s1 = (__p1); \
    float64x1_t __ret; \
    __asm__("fmov %d0, %d1" : "=w"(__ret) : "w"(__s0)); \
    __ret; \
})

#define vext_p16(__p0, __p1, __p2) __extension__ ({ \
    poly16x4_t __s0 = (__p0); \
    poly16x4_t __s1 = (__p1); \
    poly16x4_t __ret; \
    __asm__("ext %0.8b, %1.8b, %2.8b, #%c3" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2) * 2)); \
    __ret; \
})

#define vext_p8(__p0, __p1, __p2) __extension__ ({ \
    poly8x8_t __s0 = (__p0); \
    poly8x8_t __s1 = (__p1); \
    poly8x8_t __ret; \
    __asm__("ext %0.8b, %1.8b, %2.8b, #%c3" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vext_s16(__p0, __p1, __p2) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int16x4_t __ret; \
    __asm__("ext %0.8b, %1.8b, %2.8b, #%c3" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2) * 2)); \
    __ret; \
})

#define vext_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    int32x2_t __ret; \
    __asm__("ext %0.8b, %1.8b, %2.8b, #%c3" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2) * 4)); \
    __ret; \
})

#define vext_s64(__p0, __p1, __p2) __extension__ ({ \
    int64x1_t __s0 = (__p0); \
    int64x1_t __s1 = (__p1); \
    int64x1_t __ret; \
    __asm__("fmov %d0, %d1" : "=w"(__ret) : "w"(__s0)); \
    __ret; \
})

#define vext_s8(__p0, __p1, __p2) __extension__ ({ \
    int8x8_t __s0 = (__p0); \
    int8x8_t __s1 = (__p1); \
    int8x8_t __ret; \
    __asm__("ext %0.8b, %1.8b, %2.8b, #%c3" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vext_u16(__p0, __p1, __p2) __extension__ ({ \
    uint16x4_t __s0 = (__p0); \
    uint16x4_t __s1 = (__p1); \
    uint16x4_t __ret; \
    __asm__("ext %0.8b, %1.8b, %2.8b, #%c3" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2) * 2)); \
    __ret; \
})

#define vext_u32(__p0, __p1, __p2) __extension__ ({ \
    uint32x2_t __s0 = (__p0); \
    uint32x2_t __s1 = (__p1); \
    uint32x2_t __ret; \
    __asm__("ext %0.8b, %1.8b, %2.8b, #%c3" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2) * 4)); \
    __ret; \
})

#define vext_u64(__p0, __p1, __p2) __extension__ ({ \
    uint64x1_t __s0 = (__p0); \
    uint64x1_t __s1 = (__p1); \
    uint64x1_t __ret; \
    __asm__("fmov %d0, %d1" : "=w"(__ret) : "w"(__s0)); \
    __ret; \
})

#define vextq_f32(__p0, __p1, __p2) __extension__ ({ \
    float32x4_t __s0 = (__p0); \
    float32x4_t __s1 = (__p1); \
    float32x4_t __ret; \
    __asm__("ext %0.16b, %1.16b, %2.16b, #%c3" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2) * 4)); \
    __ret; \
})

#define vextq_f64(__p0, __p1, __p2) __extension__ ({ \
    float64x2_t __s0 = (__p0); \
    float64x2_t __s1 = (__p1); \
    float64x2_t __ret; \
    __asm__("ext %0.16b, %1.16b, %2.16b, #%c3" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2) * 8)); \
    __ret; \
})

#define vextq_p16(__p0, __p1, __p2) __extension__ ({ \
    poly16x8_t __s0 = (__p0); \
    poly16x8_t __s1 = (__p1); \
    poly16x8_t __ret; \
    __asm__("ext %0.16b, %1.16b, %2.16b, #%c3" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2) * 2)); \
    __ret; \
})

#define vextq_p8(__p0, __p1, __p2) __extension__ ({ \
    poly8x16_t __s0 = (__p0); \
    poly8x16_t __s1 = (__p1); \
    poly8x16_t __ret; \
    __asm__("ext %0.16b, %1.16b, %2.16b, #%c3" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vextq_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int32x4_t __ret; \
    __asm__("ext %0.16b, %1.16b, %2.16b, #%c3" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2) * 4)); \
    __ret; \
})

#define vextq_s64(__p0, __p1, __p2) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int64x2_t __s1 = (__p1); \
    int64x2_t __ret; \
    __asm__("ext %0.16b, %1.16b, %2.16b, #%c3" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2) * 8)); \
    __ret; \
})

#define vextq_s8(__p0, __p1, __p2) __extension__ ({ \
    int8x16_t __s0 = (__p0); \
    int8x16_t __s1 = (__p1); \
    int8x16_t __ret; \
    __asm__("ext %0.16b, %1.16b, %2.16b, #%c3" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

__CCC_NEON_FN float32x2_t
vfma_f32(float32x2_t __s0, float32x2_t __s1, float32x2_t __s2)
{
    __asm__("fmla %0.2s, %2.2s, %1.2s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN float64x1_t
vfma_f64(float64x1_t __s0, float64x1_t __s1, float64x1_t __s2)
{
    float64x1_t __ret;
    __asm__("fmadd %d0, %d2, %d3, %d1" : "=w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

#define vfma_lane_f32(__p0, __p1, __p2, __p3) __extension__ ({ \
    float32x2_t __s0 = (__p0); \
    float32x2_t __s1 = (__p1); \
    float32x2_t __s2 = (__p2); \
    __asm__("fmla %0.2s, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vfma_lane_f64(__p0, __p1, __p2, __p3) __extension__ ({ \
    float64x1_t __s0 = (__p0); \
    float64x1_t __s1 = (__p1); \
    float64x1_t __s2 = (__p2); \
    float64x1_t __ret; \
    __asm__("fmadd %d0, %d2, %d3, %d1" : "=w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2)); \
    __ret; \
})

#define vfma_laneq_f32(__p0, __p1, __p2, __p3) __extension__ ({ \
    float32x2_t __s0 = (__p0); \
    float32x2_t __s1 = (__p1); \
    float32x4_t __s2 = (__p2); \
    __asm__("fmla %0.2s, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vfma_laneq_f64(__p0, __p1, __p2, __p3) __extension__ ({ \
    float64x1_t __s0 = (__p0); \
    float64x1_t __s1 = (__p1); \
    float64x2_t __s2 = (__p2); \
    __asm__("fmla %d0, %d1, %2.d[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

__CCC_NEON_FN float32x2_t
vfma_n_f32(float32x2_t __s0, float32x2_t __s1, float32_t __s2)
{
    __asm__("fmla %0.2s, %1.2s, %2.s[0]" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

#define vfmad_lane_f64(__p0, __p1, __p2, __p3) __extension__ ({ \
    float64_t __s0 = (__p0); \
    float64_t __s1 = (__p1); \
    float64x1_t __s2 = (__p2); \
    float64_t __ret; \
    __asm__("fmadd %d0, %d2, %d3, %d1" : "=w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2)); \
    __ret; \
})

#define vfmad_laneq_f64(__p0, __p1, __p2, __p3) __extension__ ({ \
    float64_t __s0 = (__p0); \
    float64_t __s1 = (__p1); \
    float64x2_t __s2 = (__p2); \
    __asm__("fmla %d0, %d1, %2.d[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

__CCC_NEON_FN float32x4_t
vfmaq_f32(float32x4_t __s0, float32x4_t __s1, float32x4_t __s2)
{
    __asm__("fmla %0.4s, %2.4s, %1.4s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN float64x2_t
vfmaq_f64(float64x2_t __s0, float64x2_t __s1, float64x2_t __s2)
{
    __asm__("fmla %0.2d, %2.2d, %1.2d" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

#define vfmaq_lane_f32(__p0, __p1, __p2, __p3) __extension__ ({ \
    float32x4_t __s0 = (__p0); \
    float32x4_t __s1 = (__p1); \
    float32x2_t __s2 = (__p2); \
    __asm__("fmla %0.4s, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vfmaq_lane_f64(__p0, __p1, __p2, __p3) __extension__ ({ \
    float64x2_t __s0 = (__p0); \
    float64x2_t __s1 = (__p1); \
    float64x1_t __s2 = (__p2); \
    __asm__("fmla %0.2d, %1.2d, %2.d[0]" : "+w"(__s0) : "w"(__s1), "w"(__s2)); \
    __s0; \
})

#define vfmaq_laneq_f32(__p0, __p1, __p2, __p3) __extension__ ({ \
    float32x4_t __s0 = (__p0); \
    float32x4_t __s1 = (__p1); \
    float32x4_t __s2 = (__p2); \
    __asm__("fmla %0.4s, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vfmaq_laneq_f64(__p0, __p1, __p2, __p3) __extension__ ({ \
    float64x2_t __s0 = (__p0); \
    float64x2_t __s1 = (__p1); \
    float64x2_t __s2 = (__p2); \
    __asm__("fmla %0.2d, %1.2d, %2.d[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

__CCC_NEON_FN float32x4_t
vfmaq_n_f32(float32x4_t __s0, float32x4_t __s1, float32_t __s2)
{
    __asm__("fmla %0.4s, %1.4s, %2.s[0]" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

#define vfmas_lane_f32(__p0, __p1, __p2, __p3) __extension__ ({ \
    float32_t __s0 = (__p0); \
    float32_t __s1 = (__p1); \
    float32x2_t __s2 = (__p2); \
    float32_t __ret; \
    __asm__("fmov %s0, %s1\n\tfmla %s0, %s2, %3.s[%c4]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2), "i"((__p3))); \
    __ret; \
})

#define vfmas_laneq_f32(__p0, __p1, __p2, __p3) __extension__ ({ \
    float32_t __s0 = (__p0); \
    float32_t __s1 = (__p1); \
    float32x4_t __s2 = (__p2); \
    float32_t __ret; \
    __asm__("fmov %s0, %s1\n\tfmla %s0, %s2, %3.s[%c4]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2), "i"((__p3))); \
    __ret; \
})

__CCC_NEON_FN float32x2_t
vfms_f32(float32x2_t __s0, float32x2_t __s1, float32x2_t __s2)
{
    __asm__("fmls %0.2s, %2.2s, %1.2s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN float64x1_t
vfms_f64(float64x1_t __s0, float64x1_t __s1, float64x1_t __s2)
{
    float64x1_t __ret;
    __asm__("fmsub %d0, %d2, %d3, %d1" : "=w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

#define vfms_lane_f32(__p0, __p1, __p2, __p3) __extension__ ({ \
    float32x2_t __s0 = (__p0); \
    float32x2_t __s1 = (__p1); \
    float32x2_t __s2 = (__p2); \
    __asm__("fmls %0.2s, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vfms_lane_f64(__p0, __p1, __p2, __p3) __extension__ ({ \
    float64x1_t __s0 = (__p0); \
    float64x1_t __s1 = (__p1); \
    float64x1_t __s2 = (__p2); \
    float64x1_t __ret; \
    __asm__("fmsub %d0, %d2, %d3, %d1" : "=w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2)); \
    __ret; \
})

#define vfms_laneq_f32(__p0, __p1, __p2, __p3) __extension__ ({ \
    float32x2_t __s0 = (__p0); \
    float32x2_t __s1 = (__p1); \
    float32x4_t __s2 = (__p2); \
    __asm__("fmls %0.2s, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vfms_laneq_f64(__p0, __p1, __p2, __p3) __extension__ ({ \
    float64x1_t __s0 = (__p0); \
    float64x1_t __s1 = (__p1); \
    float64x2_t __s2 = (__p2); \
    __asm__("fmls %d0, %d1, %2.d[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

__CCC_NEON_FN float32x2_t
vfms_n_f32(float32x2_t __s0, float32x2_t __s1, float32_t __s2)
{
    __asm__("fmls %0.2s, %1.2s, %2.s[0]" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

#define vfmsd_lane_f64(__p0, __p1, __p2, __p3) __extension__ ({ \
    float64_t __s0 = (__p0); \
    float64_t __s1 = (__p1); \
    float64x1_t __s2 = (__p2); \
    float64_t __ret; \
    __asm__("fmsub %d0, %d2, %d3, %d1" : "=w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2)); \
    __ret; \
})

#define vfmsd_laneq_f64(__p0, __p1, __p2, __p3) __extension__ ({ \
    float64_t __s0 = (__p0); \
    float64_t __s1 = (__p1); \
    float64x2_t __s2 = (__p2); \
    __asm__("fmls %d0, %d1, %2.d[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

__CCC_NEON_FN float32x4_t
vfmsq_f32(float32x4_t __s0, float32x4_t __s1, float32x4_t __s2)
{
    __asm__("fmls %0.4s, %2.4s, %1.4s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN float64x2_t
vfmsq_f64(float64x2_t __s0, float64x2_t __s1, float64x2_t __s2)
{
    __asm__("fmls %0.2d, %2.2d, %1.2d" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

#define vfmsq_lane_f32(__p0, __p1, __p2, __p3) __extension__ ({ \
    float32x4_t __s0 = (__p0); \
    float32x4_t __s1 = (__p1); \
    float32x2_t __s2 = (__p2); \
    __asm__("fmls %0.4s, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vfmsq_lane_f64(__p0, __p1, __p2, __p3) __extension__ ({ \
    float64x2_t __s0 = (__p0); \
    float64x2_t __s1 = (__p1); \
    float64x1_t __s2 = (__p2); \
    __asm__("fmls %0.2d, %1.2d, %2.d[0]" : "+w"(__s0) : "w"(__s1), "w"(__s2)); \
    __s0; \
})

#define vfmsq_laneq_f32(__p0, __p1, __p2, __p3) __extension__ ({ \
    float32x4_t __s0 = (__p0); \
    float32x4_t __s1 = (__p1); \
    float32x4_t __s2 = (__p2); \
    __asm__("fmls %0.4s, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vfmsq_laneq_f64(__p0, __p1, __p2, __p3) __extension__ ({ \
    float64x2_t __s0 = (__p0); \
    float64x2_t __s1 = (__p1); \
    float64x2_t __s2 = (__p2); \
    __asm__("fmls %0.2d, %1.2d, %2.d[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

__CCC_NEON_FN float32x4_t
vfmsq_n_f32(float32x4_t __s0, float32x4_t __s1, float32_t __s2)
{
    __asm__("fmls %0.4s, %1.4s, %2.s[0]" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

#define vfmss_lane_f32(__p0, __p1, __p2, __p3) __extension__ ({ \
    float32_t __s0 = (__p0); \
    float32_t __s1 = (__p1); \
    float32x2_t __s2 = (__p2); \
    float32_t __ret; \
    __asm__("fmov %s0, %s1\n\tfmls %s0, %s2, %3.s[%c4]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2), "i"((__p3))); \
    __ret; \
})

#define vfmss_laneq_f32(__p0, __p1, __p2, __p3) __extension__ ({ \
    float32_t __s0 = (__p0); \
    float32_t __s1 = (__p1); \
    float32x4_t __s2 = (__p2); \
    float32_t __ret; \
    __asm__("fmov %s0, %s1\n\tfmls %s0, %s2, %3.s[%c4]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2), "i"((__p3))); \
    __ret; \
})

__CCC_NEON_FN float64x1_t
vget_high_f64(float64x2_t __s0)
{
    float64x1_t __ret;
    __asm__("ext %0.16b, %1.16b, %1.16b, #8" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN poly16x4_t
vget_high_p16(poly16x8_t __s0)
{
    poly16x4_t __ret;
    __asm__("ext %0.16b, %1.16b, %1.16b, #8" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN poly64x1_t
vget_high_p64(poly64x2_t __s0)
{
    poly64x1_t __ret;
    __asm__("ext %0.16b, %1.16b, %1.16b, #8" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vget_high_p8(poly8x16_t __s0)
{
    poly8x8_t __ret;
    __asm__("ext %0.16b, %1.16b, %1.16b, #8" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vget_high_s16(int16x8_t __s0)
{
    int16x4_t __ret;
    __asm__("ext %0.16b, %1.16b, %1.16b, #8" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vget_high_s32(int32x4_t __s0)
{
    int32x2_t __ret;
    __asm__("ext %0.16b, %1.16b, %1.16b, #8" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64x1_t
vget_high_s64(int64x2_t __s0)
{
    int64x1_t __ret;
    __asm__("ext %0.16b, %1.16b, %1.16b, #8" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x1_t
vget_low_f64(float64x2_t __s0)
{
    float64x1_t __ret;
    __asm__("mov %0.16b, %1.16b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN poly16x4_t
vget_low_p16(poly16x8_t __s0)
{
    poly16x4_t __ret;
    __asm__("mov %0.16b, %1.16b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vget_low_p8(poly8x16_t __s0)
{
    poly8x8_t __ret;
    __asm__("mov %0.16b, %1.16b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vget_low_s16(int16x8_t __s0)
{
    int16x4_t __ret;
    __asm__("mov %0.16b, %1.16b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vget_low_s32(int32x4_t __s0)
{
    int32x2_t __ret;
    __asm__("mov %0.16b, %1.16b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64x1_t
vget_low_s64(int64x2_t __s0)
{
    int64x1_t __ret;
    __asm__("mov %0.16b, %1.16b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vhadd_s16(int16x4_t __s0, int16x4_t __s1)
{
    int16x4_t __ret;
    __asm__("shadd %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vhadd_s32(int32x2_t __s0, int32x2_t __s1)
{
    int32x2_t __ret;
    __asm__("shadd %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vhadd_s8(int8x8_t __s0, int8x8_t __s1)
{
    int8x8_t __ret;
    __asm__("shadd %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vhadd_u16(uint16x4_t __s0, uint16x4_t __s1)
{
    uint16x4_t __ret;
    __asm__("uhadd %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vhadd_u32(uint32x2_t __s0, uint32x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("uhadd %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vhaddq_s16(int16x8_t __s0, int16x8_t __s1)
{
    int16x8_t __ret;
    __asm__("shadd %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vhaddq_s32(int32x4_t __s0, int32x4_t __s1)
{
    int32x4_t __ret;
    __asm__("shadd %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vhaddq_s8(int8x16_t __s0, int8x16_t __s1)
{
    int8x16_t __ret;
    __asm__("shadd %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vhaddq_u16(uint16x8_t __s0, uint16x8_t __s1)
{
    uint16x8_t __ret;
    __asm__("uhadd %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vhaddq_u32(uint32x4_t __s0, uint32x4_t __s1)
{
    uint32x4_t __ret;
    __asm__("uhadd %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vhaddq_u8(uint8x16_t __s0, uint8x16_t __s1)
{
    uint8x16_t __ret;
    __asm__("uhadd %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vhsub_s16(int16x4_t __s0, int16x4_t __s1)
{
    int16x4_t __ret;
    __asm__("shsub %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vhsub_s32(int32x2_t __s0, int32x2_t __s1)
{
    int32x2_t __ret;
    __asm__("shsub %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vhsub_s8(int8x8_t __s0, int8x8_t __s1)
{
    int8x8_t __ret;
    __asm__("shsub %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vhsub_u16(uint16x4_t __s0, uint16x4_t __s1)
{
    uint16x4_t __ret;
    __asm__("uhsub %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vhsub_u32(uint32x2_t __s0, uint32x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("uhsub %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vhsub_u8(uint8x8_t __s0, uint8x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("uhsub %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vhsubq_s16(int16x8_t __s0, int16x8_t __s1)
{
    int16x8_t __ret;
    __asm__("shsub %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vhsubq_s32(int32x4_t __s0, int32x4_t __s1)
{
    int32x4_t __ret;
    __asm__("shsub %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vhsubq_s8(int8x16_t __s0, int8x16_t __s1)
{
    int8x16_t __ret;
    __asm__("shsub %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vhsubq_u16(uint16x8_t __s0, uint16x8_t __s1)
{
    uint16x8_t __ret;
    __asm__("uhsub %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vhsubq_u32(uint32x4_t __s0, uint32x4_t __s1)
{
    uint32x4_t __ret;
    __asm__("uhsub %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vhsubq_u8(uint8x16_t __s0, uint8x16_t __s1)
{
    uint8x16_t __ret;
    __asm__("uhsub %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32x2_t
vld1_dup_f32(const float32_t *__s0)
{
    float32x2_t __ret;
    __asm__("ld1r { %0.2s }, [%1]" : "=w"(__ret) : "r"(__s0) : "memory");
    return __ret;
}

__CCC_NEON_FN float64x1_t
vld1_dup_f64(const float64_t *__s0)
{
    float64x1_t __ret;
    __asm__("ldr %d0, [%1]" : "=w"(__ret) : "r"(__s0) : "memory");
    return __ret;
}

__CCC_NEON_FN poly16x4_t
vld1_dup_p16(const poly16_t *__s0)
{
    poly16x4_t __ret;
    __asm__("ld1r { %0.4h }, [%1]" : "=w"(__ret) : "r"(__s0) : "memory");
    return __ret;
}

__CCC_NEON_FN poly64x1_t
vld1_dup_p64(const poly64_t *__s0)
{
    poly64x1_t __ret;
    __asm__("ldr %d0, [%1]" : "=w"(__ret) : "r"(__s0) : "memory");
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vld1_dup_p8(const poly8_t *__s0)
{
    poly8x8_t __ret;
    __asm__("ld1r { %0.8b }, [%1]" : "=w"(__ret) : "r"(__s0) : "memory");
    return __ret;
}

__CCC_NEON_FN int16x4_t
vld1_dup_s16(const int16_t *__s0)
{
    int16x4_t __ret;
    __asm__("ld1r { %0.4h }, [%1]" : "=w"(__ret) : "r"(__s0) : "memory");
    return __ret;
}

__CCC_NEON_FN int32x2_t
vld1_dup_s32(const int32_t *__s0)
{
    int32x2_t __ret;
    __asm__("ld1r { %0.2s }, [%1]" : "=w"(__ret) : "r"(__s0) : "memory");
    return __ret;
}

__CCC_NEON_FN int64x1_t
vld1_dup_s64(const int64_t *__s0)
{
    int64x1_t __ret;
    __asm__("ldr %d0, [%1]" : "=w"(__ret) : "r"(__s0) : "memory");
    return __ret;
}

__CCC_NEON_FN int8x8_t
vld1_dup_s8(const int8_t *__s0)
{
    int8x8_t __ret;
    __asm__("ld1r { %0.8b }, [%1]" : "=w"(__ret) : "r"(__s0) : "memory");
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vld1_dup_u16(const uint16_t *__s0)
{
    uint16x4_t __ret;
    __asm__("ld1r { %0.4h }, [%1]" : "=w"(__ret) : "r"(__s0) : "memory");
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vld1_dup_u32(const uint32_t *__s0)
{
    uint32x2_t __ret;
    __asm__("ld1r { %0.2s }, [%1]" : "=w"(__ret) : "r"(__s0) : "memory");
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vld1_dup_u64(const uint64_t *__s0)
{
    uint64x1_t __ret;
    __asm__("ldr %d0, [%1]" : "=w"(__ret) : "r"(__s0) : "memory");
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vld1_dup_u8(const uint8_t *__s0)
{
    uint8x8_t __ret;
    __asm__("ld1r { %0.8b }, [%1]" : "=w"(__ret) : "r"(__s0) : "memory");
    return __ret;
}

#define vld1_lane_f32(__p0, __p1, __p2) __extension__ ({ \
    const float32_t * __s0 = (__p0); \
    float32x2_t __s1 = (__p1); \
    __asm__("ld1 { %0.s }[%c2], [%1]" : "+w"(__s1) : "r"(__s0), "i"((__p2)) : "memory"); \
    __s1; \
})

#define vld1_lane_f64(__p0, __p1, __p2) __extension__ ({ \
    const float64_t * __s0 = (__p0); \
    float64x1_t __s1 = (__p1); \
    float64x1_t __ret; \
    __asm__("ldr %d0, [%1]" : "=w"(__ret) : "r"(__s0) : "memory"); \
    __ret; \
})

#define vld1_lane_p16(__p0, __p1, __p2) __extension__ ({ \
    const poly16_t * __s0 = (__p0); \
    poly16x4_t __s1 = (__p1); \
    __asm__("ld1 { %0.h }[%c2], [%1]" : "+w"(__s1) : "r"(__s0), "i"((__p2)) : "memory"); \
    __s1; \
})

#define vld1_lane_p64(__p0, __p1, __p2) __extension__ ({ \
    const poly64_t * __s0 = (__p0); \
    poly64x1_t __s1 = (__p1); \
    poly64x1_t __ret; \
    __asm__("ldr %d0, [%1]" : "=w"(__ret) : "r"(__s0) : "memory"); \
    __ret; \
})

#define vld1_lane_p8(__p0, __p1, __p2) __extension__ ({ \
    const poly8_t * __s0 = (__p0); \
    poly8x8_t __s1 = (__p1); \
    __asm__("ld1 { %0.b }[%c2], [%1]" : "+w"(__s1) : "r"(__s0), "i"((__p2)) : "memory"); \
    __s1; \
})

#define vld1_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    const int16_t * __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    __asm__("ld1 { %0.h }[%c2], [%1]" : "+w"(__s1) : "r"(__s0), "i"((__p2)) : "memory"); \
    __s1; \
})

#define vld1_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    const int32_t * __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    __asm__("ld1 { %0.s }[%c2], [%1]" : "+w"(__s1) : "r"(__s0), "i"((__p2)) : "memory"); \
    __s1; \
})

#define vld1_lane_s64(__p0, __p1, __p2) __extension__ ({ \
    const int64_t * __s0 = (__p0); \
    int64x1_t __s1 = (__p1); \
    int64x1_t __ret; \
    __asm__("ldr %d0, [%1]" : "=w"(__ret) : "r"(__s0) : "memory"); \
    __ret; \
})

#define vld1_lane_s8(__p0, __p1, __p2) __extension__ ({ \
    const int8_t * __s0 = (__p0); \
    int8x8_t __s1 = (__p1); \
    __asm__("ld1 { %0.b }[%c2], [%1]" : "+w"(__s1) : "r"(__s0), "i"((__p2)) : "memory"); \
    __s1; \
})

#define vld1_lane_u16(__p0, __p1, __p2) __extension__ ({ \
    const uint16_t * __s0 = (__p0); \
    uint16x4_t __s1 = (__p1); \
    __asm__("ld1 { %0.h }[%c2], [%1]" : "+w"(__s1) : "r"(__s0), "i"((__p2)) : "memory"); \
    __s1; \
})

#define vld1_lane_u32(__p0, __p1, __p2) __extension__ ({ \
    const uint32_t * __s0 = (__p0); \
    uint32x2_t __s1 = (__p1); \
    __asm__("ld1 { %0.s }[%c2], [%1]" : "+w"(__s1) : "r"(__s0), "i"((__p2)) : "memory"); \
    __s1; \
})

#define vld1_lane_u64(__p0, __p1, __p2) __extension__ ({ \
    const uint64_t * __s0 = (__p0); \
    uint64x1_t __s1 = (__p1); \
    uint64x1_t __ret; \
    __asm__("ldr %d0, [%1]" : "=w"(__ret) : "r"(__s0) : "memory"); \
    __ret; \
})

#define vld1_lane_u8(__p0, __p1, __p2) __extension__ ({ \
    const uint8_t * __s0 = (__p0); \
    uint8x8_t __s1 = (__p1); \
    __asm__("ld1 { %0.b }[%c2], [%1]" : "+w"(__s1) : "r"(__s0), "i"((__p2)) : "memory"); \
    __s1; \
})

__CCC_NEON_FN float32x4_t
vld1q_dup_f32(const float32_t *__s0)
{
    float32x4_t __ret;
    __asm__("ld1r { %0.4s }, [%1]" : "=w"(__ret) : "r"(__s0) : "memory");
    return __ret;
}

__CCC_NEON_FN float64x2_t
vld1q_dup_f64(const float64_t *__s0)
{
    float64x2_t __ret;
    __asm__("ld1r { %0.2d }, [%1]" : "=w"(__ret) : "r"(__s0) : "memory");
    return __ret;
}

__CCC_NEON_FN poly16x8_t
vld1q_dup_p16(const poly16_t *__s0)
{
    poly16x8_t __ret;
    __asm__("ld1r { %0.8h }, [%1]" : "=w"(__ret) : "r"(__s0) : "memory");
    return __ret;
}

__CCC_NEON_FN poly64x2_t
vld1q_dup_p64(const poly64_t *__s0)
{
    poly64x2_t __ret;
    __asm__("ld1r { %0.2d }, [%1]" : "=w"(__ret) : "r"(__s0) : "memory");
    return __ret;
}

__CCC_NEON_FN poly8x16_t
vld1q_dup_p8(const poly8_t *__s0)
{
    poly8x16_t __ret;
    __asm__("ld1r { %0.16b }, [%1]" : "=w"(__ret) : "r"(__s0) : "memory");
    return __ret;
}

__CCC_NEON_FN int16x8_t
vld1q_dup_s16(const int16_t *__s0)
{
    int16x8_t __ret;
    __asm__("ld1r { %0.8h }, [%1]" : "=w"(__ret) : "r"(__s0) : "memory");
    return __ret;
}

__CCC_NEON_FN int32x4_t
vld1q_dup_s32(const int32_t *__s0)
{
    int32x4_t __ret;
    __asm__("ld1r { %0.4s }, [%1]" : "=w"(__ret) : "r"(__s0) : "memory");
    return __ret;
}

__CCC_NEON_FN int64x2_t
vld1q_dup_s64(const int64_t *__s0)
{
    int64x2_t __ret;
    __asm__("ld1r { %0.2d }, [%1]" : "=w"(__ret) : "r"(__s0) : "memory");
    return __ret;
}

__CCC_NEON_FN int8x16_t
vld1q_dup_s8(const int8_t *__s0)
{
    int8x16_t __ret;
    __asm__("ld1r { %0.16b }, [%1]" : "=w"(__ret) : "r"(__s0) : "memory");
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vld1q_dup_u16(const uint16_t *__s0)
{
    uint16x8_t __ret;
    __asm__("ld1r { %0.8h }, [%1]" : "=w"(__ret) : "r"(__s0) : "memory");
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vld1q_dup_u64(const uint64_t *__s0)
{
    uint64x2_t __ret;
    __asm__("ld1r { %0.2d }, [%1]" : "=w"(__ret) : "r"(__s0) : "memory");
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vld1q_dup_u8(const uint8_t *__s0)
{
    uint8x16_t __ret;
    __asm__("ld1r { %0.16b }, [%1]" : "=w"(__ret) : "r"(__s0) : "memory");
    return __ret;
}

#define vld1q_lane_f32(__p0, __p1, __p2) __extension__ ({ \
    const float32_t * __s0 = (__p0); \
    float32x4_t __s1 = (__p1); \
    __asm__("ld1 { %0.s }[%c2], [%1]" : "+w"(__s1) : "r"(__s0), "i"((__p2)) : "memory"); \
    __s1; \
})

#define vld1q_lane_f64(__p0, __p1, __p2) __extension__ ({ \
    const float64_t * __s0 = (__p0); \
    float64x2_t __s1 = (__p1); \
    __asm__("ld1 { %0.d }[%c2], [%1]" : "+w"(__s1) : "r"(__s0), "i"((__p2)) : "memory"); \
    __s1; \
})

#define vld1q_lane_p16(__p0, __p1, __p2) __extension__ ({ \
    const poly16_t * __s0 = (__p0); \
    poly16x8_t __s1 = (__p1); \
    __asm__("ld1 { %0.h }[%c2], [%1]" : "+w"(__s1) : "r"(__s0), "i"((__p2)) : "memory"); \
    __s1; \
})

#define vld1q_lane_p64(__p0, __p1, __p2) __extension__ ({ \
    const poly64_t * __s0 = (__p0); \
    poly64x2_t __s1 = (__p1); \
    __asm__("ld1 { %0.d }[%c2], [%1]" : "+w"(__s1) : "r"(__s0), "i"((__p2)) : "memory"); \
    __s1; \
})

#define vld1q_lane_p8(__p0, __p1, __p2) __extension__ ({ \
    const poly8_t * __s0 = (__p0); \
    poly8x16_t __s1 = (__p1); \
    __asm__("ld1 { %0.b }[%c2], [%1]" : "+w"(__s1) : "r"(__s0), "i"((__p2)) : "memory"); \
    __s1; \
})

#define vld1q_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    const int16_t * __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    __asm__("ld1 { %0.h }[%c2], [%1]" : "+w"(__s1) : "r"(__s0), "i"((__p2)) : "memory"); \
    __s1; \
})

#define vld1q_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    const int32_t * __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    __asm__("ld1 { %0.s }[%c2], [%1]" : "+w"(__s1) : "r"(__s0), "i"((__p2)) : "memory"); \
    __s1; \
})

#define vld1q_lane_s64(__p0, __p1, __p2) __extension__ ({ \
    const int64_t * __s0 = (__p0); \
    int64x2_t __s1 = (__p1); \
    __asm__("ld1 { %0.d }[%c2], [%1]" : "+w"(__s1) : "r"(__s0), "i"((__p2)) : "memory"); \
    __s1; \
})

#define vld1q_lane_s8(__p0, __p1, __p2) __extension__ ({ \
    const int8_t * __s0 = (__p0); \
    int8x16_t __s1 = (__p1); \
    __asm__("ld1 { %0.b }[%c2], [%1]" : "+w"(__s1) : "r"(__s0), "i"((__p2)) : "memory"); \
    __s1; \
})

#define vld1q_lane_u16(__p0, __p1, __p2) __extension__ ({ \
    const uint16_t * __s0 = (__p0); \
    uint16x8_t __s1 = (__p1); \
    __asm__("ld1 { %0.h }[%c2], [%1]" : "+w"(__s1) : "r"(__s0), "i"((__p2)) : "memory"); \
    __s1; \
})

#define vld1q_lane_u64(__p0, __p1, __p2) __extension__ ({ \
    const uint64_t * __s0 = (__p0); \
    uint64x2_t __s1 = (__p1); \
    __asm__("ld1 { %0.d }[%c2], [%1]" : "+w"(__s1) : "r"(__s0), "i"((__p2)) : "memory"); \
    __s1; \
})

#define vld1q_lane_u8(__p0, __p1, __p2) __extension__ ({ \
    const uint8_t * __s0 = (__p0); \
    uint8x16_t __s1 = (__p1); \
    __asm__("ld1 { %0.b }[%c2], [%1]" : "+w"(__s1) : "r"(__s0), "i"((__p2)) : "memory"); \
    __s1; \
})

__CCC_NEON_FN float32x2x2_t
vld2_dup_f32(const float32_t *__s0)
{
    float32x2x2_t __ret;
    float32x2_t __ret_0;
    float32x2_t __ret_1;
    __asm__("ld2r { v16.2s, v17.2s }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN float64x1x2_t
vld2_dup_f64(const float64_t *__s0)
{
    float64x1x2_t __ret;
    float64x1_t __ret_0;
    float64x1_t __ret_1;
    __asm__("ld2r { v16.1d, v17.1d }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN poly16x4x2_t
vld2_dup_p16(const poly16_t *__s0)
{
    poly16x4x2_t __ret;
    poly16x4_t __ret_0;
    poly16x4_t __ret_1;
    __asm__("ld2r { v16.4h, v17.4h }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN poly64x1x2_t
vld2_dup_p64(const poly64_t *__s0)
{
    poly64x1x2_t __ret;
    poly64x1_t __ret_0;
    poly64x1_t __ret_1;
    __asm__("ld2r { v16.1d, v17.1d }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN poly8x8x2_t
vld2_dup_p8(const poly8_t *__s0)
{
    poly8x8x2_t __ret;
    poly8x8_t __ret_0;
    poly8x8_t __ret_1;
    __asm__("ld2r { v16.8b, v17.8b }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN int16x4x2_t
vld2_dup_s16(const int16_t *__s0)
{
    int16x4x2_t __ret;
    int16x4_t __ret_0;
    int16x4_t __ret_1;
    __asm__("ld2r { v16.4h, v17.4h }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN int32x2x2_t
vld2_dup_s32(const int32_t *__s0)
{
    int32x2x2_t __ret;
    int32x2_t __ret_0;
    int32x2_t __ret_1;
    __asm__("ld2r { v16.2s, v17.2s }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN int64x1x2_t
vld2_dup_s64(const int64_t *__s0)
{
    int64x1x2_t __ret;
    int64x1_t __ret_0;
    int64x1_t __ret_1;
    __asm__("ld2r { v16.1d, v17.1d }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN int8x8x2_t
vld2_dup_s8(const int8_t *__s0)
{
    int8x8x2_t __ret;
    int8x8_t __ret_0;
    int8x8_t __ret_1;
    __asm__("ld2r { v16.8b, v17.8b }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN uint16x4x2_t
vld2_dup_u16(const uint16_t *__s0)
{
    uint16x4x2_t __ret;
    uint16x4_t __ret_0;
    uint16x4_t __ret_1;
    __asm__("ld2r { v16.4h, v17.4h }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN uint32x2x2_t
vld2_dup_u32(const uint32_t *__s0)
{
    uint32x2x2_t __ret;
    uint32x2_t __ret_0;
    uint32x2_t __ret_1;
    __asm__("ld2r { v16.2s, v17.2s }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN uint64x1x2_t
vld2_dup_u64(const uint64_t *__s0)
{
    uint64x1x2_t __ret;
    uint64x1_t __ret_0;
    uint64x1_t __ret_1;
    __asm__("ld2r { v16.1d, v17.1d }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN uint8x8x2_t
vld2_dup_u8(const uint8_t *__s0)
{
    uint8x8x2_t __ret;
    uint8x8_t __ret_0;
    uint8x8_t __ret_1;
    __asm__("ld2r { v16.8b, v17.8b }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN float32x2x2_t
vld2_f32(const float32_t *__s0)
{
    float32x2x2_t __ret;
    float32x2_t __ret_0;
    float32x2_t __ret_1;
    __asm__("ld2 { v16.2s, v17.2s }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN float64x1x2_t
vld2_f64(const float64_t *__s0)
{
    float64x1x2_t __ret;
    float64x1_t __ret_0;
    float64x1_t __ret_1;
    __asm__("ld1 { v16.1d, v17.1d }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

#define vld2_lane_f32(__p0, __p1, __p2) __extension__ ({ \
    const float32_t * __s0 = (__p0); \
    float32x2x2_t __s1 = (__p1); \
    float32x2x2_t __ret; \
    float32x2_t __s1_0 = __s1.val[0]; \
    float32x2_t __s1_1 = __s1.val[1]; \
    float32x2_t __ret_0; \
    float32x2_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.s, v17.s }[%c5], [%4]\n\tfmov %d0, d16\n\tfmov %d1, d17" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

#define vld2_lane_f64(__p0, __p1, __p2) __extension__ ({ \
    const float64_t * __s0 = (__p0); \
    float64x1x2_t __s1 = (__p1); \
    float64x1x2_t __ret; \
    float64x1_t __s1_0 = __s1.val[0]; \
    float64x1_t __s1_1 = __s1.val[1]; \
    float64x1_t __ret_0; \
    float64x1_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.d, v17.d }[0], [%4]\n\tfmov %d0, d16\n\tfmov %d1, d17" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

#define vld2_lane_p16(__p0, __p1, __p2) __extension__ ({ \
    const poly16_t * __s0 = (__p0); \
    poly16x4x2_t __s1 = (__p1); \
    poly16x4x2_t __ret; \
    poly16x4_t __s1_0 = __s1.val[0]; \
    poly16x4_t __s1_1 = __s1.val[1]; \
    poly16x4_t __ret_0; \
    poly16x4_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.h, v17.h }[%c5], [%4]\n\tfmov %d0, d16\n\tfmov %d1, d17" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

#define vld2_lane_p64(__p0, __p1, __p2) __extension__ ({ \
    const poly64_t * __s0 = (__p0); \
    poly64x1x2_t __s1 = (__p1); \
    poly64x1x2_t __ret; \
    poly64x1_t __s1_0 = __s1.val[0]; \
    poly64x1_t __s1_1 = __s1.val[1]; \
    poly64x1_t __ret_0; \
    poly64x1_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.d, v17.d }[0], [%4]\n\tfmov %d0, d16\n\tfmov %d1, d17" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

#define vld2_lane_p8(__p0, __p1, __p2) __extension__ ({ \
    const poly8_t * __s0 = (__p0); \
    poly8x8x2_t __s1 = (__p1); \
    poly8x8x2_t __ret; \
    poly8x8_t __s1_0 = __s1.val[0]; \
    poly8x8_t __s1_1 = __s1.val[1]; \
    poly8x8_t __ret_0; \
    poly8x8_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.b, v17.b }[%c5], [%4]\n\tfmov %d0, d16\n\tfmov %d1, d17" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

#define vld2_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    const int16_t * __s0 = (__p0); \
    int16x4x2_t __s1 = (__p1); \
    int16x4x2_t __ret; \
    int16x4_t __s1_0 = __s1.val[0]; \
    int16x4_t __s1_1 = __s1.val[1]; \
    int16x4_t __ret_0; \
    int16x4_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.h, v17.h }[%c5], [%4]\n\tfmov %d0, d16\n\tfmov %d1, d17" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

#define vld2_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    const int32_t * __s0 = (__p0); \
    int32x2x2_t __s1 = (__p1); \
    int32x2x2_t __ret; \
    int32x2_t __s1_0 = __s1.val[0]; \
    int32x2_t __s1_1 = __s1.val[1]; \
    int32x2_t __ret_0; \
    int32x2_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.s, v17.s }[%c5], [%4]\n\tfmov %d0, d16\n\tfmov %d1, d17" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

#define vld2_lane_s64(__p0, __p1, __p2) __extension__ ({ \
    const int64_t * __s0 = (__p0); \
    int64x1x2_t __s1 = (__p1); \
    int64x1x2_t __ret; \
    int64x1_t __s1_0 = __s1.val[0]; \
    int64x1_t __s1_1 = __s1.val[1]; \
    int64x1_t __ret_0; \
    int64x1_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.d, v17.d }[0], [%4]\n\tfmov %d0, d16\n\tfmov %d1, d17" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

#define vld2_lane_s8(__p0, __p1, __p2) __extension__ ({ \
    const int8_t * __s0 = (__p0); \
    int8x8x2_t __s1 = (__p1); \
    int8x8x2_t __ret; \
    int8x8_t __s1_0 = __s1.val[0]; \
    int8x8_t __s1_1 = __s1.val[1]; \
    int8x8_t __ret_0; \
    int8x8_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.b, v17.b }[%c5], [%4]\n\tfmov %d0, d16\n\tfmov %d1, d17" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

#define vld2_lane_u16(__p0, __p1, __p2) __extension__ ({ \
    const uint16_t * __s0 = (__p0); \
    uint16x4x2_t __s1 = (__p1); \
    uint16x4x2_t __ret; \
    uint16x4_t __s1_0 = __s1.val[0]; \
    uint16x4_t __s1_1 = __s1.val[1]; \
    uint16x4_t __ret_0; \
    uint16x4_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.h, v17.h }[%c5], [%4]\n\tfmov %d0, d16\n\tfmov %d1, d17" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

#define vld2_lane_u32(__p0, __p1, __p2) __extension__ ({ \
    const uint32_t * __s0 = (__p0); \
    uint32x2x2_t __s1 = (__p1); \
    uint32x2x2_t __ret; \
    uint32x2_t __s1_0 = __s1.val[0]; \
    uint32x2_t __s1_1 = __s1.val[1]; \
    uint32x2_t __ret_0; \
    uint32x2_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.s, v17.s }[%c5], [%4]\n\tfmov %d0, d16\n\tfmov %d1, d17" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

#define vld2_lane_u64(__p0, __p1, __p2) __extension__ ({ \
    const uint64_t * __s0 = (__p0); \
    uint64x1x2_t __s1 = (__p1); \
    uint64x1x2_t __ret; \
    uint64x1_t __s1_0 = __s1.val[0]; \
    uint64x1_t __s1_1 = __s1.val[1]; \
    uint64x1_t __ret_0; \
    uint64x1_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.d, v17.d }[0], [%4]\n\tfmov %d0, d16\n\tfmov %d1, d17" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

#define vld2_lane_u8(__p0, __p1, __p2) __extension__ ({ \
    const uint8_t * __s0 = (__p0); \
    uint8x8x2_t __s1 = (__p1); \
    uint8x8x2_t __ret; \
    uint8x8_t __s1_0 = __s1.val[0]; \
    uint8x8_t __s1_1 = __s1.val[1]; \
    uint8x8_t __ret_0; \
    uint8x8_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.b, v17.b }[%c5], [%4]\n\tfmov %d0, d16\n\tfmov %d1, d17" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

__CCC_NEON_FN poly16x4x2_t
vld2_p16(const poly16_t *__s0)
{
    poly16x4x2_t __ret;
    poly16x4_t __ret_0;
    poly16x4_t __ret_1;
    __asm__("ld2 { v16.4h, v17.4h }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN poly64x1x2_t
vld2_p64(const poly64_t *__s0)
{
    poly64x1x2_t __ret;
    poly64x1_t __ret_0;
    poly64x1_t __ret_1;
    __asm__("ld1 { v16.1d, v17.1d }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN poly8x8x2_t
vld2_p8(const poly8_t *__s0)
{
    poly8x8x2_t __ret;
    poly8x8_t __ret_0;
    poly8x8_t __ret_1;
    __asm__("ld2 { v16.8b, v17.8b }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN int16x4x2_t
vld2_s16(const int16_t *__s0)
{
    int16x4x2_t __ret;
    int16x4_t __ret_0;
    int16x4_t __ret_1;
    __asm__("ld2 { v16.4h, v17.4h }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN int32x2x2_t
vld2_s32(const int32_t *__s0)
{
    int32x2x2_t __ret;
    int32x2_t __ret_0;
    int32x2_t __ret_1;
    __asm__("ld2 { v16.2s, v17.2s }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN int64x1x2_t
vld2_s64(const int64_t *__s0)
{
    int64x1x2_t __ret;
    int64x1_t __ret_0;
    int64x1_t __ret_1;
    __asm__("ld1 { v16.1d, v17.1d }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN int8x8x2_t
vld2_s8(const int8_t *__s0)
{
    int8x8x2_t __ret;
    int8x8_t __ret_0;
    int8x8_t __ret_1;
    __asm__("ld2 { v16.8b, v17.8b }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN uint16x4x2_t
vld2_u16(const uint16_t *__s0)
{
    uint16x4x2_t __ret;
    uint16x4_t __ret_0;
    uint16x4_t __ret_1;
    __asm__("ld2 { v16.4h, v17.4h }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN uint32x2x2_t
vld2_u32(const uint32_t *__s0)
{
    uint32x2x2_t __ret;
    uint32x2_t __ret_0;
    uint32x2_t __ret_1;
    __asm__("ld2 { v16.2s, v17.2s }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN uint64x1x2_t
vld2_u64(const uint64_t *__s0)
{
    uint64x1x2_t __ret;
    uint64x1_t __ret_0;
    uint64x1_t __ret_1;
    __asm__("ld1 { v16.1d, v17.1d }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN uint8x8x2_t
vld2_u8(const uint8_t *__s0)
{
    uint8x8x2_t __ret;
    uint8x8_t __ret_0;
    uint8x8_t __ret_1;
    __asm__("ld2 { v16.8b, v17.8b }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN float32x4x2_t
vld2q_dup_f32(const float32_t *__s0)
{
    float32x4x2_t __ret;
    float32x4_t __ret_0;
    float32x4_t __ret_1;
    __asm__("ld2r { v16.4s, v17.4s }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN float64x2x2_t
vld2q_dup_f64(const float64_t *__s0)
{
    float64x2x2_t __ret;
    float64x2_t __ret_0;
    float64x2_t __ret_1;
    __asm__("ld2r { v16.2d, v17.2d }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN poly16x8x2_t
vld2q_dup_p16(const poly16_t *__s0)
{
    poly16x8x2_t __ret;
    poly16x8_t __ret_0;
    poly16x8_t __ret_1;
    __asm__("ld2r { v16.8h, v17.8h }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN poly64x2x2_t
vld2q_dup_p64(const poly64_t *__s0)
{
    poly64x2x2_t __ret;
    poly64x2_t __ret_0;
    poly64x2_t __ret_1;
    __asm__("ld2r { v16.2d, v17.2d }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN poly8x16x2_t
vld2q_dup_p8(const poly8_t *__s0)
{
    poly8x16x2_t __ret;
    poly8x16_t __ret_0;
    poly8x16_t __ret_1;
    __asm__("ld2r { v16.16b, v17.16b }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN int16x8x2_t
vld2q_dup_s16(const int16_t *__s0)
{
    int16x8x2_t __ret;
    int16x8_t __ret_0;
    int16x8_t __ret_1;
    __asm__("ld2r { v16.8h, v17.8h }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN int32x4x2_t
vld2q_dup_s32(const int32_t *__s0)
{
    int32x4x2_t __ret;
    int32x4_t __ret_0;
    int32x4_t __ret_1;
    __asm__("ld2r { v16.4s, v17.4s }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN int64x2x2_t
vld2q_dup_s64(const int64_t *__s0)
{
    int64x2x2_t __ret;
    int64x2_t __ret_0;
    int64x2_t __ret_1;
    __asm__("ld2r { v16.2d, v17.2d }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN int8x16x2_t
vld2q_dup_s8(const int8_t *__s0)
{
    int8x16x2_t __ret;
    int8x16_t __ret_0;
    int8x16_t __ret_1;
    __asm__("ld2r { v16.16b, v17.16b }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN uint16x8x2_t
vld2q_dup_u16(const uint16_t *__s0)
{
    uint16x8x2_t __ret;
    uint16x8_t __ret_0;
    uint16x8_t __ret_1;
    __asm__("ld2r { v16.8h, v17.8h }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN uint32x4x2_t
vld2q_dup_u32(const uint32_t *__s0)
{
    uint32x4x2_t __ret;
    uint32x4_t __ret_0;
    uint32x4_t __ret_1;
    __asm__("ld2r { v16.4s, v17.4s }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN uint64x2x2_t
vld2q_dup_u64(const uint64_t *__s0)
{
    uint64x2x2_t __ret;
    uint64x2_t __ret_0;
    uint64x2_t __ret_1;
    __asm__("ld2r { v16.2d, v17.2d }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN uint8x16x2_t
vld2q_dup_u8(const uint8_t *__s0)
{
    uint8x16x2_t __ret;
    uint8x16_t __ret_0;
    uint8x16_t __ret_1;
    __asm__("ld2r { v16.16b, v17.16b }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN float32x4x2_t
vld2q_f32(const float32_t *__s0)
{
    float32x4x2_t __ret;
    float32x4_t __ret_0;
    float32x4_t __ret_1;
    __asm__("ld2 { v16.4s, v17.4s }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN float64x2x2_t
vld2q_f64(const float64_t *__s0)
{
    float64x2x2_t __ret;
    float64x2_t __ret_0;
    float64x2_t __ret_1;
    __asm__("ld2 { v16.2d, v17.2d }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

#define vld2q_lane_f32(__p0, __p1, __p2) __extension__ ({ \
    const float32_t * __s0 = (__p0); \
    float32x4x2_t __s1 = (__p1); \
    float32x4x2_t __ret; \
    float32x4_t __s1_0 = __s1.val[0]; \
    float32x4_t __s1_1 = __s1.val[1]; \
    float32x4_t __ret_0; \
    float32x4_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.s, v17.s }[%c5], [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

#define vld2q_lane_f64(__p0, __p1, __p2) __extension__ ({ \
    const float64_t * __s0 = (__p0); \
    float64x2x2_t __s1 = (__p1); \
    float64x2x2_t __ret; \
    float64x2_t __s1_0 = __s1.val[0]; \
    float64x2_t __s1_1 = __s1.val[1]; \
    float64x2_t __ret_0; \
    float64x2_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.d, v17.d }[%c5], [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

#define vld2q_lane_p16(__p0, __p1, __p2) __extension__ ({ \
    const poly16_t * __s0 = (__p0); \
    poly16x8x2_t __s1 = (__p1); \
    poly16x8x2_t __ret; \
    poly16x8_t __s1_0 = __s1.val[0]; \
    poly16x8_t __s1_1 = __s1.val[1]; \
    poly16x8_t __ret_0; \
    poly16x8_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.h, v17.h }[%c5], [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

#define vld2q_lane_p64(__p0, __p1, __p2) __extension__ ({ \
    const poly64_t * __s0 = (__p0); \
    poly64x2x2_t __s1 = (__p1); \
    poly64x2x2_t __ret; \
    poly64x2_t __s1_0 = __s1.val[0]; \
    poly64x2_t __s1_1 = __s1.val[1]; \
    poly64x2_t __ret_0; \
    poly64x2_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.d, v17.d }[%c5], [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

#define vld2q_lane_p8(__p0, __p1, __p2) __extension__ ({ \
    const poly8_t * __s0 = (__p0); \
    poly8x16x2_t __s1 = (__p1); \
    poly8x16x2_t __ret; \
    poly8x16_t __s1_0 = __s1.val[0]; \
    poly8x16_t __s1_1 = __s1.val[1]; \
    poly8x16_t __ret_0; \
    poly8x16_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.b, v17.b }[%c5], [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

#define vld2q_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    const int16_t * __s0 = (__p0); \
    int16x8x2_t __s1 = (__p1); \
    int16x8x2_t __ret; \
    int16x8_t __s1_0 = __s1.val[0]; \
    int16x8_t __s1_1 = __s1.val[1]; \
    int16x8_t __ret_0; \
    int16x8_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.h, v17.h }[%c5], [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

#define vld2q_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    const int32_t * __s0 = (__p0); \
    int32x4x2_t __s1 = (__p1); \
    int32x4x2_t __ret; \
    int32x4_t __s1_0 = __s1.val[0]; \
    int32x4_t __s1_1 = __s1.val[1]; \
    int32x4_t __ret_0; \
    int32x4_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.s, v17.s }[%c5], [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

#define vld2q_lane_s64(__p0, __p1, __p2) __extension__ ({ \
    const int64_t * __s0 = (__p0); \
    int64x2x2_t __s1 = (__p1); \
    int64x2x2_t __ret; \
    int64x2_t __s1_0 = __s1.val[0]; \
    int64x2_t __s1_1 = __s1.val[1]; \
    int64x2_t __ret_0; \
    int64x2_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.d, v17.d }[%c5], [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

#define vld2q_lane_s8(__p0, __p1, __p2) __extension__ ({ \
    const int8_t * __s0 = (__p0); \
    int8x16x2_t __s1 = (__p1); \
    int8x16x2_t __ret; \
    int8x16_t __s1_0 = __s1.val[0]; \
    int8x16_t __s1_1 = __s1.val[1]; \
    int8x16_t __ret_0; \
    int8x16_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.b, v17.b }[%c5], [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

#define vld2q_lane_u16(__p0, __p1, __p2) __extension__ ({ \
    const uint16_t * __s0 = (__p0); \
    uint16x8x2_t __s1 = (__p1); \
    uint16x8x2_t __ret; \
    uint16x8_t __s1_0 = __s1.val[0]; \
    uint16x8_t __s1_1 = __s1.val[1]; \
    uint16x8_t __ret_0; \
    uint16x8_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.h, v17.h }[%c5], [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

#define vld2q_lane_u32(__p0, __p1, __p2) __extension__ ({ \
    const uint32_t * __s0 = (__p0); \
    uint32x4x2_t __s1 = (__p1); \
    uint32x4x2_t __ret; \
    uint32x4_t __s1_0 = __s1.val[0]; \
    uint32x4_t __s1_1 = __s1.val[1]; \
    uint32x4_t __ret_0; \
    uint32x4_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.s, v17.s }[%c5], [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

#define vld2q_lane_u64(__p0, __p1, __p2) __extension__ ({ \
    const uint64_t * __s0 = (__p0); \
    uint64x2x2_t __s1 = (__p1); \
    uint64x2x2_t __ret; \
    uint64x2_t __s1_0 = __s1.val[0]; \
    uint64x2_t __s1_1 = __s1.val[1]; \
    uint64x2_t __ret_0; \
    uint64x2_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.d, v17.d }[%c5], [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

#define vld2q_lane_u8(__p0, __p1, __p2) __extension__ ({ \
    const uint8_t * __s0 = (__p0); \
    uint8x16x2_t __s1 = (__p1); \
    uint8x16x2_t __ret; \
    uint8x16_t __s1_0 = __s1.val[0]; \
    uint8x16_t __s1_1 = __s1.val[1]; \
    uint8x16_t __ret_0; \
    uint8x16_t __ret_1; \
    __asm__("mov v16.16b, %2.16b\n\tmov v17.16b, %3.16b\n\tld2 { v16.b, v17.b }[%c5], [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret; \
})

__CCC_NEON_FN poly16x8x2_t
vld2q_p16(const poly16_t *__s0)
{
    poly16x8x2_t __ret;
    poly16x8_t __ret_0;
    poly16x8_t __ret_1;
    __asm__("ld2 { v16.8h, v17.8h }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN poly64x2x2_t
vld2q_p64(const poly64_t *__s0)
{
    poly64x2x2_t __ret;
    poly64x2_t __ret_0;
    poly64x2_t __ret_1;
    __asm__("ld2 { v16.2d, v17.2d }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN poly8x16x2_t
vld2q_p8(const poly8_t *__s0)
{
    poly8x16x2_t __ret;
    poly8x16_t __ret_0;
    poly8x16_t __ret_1;
    __asm__("ld2 { v16.16b, v17.16b }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN int16x8x2_t
vld2q_s16(const int16_t *__s0)
{
    int16x8x2_t __ret;
    int16x8_t __ret_0;
    int16x8_t __ret_1;
    __asm__("ld2 { v16.8h, v17.8h }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN int32x4x2_t
vld2q_s32(const int32_t *__s0)
{
    int32x4x2_t __ret;
    int32x4_t __ret_0;
    int32x4_t __ret_1;
    __asm__("ld2 { v16.4s, v17.4s }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN int64x2x2_t
vld2q_s64(const int64_t *__s0)
{
    int64x2x2_t __ret;
    int64x2_t __ret_0;
    int64x2_t __ret_1;
    __asm__("ld2 { v16.2d, v17.2d }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN int8x16x2_t
vld2q_s8(const int8_t *__s0)
{
    int8x16x2_t __ret;
    int8x16_t __ret_0;
    int8x16_t __ret_1;
    __asm__("ld2 { v16.16b, v17.16b }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN uint32x4x2_t
vld2q_u32(const uint32_t *__s0)
{
    uint32x4x2_t __ret;
    uint32x4_t __ret_0;
    uint32x4_t __ret_1;
    __asm__("ld2 { v16.4s, v17.4s }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN uint64x2x2_t
vld2q_u64(const uint64_t *__s0)
{
    uint64x2x2_t __ret;
    uint64x2_t __ret_0;
    uint64x2_t __ret_1;
    __asm__("ld2 { v16.2d, v17.2d }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN uint8x16x2_t
vld2q_u8(const uint8_t *__s0)
{
    uint8x16x2_t __ret;
    uint8x16_t __ret_0;
    uint8x16_t __ret_1;
    __asm__("ld2 { v16.16b, v17.16b }, [%2]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "r"(__s0) : "v16", "v17", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN float32x2x3_t
vld3_dup_f32(const float32_t *__s0)
{
    float32x2x3_t __ret;
    float32x2_t __ret_0;
    float32x2_t __ret_1;
    float32x2_t __ret_2;
    __asm__("ld3r { v16.2s, v17.2s, v18.2s }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN float64x1x3_t
vld3_dup_f64(const float64_t *__s0)
{
    float64x1x3_t __ret;
    float64x1_t __ret_0;
    float64x1_t __ret_1;
    float64x1_t __ret_2;
    __asm__("ld3r { v16.1d, v17.1d, v18.1d }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN poly16x4x3_t
vld3_dup_p16(const poly16_t *__s0)
{
    poly16x4x3_t __ret;
    poly16x4_t __ret_0;
    poly16x4_t __ret_1;
    poly16x4_t __ret_2;
    __asm__("ld3r { v16.4h, v17.4h, v18.4h }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN poly64x1x3_t
vld3_dup_p64(const poly64_t *__s0)
{
    poly64x1x3_t __ret;
    poly64x1_t __ret_0;
    poly64x1_t __ret_1;
    poly64x1_t __ret_2;
    __asm__("ld3r { v16.1d, v17.1d, v18.1d }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN poly8x8x3_t
vld3_dup_p8(const poly8_t *__s0)
{
    poly8x8x3_t __ret;
    poly8x8_t __ret_0;
    poly8x8_t __ret_1;
    poly8x8_t __ret_2;
    __asm__("ld3r { v16.8b, v17.8b, v18.8b }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN int16x4x3_t
vld3_dup_s16(const int16_t *__s0)
{
    int16x4x3_t __ret;
    int16x4_t __ret_0;
    int16x4_t __ret_1;
    int16x4_t __ret_2;
    __asm__("ld3r { v16.4h, v17.4h, v18.4h }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN int32x2x3_t
vld3_dup_s32(const int32_t *__s0)
{
    int32x2x3_t __ret;
    int32x2_t __ret_0;
    int32x2_t __ret_1;
    int32x2_t __ret_2;
    __asm__("ld3r { v16.2s, v17.2s, v18.2s }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN int64x1x3_t
vld3_dup_s64(const int64_t *__s0)
{
    int64x1x3_t __ret;
    int64x1_t __ret_0;
    int64x1_t __ret_1;
    int64x1_t __ret_2;
    __asm__("ld3r { v16.1d, v17.1d, v18.1d }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN int8x8x3_t
vld3_dup_s8(const int8_t *__s0)
{
    int8x8x3_t __ret;
    int8x8_t __ret_0;
    int8x8_t __ret_1;
    int8x8_t __ret_2;
    __asm__("ld3r { v16.8b, v17.8b, v18.8b }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN uint16x4x3_t
vld3_dup_u16(const uint16_t *__s0)
{
    uint16x4x3_t __ret;
    uint16x4_t __ret_0;
    uint16x4_t __ret_1;
    uint16x4_t __ret_2;
    __asm__("ld3r { v16.4h, v17.4h, v18.4h }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN uint32x2x3_t
vld3_dup_u32(const uint32_t *__s0)
{
    uint32x2x3_t __ret;
    uint32x2_t __ret_0;
    uint32x2_t __ret_1;
    uint32x2_t __ret_2;
    __asm__("ld3r { v16.2s, v17.2s, v18.2s }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN uint64x1x3_t
vld3_dup_u64(const uint64_t *__s0)
{
    uint64x1x3_t __ret;
    uint64x1_t __ret_0;
    uint64x1_t __ret_1;
    uint64x1_t __ret_2;
    __asm__("ld3r { v16.1d, v17.1d, v18.1d }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN float32x2x3_t
vld3_f32(const float32_t *__s0)
{
    float32x2x3_t __ret;
    float32x2_t __ret_0;
    float32x2_t __ret_1;
    float32x2_t __ret_2;
    __asm__("ld3 { v16.2s, v17.2s, v18.2s }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN float64x1x3_t
vld3_f64(const float64_t *__s0)
{
    float64x1x3_t __ret;
    float64x1_t __ret_0;
    float64x1_t __ret_1;
    float64x1_t __ret_2;
    __asm__("ld1 { v16.1d, v17.1d, v18.1d }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

#define vld3_lane_f32(__p0, __p1, __p2) __extension__ ({ \
    const float32_t * __s0 = (__p0); \
    float32x2x3_t __s1 = (__p1); \
    float32x2x3_t __ret; \
    float32x2_t __s1_0 = __s1.val[0]; \
    float32x2_t __s1_1 = __s1.val[1]; \
    float32x2_t __s1_2 = __s1.val[2]; \
    float32x2_t __ret_0; \
    float32x2_t __ret_1; \
    float32x2_t __ret_2; \
    __asm__("mov v16.16b, %3.16b\n\tmov v17.16b, %4.16b\n\tmov v18.16b, %5.16b\n\tld3 { v16.s, v17.s, v18.s }[%c7], [%6]\n\tfmov %d0, d16\n\tfmov %d1, d17\n\tfmov %d2, d18" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret; \
})

#define vld3_lane_f64(__p0, __p1, __p2) __extension__ ({ \
    const float64_t * __s0 = (__p0); \
    float64x1x3_t __s1 = (__p1); \
    float64x1x3_t __ret; \
    float64x1_t __s1_0 = __s1.val[0]; \
    float64x1_t __s1_1 = __s1.val[1]; \
    float64x1_t __s1_2 = __s1.val[2]; \
    float64x1_t __ret_0; \
    float64x1_t __ret_1; \
    float64x1_t __ret_2; \
    __asm__("mov v16.16b, %3.16b\n\tmov v17.16b, %4.16b\n\tmov v18.16b, %5.16b\n\tld3 { v16.d, v17.d, v18.d }[0], [%6]\n\tfmov %d0, d16\n\tfmov %d1, d17\n\tfmov %d2, d18" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret; \
})

#define vld3_lane_p16(__p0, __p1, __p2) __extension__ ({ \
    const poly16_t * __s0 = (__p0); \
    poly16x4x3_t __s1 = (__p1); \
    poly16x4x3_t __ret; \
    poly16x4_t __s1_0 = __s1.val[0]; \
    poly16x4_t __s1_1 = __s1.val[1]; \
    poly16x4_t __s1_2 = __s1.val[2]; \
    poly16x4_t __ret_0; \
    poly16x4_t __ret_1; \
    poly16x4_t __ret_2; \
    __asm__("mov v16.16b, %3.16b\n\tmov v17.16b, %4.16b\n\tmov v18.16b, %5.16b\n\tld3 { v16.h, v17.h, v18.h }[%c7], [%6]\n\tfmov %d0, d16\n\tfmov %d1, d17\n\tfmov %d2, d18" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret; \
})

#define vld3_lane_p64(__p0, __p1, __p2) __extension__ ({ \
    const poly64_t * __s0 = (__p0); \
    poly64x1x3_t __s1 = (__p1); \
    poly64x1x3_t __ret; \
    poly64x1_t __s1_0 = __s1.val[0]; \
    poly64x1_t __s1_1 = __s1.val[1]; \
    poly64x1_t __s1_2 = __s1.val[2]; \
    poly64x1_t __ret_0; \
    poly64x1_t __ret_1; \
    poly64x1_t __ret_2; \
    __asm__("mov v16.16b, %3.16b\n\tmov v17.16b, %4.16b\n\tmov v18.16b, %5.16b\n\tld3 { v16.d, v17.d, v18.d }[0], [%6]\n\tfmov %d0, d16\n\tfmov %d1, d17\n\tfmov %d2, d18" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret; \
})

#define vld3_lane_p8(__p0, __p1, __p2) __extension__ ({ \
    const poly8_t * __s0 = (__p0); \
    poly8x8x3_t __s1 = (__p1); \
    poly8x8x3_t __ret; \
    poly8x8_t __s1_0 = __s1.val[0]; \
    poly8x8_t __s1_1 = __s1.val[1]; \
    poly8x8_t __s1_2 = __s1.val[2]; \
    poly8x8_t __ret_0; \
    poly8x8_t __ret_1; \
    poly8x8_t __ret_2; \
    __asm__("mov v16.16b, %3.16b\n\tmov v17.16b, %4.16b\n\tmov v18.16b, %5.16b\n\tld3 { v16.b, v17.b, v18.b }[%c7], [%6]\n\tfmov %d0, d16\n\tfmov %d1, d17\n\tfmov %d2, d18" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret; \
})

#define vld3_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    const int16_t * __s0 = (__p0); \
    int16x4x3_t __s1 = (__p1); \
    int16x4x3_t __ret; \
    int16x4_t __s1_0 = __s1.val[0]; \
    int16x4_t __s1_1 = __s1.val[1]; \
    int16x4_t __s1_2 = __s1.val[2]; \
    int16x4_t __ret_0; \
    int16x4_t __ret_1; \
    int16x4_t __ret_2; \
    __asm__("mov v16.16b, %3.16b\n\tmov v17.16b, %4.16b\n\tmov v18.16b, %5.16b\n\tld3 { v16.h, v17.h, v18.h }[%c7], [%6]\n\tfmov %d0, d16\n\tfmov %d1, d17\n\tfmov %d2, d18" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret; \
})

#define vld3_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    const int32_t * __s0 = (__p0); \
    int32x2x3_t __s1 = (__p1); \
    int32x2x3_t __ret; \
    int32x2_t __s1_0 = __s1.val[0]; \
    int32x2_t __s1_1 = __s1.val[1]; \
    int32x2_t __s1_2 = __s1.val[2]; \
    int32x2_t __ret_0; \
    int32x2_t __ret_1; \
    int32x2_t __ret_2; \
    __asm__("mov v16.16b, %3.16b\n\tmov v17.16b, %4.16b\n\tmov v18.16b, %5.16b\n\tld3 { v16.s, v17.s, v18.s }[%c7], [%6]\n\tfmov %d0, d16\n\tfmov %d1, d17\n\tfmov %d2, d18" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret; \
})

#define vld3_lane_s64(__p0, __p1, __p2) __extension__ ({ \
    const int64_t * __s0 = (__p0); \
    int64x1x3_t __s1 = (__p1); \
    int64x1x3_t __ret; \
    int64x1_t __s1_0 = __s1.val[0]; \
    int64x1_t __s1_1 = __s1.val[1]; \
    int64x1_t __s1_2 = __s1.val[2]; \
    int64x1_t __ret_0; \
    int64x1_t __ret_1; \
    int64x1_t __ret_2; \
    __asm__("mov v16.16b, %3.16b\n\tmov v17.16b, %4.16b\n\tmov v18.16b, %5.16b\n\tld3 { v16.d, v17.d, v18.d }[0], [%6]\n\tfmov %d0, d16\n\tfmov %d1, d17\n\tfmov %d2, d18" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret; \
})

#define vld3_lane_s8(__p0, __p1, __p2) __extension__ ({ \
    const int8_t * __s0 = (__p0); \
    int8x8x3_t __s1 = (__p1); \
    int8x8x3_t __ret; \
    int8x8_t __s1_0 = __s1.val[0]; \
    int8x8_t __s1_1 = __s1.val[1]; \
    int8x8_t __s1_2 = __s1.val[2]; \
    int8x8_t __ret_0; \
    int8x8_t __ret_1; \
    int8x8_t __ret_2; \
    __asm__("mov v16.16b, %3.16b\n\tmov v17.16b, %4.16b\n\tmov v18.16b, %5.16b\n\tld3 { v16.b, v17.b, v18.b }[%c7], [%6]\n\tfmov %d0, d16\n\tfmov %d1, d17\n\tfmov %d2, d18" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret; \
})

#define vld3_lane_u16(__p0, __p1, __p2) __extension__ ({ \
    const uint16_t * __s0 = (__p0); \
    uint16x4x3_t __s1 = (__p1); \
    uint16x4x3_t __ret; \
    uint16x4_t __s1_0 = __s1.val[0]; \
    uint16x4_t __s1_1 = __s1.val[1]; \
    uint16x4_t __s1_2 = __s1.val[2]; \
    uint16x4_t __ret_0; \
    uint16x4_t __ret_1; \
    uint16x4_t __ret_2; \
    __asm__("mov v16.16b, %3.16b\n\tmov v17.16b, %4.16b\n\tmov v18.16b, %5.16b\n\tld3 { v16.h, v17.h, v18.h }[%c7], [%6]\n\tfmov %d0, d16\n\tfmov %d1, d17\n\tfmov %d2, d18" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret; \
})

#define vld3_lane_u32(__p0, __p1, __p2) __extension__ ({ \
    const uint32_t * __s0 = (__p0); \
    uint32x2x3_t __s1 = (__p1); \
    uint32x2x3_t __ret; \
    uint32x2_t __s1_0 = __s1.val[0]; \
    uint32x2_t __s1_1 = __s1.val[1]; \
    uint32x2_t __s1_2 = __s1.val[2]; \
    uint32x2_t __ret_0; \
    uint32x2_t __ret_1; \
    uint32x2_t __ret_2; \
    __asm__("mov v16.16b, %3.16b\n\tmov v17.16b, %4.16b\n\tmov v18.16b, %5.16b\n\tld3 { v16.s, v17.s, v18.s }[%c7], [%6]\n\tfmov %d0, d16\n\tfmov %d1, d17\n\tfmov %d2, d18" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret; \
})

#define vld3_lane_u64(__p0, __p1, __p2) __extension__ ({ \
    const uint64_t * __s0 = (__p0); \
    uint64x1x3_t __s1 = (__p1); \
    uint64x1x3_t __ret; \
    uint64x1_t __s1_0 = __s1.val[0]; \
    uint64x1_t __s1_1 = __s1.val[1]; \
    uint64x1_t __s1_2 = __s1.val[2]; \
    uint64x1_t __ret_0; \
    uint64x1_t __ret_1; \
    uint64x1_t __ret_2; \
    __asm__("mov v16.16b, %3.16b\n\tmov v17.16b, %4.16b\n\tmov v18.16b, %5.16b\n\tld3 { v16.d, v17.d, v18.d }[0], [%6]\n\tfmov %d0, d16\n\tfmov %d1, d17\n\tfmov %d2, d18" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret; \
})

__CCC_NEON_FN poly16x4x3_t
vld3_p16(const poly16_t *__s0)
{
    poly16x4x3_t __ret;
    poly16x4_t __ret_0;
    poly16x4_t __ret_1;
    poly16x4_t __ret_2;
    __asm__("ld3 { v16.4h, v17.4h, v18.4h }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN poly64x1x3_t
vld3_p64(const poly64_t *__s0)
{
    poly64x1x3_t __ret;
    poly64x1_t __ret_0;
    poly64x1_t __ret_1;
    poly64x1_t __ret_2;
    __asm__("ld1 { v16.1d, v17.1d, v18.1d }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN poly8x8x3_t
vld3_p8(const poly8_t *__s0)
{
    poly8x8x3_t __ret;
    poly8x8_t __ret_0;
    poly8x8_t __ret_1;
    poly8x8_t __ret_2;
    __asm__("ld3 { v16.8b, v17.8b, v18.8b }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN int16x4x3_t
vld3_s16(const int16_t *__s0)
{
    int16x4x3_t __ret;
    int16x4_t __ret_0;
    int16x4_t __ret_1;
    int16x4_t __ret_2;
    __asm__("ld3 { v16.4h, v17.4h, v18.4h }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN int32x2x3_t
vld3_s32(const int32_t *__s0)
{
    int32x2x3_t __ret;
    int32x2_t __ret_0;
    int32x2_t __ret_1;
    int32x2_t __ret_2;
    __asm__("ld3 { v16.2s, v17.2s, v18.2s }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN int64x1x3_t
vld3_s64(const int64_t *__s0)
{
    int64x1x3_t __ret;
    int64x1_t __ret_0;
    int64x1_t __ret_1;
    int64x1_t __ret_2;
    __asm__("ld1 { v16.1d, v17.1d, v18.1d }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN int8x8x3_t
vld3_s8(const int8_t *__s0)
{
    int8x8x3_t __ret;
    int8x8_t __ret_0;
    int8x8_t __ret_1;
    int8x8_t __ret_2;
    __asm__("ld3 { v16.8b, v17.8b, v18.8b }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN uint16x4x3_t
vld3_u16(const uint16_t *__s0)
{
    uint16x4x3_t __ret;
    uint16x4_t __ret_0;
    uint16x4_t __ret_1;
    uint16x4_t __ret_2;
    __asm__("ld3 { v16.4h, v17.4h, v18.4h }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN uint32x2x3_t
vld3_u32(const uint32_t *__s0)
{
    uint32x2x3_t __ret;
    uint32x2_t __ret_0;
    uint32x2_t __ret_1;
    uint32x2_t __ret_2;
    __asm__("ld3 { v16.2s, v17.2s, v18.2s }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN uint64x1x3_t
vld3_u64(const uint64_t *__s0)
{
    uint64x1x3_t __ret;
    uint64x1_t __ret_0;
    uint64x1_t __ret_1;
    uint64x1_t __ret_2;
    __asm__("ld1 { v16.1d, v17.1d, v18.1d }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN uint8x8x3_t
vld3_u8(const uint8_t *__s0)
{
    uint8x8x3_t __ret;
    uint8x8_t __ret_0;
    uint8x8_t __ret_1;
    uint8x8_t __ret_2;
    __asm__("ld3 { v16.8b, v17.8b, v18.8b }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN float32x4x3_t
vld3q_dup_f32(const float32_t *__s0)
{
    float32x4x3_t __ret;
    float32x4_t __ret_0;
    float32x4_t __ret_1;
    float32x4_t __ret_2;
    __asm__("ld3r { v16.4s, v17.4s, v18.4s }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN float64x2x3_t
vld3q_dup_f64(const float64_t *__s0)
{
    float64x2x3_t __ret;
    float64x2_t __ret_0;
    float64x2_t __ret_1;
    float64x2_t __ret_2;
    __asm__("ld3r { v16.2d, v17.2d, v18.2d }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN poly16x8x3_t
vld3q_dup_p16(const poly16_t *__s0)
{
    poly16x8x3_t __ret;
    poly16x8_t __ret_0;
    poly16x8_t __ret_1;
    poly16x8_t __ret_2;
    __asm__("ld3r { v16.8h, v17.8h, v18.8h }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN poly64x2x3_t
vld3q_dup_p64(const poly64_t *__s0)
{
    poly64x2x3_t __ret;
    poly64x2_t __ret_0;
    poly64x2_t __ret_1;
    poly64x2_t __ret_2;
    __asm__("ld3r { v16.2d, v17.2d, v18.2d }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN poly8x16x3_t
vld3q_dup_p8(const poly8_t *__s0)
{
    poly8x16x3_t __ret;
    poly8x16_t __ret_0;
    poly8x16_t __ret_1;
    poly8x16_t __ret_2;
    __asm__("ld3r { v16.16b, v17.16b, v18.16b }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN int16x8x3_t
vld3q_dup_s16(const int16_t *__s0)
{
    int16x8x3_t __ret;
    int16x8_t __ret_0;
    int16x8_t __ret_1;
    int16x8_t __ret_2;
    __asm__("ld3r { v16.8h, v17.8h, v18.8h }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN int32x4x3_t
vld3q_dup_s32(const int32_t *__s0)
{
    int32x4x3_t __ret;
    int32x4_t __ret_0;
    int32x4_t __ret_1;
    int32x4_t __ret_2;
    __asm__("ld3r { v16.4s, v17.4s, v18.4s }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN int64x2x3_t
vld3q_dup_s64(const int64_t *__s0)
{
    int64x2x3_t __ret;
    int64x2_t __ret_0;
    int64x2_t __ret_1;
    int64x2_t __ret_2;
    __asm__("ld3r { v16.2d, v17.2d, v18.2d }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN int8x16x3_t
vld3q_dup_s8(const int8_t *__s0)
{
    int8x16x3_t __ret;
    int8x16_t __ret_0;
    int8x16_t __ret_1;
    int8x16_t __ret_2;
    __asm__("ld3r { v16.16b, v17.16b, v18.16b }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN uint16x8x3_t
vld3q_dup_u16(const uint16_t *__s0)
{
    uint16x8x3_t __ret;
    uint16x8_t __ret_0;
    uint16x8_t __ret_1;
    uint16x8_t __ret_2;
    __asm__("ld3r { v16.8h, v17.8h, v18.8h }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN uint32x4x3_t
vld3q_dup_u32(const uint32_t *__s0)
{
    uint32x4x3_t __ret;
    uint32x4_t __ret_0;
    uint32x4_t __ret_1;
    uint32x4_t __ret_2;
    __asm__("ld3r { v16.4s, v17.4s, v18.4s }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN uint64x2x3_t
vld3q_dup_u64(const uint64_t *__s0)
{
    uint64x2x3_t __ret;
    uint64x2_t __ret_0;
    uint64x2_t __ret_1;
    uint64x2_t __ret_2;
    __asm__("ld3r { v16.2d, v17.2d, v18.2d }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN uint8x16x3_t
vld3q_dup_u8(const uint8_t *__s0)
{
    uint8x16x3_t __ret;
    uint8x16_t __ret_0;
    uint8x16_t __ret_1;
    uint8x16_t __ret_2;
    __asm__("ld3r { v16.16b, v17.16b, v18.16b }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN float32x4x3_t
vld3q_f32(const float32_t *__s0)
{
    float32x4x3_t __ret;
    float32x4_t __ret_0;
    float32x4_t __ret_1;
    float32x4_t __ret_2;
    __asm__("ld3 { v16.4s, v17.4s, v18.4s }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN float64x2x3_t
vld3q_f64(const float64_t *__s0)
{
    float64x2x3_t __ret;
    float64x2_t __ret_0;
    float64x2_t __ret_1;
    float64x2_t __ret_2;
    __asm__("ld3 { v16.2d, v17.2d, v18.2d }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

#define vld3q_lane_f32(__p0, __p1, __p2) __extension__ ({ \
    const float32_t * __s0 = (__p0); \
    float32x4x3_t __s1 = (__p1); \
    float32x4x3_t __ret; \
    float32x4_t __s1_0 = __s1.val[0]; \
    float32x4_t __s1_1 = __s1.val[1]; \
    float32x4_t __s1_2 = __s1.val[2]; \
    float32x4_t __ret_0; \
    float32x4_t __ret_1; \
    float32x4_t __ret_2; \
    __asm__("mov v16.16b, %3.16b\n\tmov v17.16b, %4.16b\n\tmov v18.16b, %5.16b\n\tld3 { v16.s, v17.s, v18.s }[%c7], [%6]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret; \
})

#define vld3q_lane_f64(__p0, __p1, __p2) __extension__ ({ \
    const float64_t * __s0 = (__p0); \
    float64x2x3_t __s1 = (__p1); \
    float64x2x3_t __ret; \
    float64x2_t __s1_0 = __s1.val[0]; \
    float64x2_t __s1_1 = __s1.val[1]; \
    float64x2_t __s1_2 = __s1.val[2]; \
    float64x2_t __ret_0; \
    float64x2_t __ret_1; \
    float64x2_t __ret_2; \
    __asm__("mov v16.16b, %3.16b\n\tmov v17.16b, %4.16b\n\tmov v18.16b, %5.16b\n\tld3 { v16.d, v17.d, v18.d }[%c7], [%6]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret; \
})

#define vld3q_lane_p16(__p0, __p1, __p2) __extension__ ({ \
    const poly16_t * __s0 = (__p0); \
    poly16x8x3_t __s1 = (__p1); \
    poly16x8x3_t __ret; \
    poly16x8_t __s1_0 = __s1.val[0]; \
    poly16x8_t __s1_1 = __s1.val[1]; \
    poly16x8_t __s1_2 = __s1.val[2]; \
    poly16x8_t __ret_0; \
    poly16x8_t __ret_1; \
    poly16x8_t __ret_2; \
    __asm__("mov v16.16b, %3.16b\n\tmov v17.16b, %4.16b\n\tmov v18.16b, %5.16b\n\tld3 { v16.h, v17.h, v18.h }[%c7], [%6]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret; \
})

#define vld3q_lane_p64(__p0, __p1, __p2) __extension__ ({ \
    const poly64_t * __s0 = (__p0); \
    poly64x2x3_t __s1 = (__p1); \
    poly64x2x3_t __ret; \
    poly64x2_t __s1_0 = __s1.val[0]; \
    poly64x2_t __s1_1 = __s1.val[1]; \
    poly64x2_t __s1_2 = __s1.val[2]; \
    poly64x2_t __ret_0; \
    poly64x2_t __ret_1; \
    poly64x2_t __ret_2; \
    __asm__("mov v16.16b, %3.16b\n\tmov v17.16b, %4.16b\n\tmov v18.16b, %5.16b\n\tld3 { v16.d, v17.d, v18.d }[%c7], [%6]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret; \
})

#define vld3q_lane_p8(__p0, __p1, __p2) __extension__ ({ \
    const poly8_t * __s0 = (__p0); \
    poly8x16x3_t __s1 = (__p1); \
    poly8x16x3_t __ret; \
    poly8x16_t __s1_0 = __s1.val[0]; \
    poly8x16_t __s1_1 = __s1.val[1]; \
    poly8x16_t __s1_2 = __s1.val[2]; \
    poly8x16_t __ret_0; \
    poly8x16_t __ret_1; \
    poly8x16_t __ret_2; \
    __asm__("mov v16.16b, %3.16b\n\tmov v17.16b, %4.16b\n\tmov v18.16b, %5.16b\n\tld3 { v16.b, v17.b, v18.b }[%c7], [%6]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret; \
})

#define vld3q_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    const int16_t * __s0 = (__p0); \
    int16x8x3_t __s1 = (__p1); \
    int16x8x3_t __ret; \
    int16x8_t __s1_0 = __s1.val[0]; \
    int16x8_t __s1_1 = __s1.val[1]; \
    int16x8_t __s1_2 = __s1.val[2]; \
    int16x8_t __ret_0; \
    int16x8_t __ret_1; \
    int16x8_t __ret_2; \
    __asm__("mov v16.16b, %3.16b\n\tmov v17.16b, %4.16b\n\tmov v18.16b, %5.16b\n\tld3 { v16.h, v17.h, v18.h }[%c7], [%6]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret; \
})

#define vld3q_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    const int32_t * __s0 = (__p0); \
    int32x4x3_t __s1 = (__p1); \
    int32x4x3_t __ret; \
    int32x4_t __s1_0 = __s1.val[0]; \
    int32x4_t __s1_1 = __s1.val[1]; \
    int32x4_t __s1_2 = __s1.val[2]; \
    int32x4_t __ret_0; \
    int32x4_t __ret_1; \
    int32x4_t __ret_2; \
    __asm__("mov v16.16b, %3.16b\n\tmov v17.16b, %4.16b\n\tmov v18.16b, %5.16b\n\tld3 { v16.s, v17.s, v18.s }[%c7], [%6]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret; \
})

#define vld3q_lane_s64(__p0, __p1, __p2) __extension__ ({ \
    const int64_t * __s0 = (__p0); \
    int64x2x3_t __s1 = (__p1); \
    int64x2x3_t __ret; \
    int64x2_t __s1_0 = __s1.val[0]; \
    int64x2_t __s1_1 = __s1.val[1]; \
    int64x2_t __s1_2 = __s1.val[2]; \
    int64x2_t __ret_0; \
    int64x2_t __ret_1; \
    int64x2_t __ret_2; \
    __asm__("mov v16.16b, %3.16b\n\tmov v17.16b, %4.16b\n\tmov v18.16b, %5.16b\n\tld3 { v16.d, v17.d, v18.d }[%c7], [%6]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret; \
})

#define vld3q_lane_s8(__p0, __p1, __p2) __extension__ ({ \
    const int8_t * __s0 = (__p0); \
    int8x16x3_t __s1 = (__p1); \
    int8x16x3_t __ret; \
    int8x16_t __s1_0 = __s1.val[0]; \
    int8x16_t __s1_1 = __s1.val[1]; \
    int8x16_t __s1_2 = __s1.val[2]; \
    int8x16_t __ret_0; \
    int8x16_t __ret_1; \
    int8x16_t __ret_2; \
    __asm__("mov v16.16b, %3.16b\n\tmov v17.16b, %4.16b\n\tmov v18.16b, %5.16b\n\tld3 { v16.b, v17.b, v18.b }[%c7], [%6]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret; \
})

#define vld3q_lane_u16(__p0, __p1, __p2) __extension__ ({ \
    const uint16_t * __s0 = (__p0); \
    uint16x8x3_t __s1 = (__p1); \
    uint16x8x3_t __ret; \
    uint16x8_t __s1_0 = __s1.val[0]; \
    uint16x8_t __s1_1 = __s1.val[1]; \
    uint16x8_t __s1_2 = __s1.val[2]; \
    uint16x8_t __ret_0; \
    uint16x8_t __ret_1; \
    uint16x8_t __ret_2; \
    __asm__("mov v16.16b, %3.16b\n\tmov v17.16b, %4.16b\n\tmov v18.16b, %5.16b\n\tld3 { v16.h, v17.h, v18.h }[%c7], [%6]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret; \
})

#define vld3q_lane_u32(__p0, __p1, __p2) __extension__ ({ \
    const uint32_t * __s0 = (__p0); \
    uint32x4x3_t __s1 = (__p1); \
    uint32x4x3_t __ret; \
    uint32x4_t __s1_0 = __s1.val[0]; \
    uint32x4_t __s1_1 = __s1.val[1]; \
    uint32x4_t __s1_2 = __s1.val[2]; \
    uint32x4_t __ret_0; \
    uint32x4_t __ret_1; \
    uint32x4_t __ret_2; \
    __asm__("mov v16.16b, %3.16b\n\tmov v17.16b, %4.16b\n\tmov v18.16b, %5.16b\n\tld3 { v16.s, v17.s, v18.s }[%c7], [%6]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret; \
})

#define vld3q_lane_u64(__p0, __p1, __p2) __extension__ ({ \
    const uint64_t * __s0 = (__p0); \
    uint64x2x3_t __s1 = (__p1); \
    uint64x2x3_t __ret; \
    uint64x2_t __s1_0 = __s1.val[0]; \
    uint64x2_t __s1_1 = __s1.val[1]; \
    uint64x2_t __s1_2 = __s1.val[2]; \
    uint64x2_t __ret_0; \
    uint64x2_t __ret_1; \
    uint64x2_t __ret_2; \
    __asm__("mov v16.16b, %3.16b\n\tmov v17.16b, %4.16b\n\tmov v18.16b, %5.16b\n\tld3 { v16.d, v17.d, v18.d }[%c7], [%6]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret; \
})

#define vld3q_lane_u8(__p0, __p1, __p2) __extension__ ({ \
    const uint8_t * __s0 = (__p0); \
    uint8x16x3_t __s1 = (__p1); \
    uint8x16x3_t __ret; \
    uint8x16_t __s1_0 = __s1.val[0]; \
    uint8x16_t __s1_1 = __s1.val[1]; \
    uint8x16_t __s1_2 = __s1.val[2]; \
    uint8x16_t __ret_0; \
    uint8x16_t __ret_1; \
    uint8x16_t __ret_2; \
    __asm__("mov v16.16b, %3.16b\n\tmov v17.16b, %4.16b\n\tmov v18.16b, %5.16b\n\tld3 { v16.b, v17.b, v18.b }[%c7], [%6]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret; \
})

__CCC_NEON_FN poly16x8x3_t
vld3q_p16(const poly16_t *__s0)
{
    poly16x8x3_t __ret;
    poly16x8_t __ret_0;
    poly16x8_t __ret_1;
    poly16x8_t __ret_2;
    __asm__("ld3 { v16.8h, v17.8h, v18.8h }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN poly64x2x3_t
vld3q_p64(const poly64_t *__s0)
{
    poly64x2x3_t __ret;
    poly64x2_t __ret_0;
    poly64x2_t __ret_1;
    poly64x2_t __ret_2;
    __asm__("ld3 { v16.2d, v17.2d, v18.2d }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN poly8x16x3_t
vld3q_p8(const poly8_t *__s0)
{
    poly8x16x3_t __ret;
    poly8x16_t __ret_0;
    poly8x16_t __ret_1;
    poly8x16_t __ret_2;
    __asm__("ld3 { v16.16b, v17.16b, v18.16b }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN int16x8x3_t
vld3q_s16(const int16_t *__s0)
{
    int16x8x3_t __ret;
    int16x8_t __ret_0;
    int16x8_t __ret_1;
    int16x8_t __ret_2;
    __asm__("ld3 { v16.8h, v17.8h, v18.8h }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN int32x4x3_t
vld3q_s32(const int32_t *__s0)
{
    int32x4x3_t __ret;
    int32x4_t __ret_0;
    int32x4_t __ret_1;
    int32x4_t __ret_2;
    __asm__("ld3 { v16.4s, v17.4s, v18.4s }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN int64x2x3_t
vld3q_s64(const int64_t *__s0)
{
    int64x2x3_t __ret;
    int64x2_t __ret_0;
    int64x2_t __ret_1;
    int64x2_t __ret_2;
    __asm__("ld3 { v16.2d, v17.2d, v18.2d }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN int8x16x3_t
vld3q_s8(const int8_t *__s0)
{
    int8x16x3_t __ret;
    int8x16_t __ret_0;
    int8x16_t __ret_1;
    int8x16_t __ret_2;
    __asm__("ld3 { v16.16b, v17.16b, v18.16b }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN uint16x8x3_t
vld3q_u16(const uint16_t *__s0)
{
    uint16x8x3_t __ret;
    uint16x8_t __ret_0;
    uint16x8_t __ret_1;
    uint16x8_t __ret_2;
    __asm__("ld3 { v16.8h, v17.8h, v18.8h }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN uint32x4x3_t
vld3q_u32(const uint32_t *__s0)
{
    uint32x4x3_t __ret;
    uint32x4_t __ret_0;
    uint32x4_t __ret_1;
    uint32x4_t __ret_2;
    __asm__("ld3 { v16.4s, v17.4s, v18.4s }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN uint64x2x3_t
vld3q_u64(const uint64_t *__s0)
{
    uint64x2x3_t __ret;
    uint64x2_t __ret_0;
    uint64x2_t __ret_1;
    uint64x2_t __ret_2;
    __asm__("ld3 { v16.2d, v17.2d, v18.2d }, [%3]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2) : "r"(__s0) : "v16", "v17", "v18", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    return __ret;
}

__CCC_NEON_FN float32x2x4_t
vld4_dup_f32(const float32_t *__s0)
{
    float32x2x4_t __ret;
    float32x2_t __ret_0;
    float32x2_t __ret_1;
    float32x2_t __ret_2;
    float32x2_t __ret_3;
    __asm__("ld4r { v16.2s, v17.2s, v18.2s, v19.2s }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN float64x1x4_t
vld4_dup_f64(const float64_t *__s0)
{
    float64x1x4_t __ret;
    float64x1_t __ret_0;
    float64x1_t __ret_1;
    float64x1_t __ret_2;
    float64x1_t __ret_3;
    __asm__("ld4r { v16.1d, v17.1d, v18.1d, v19.1d }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN poly16x4x4_t
vld4_dup_p16(const poly16_t *__s0)
{
    poly16x4x4_t __ret;
    poly16x4_t __ret_0;
    poly16x4_t __ret_1;
    poly16x4_t __ret_2;
    poly16x4_t __ret_3;
    __asm__("ld4r { v16.4h, v17.4h, v18.4h, v19.4h }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN poly64x1x4_t
vld4_dup_p64(const poly64_t *__s0)
{
    poly64x1x4_t __ret;
    poly64x1_t __ret_0;
    poly64x1_t __ret_1;
    poly64x1_t __ret_2;
    poly64x1_t __ret_3;
    __asm__("ld4r { v16.1d, v17.1d, v18.1d, v19.1d }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN poly8x8x4_t
vld4_dup_p8(const poly8_t *__s0)
{
    poly8x8x4_t __ret;
    poly8x8_t __ret_0;
    poly8x8_t __ret_1;
    poly8x8_t __ret_2;
    poly8x8_t __ret_3;
    __asm__("ld4r { v16.8b, v17.8b, v18.8b, v19.8b }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN int16x4x4_t
vld4_dup_s16(const int16_t *__s0)
{
    int16x4x4_t __ret;
    int16x4_t __ret_0;
    int16x4_t __ret_1;
    int16x4_t __ret_2;
    int16x4_t __ret_3;
    __asm__("ld4r { v16.4h, v17.4h, v18.4h, v19.4h }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN int32x2x4_t
vld4_dup_s32(const int32_t *__s0)
{
    int32x2x4_t __ret;
    int32x2_t __ret_0;
    int32x2_t __ret_1;
    int32x2_t __ret_2;
    int32x2_t __ret_3;
    __asm__("ld4r { v16.2s, v17.2s, v18.2s, v19.2s }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN int64x1x4_t
vld4_dup_s64(const int64_t *__s0)
{
    int64x1x4_t __ret;
    int64x1_t __ret_0;
    int64x1_t __ret_1;
    int64x1_t __ret_2;
    int64x1_t __ret_3;
    __asm__("ld4r { v16.1d, v17.1d, v18.1d, v19.1d }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN int8x8x4_t
vld4_dup_s8(const int8_t *__s0)
{
    int8x8x4_t __ret;
    int8x8_t __ret_0;
    int8x8_t __ret_1;
    int8x8_t __ret_2;
    int8x8_t __ret_3;
    __asm__("ld4r { v16.8b, v17.8b, v18.8b, v19.8b }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN uint16x4x4_t
vld4_dup_u16(const uint16_t *__s0)
{
    uint16x4x4_t __ret;
    uint16x4_t __ret_0;
    uint16x4_t __ret_1;
    uint16x4_t __ret_2;
    uint16x4_t __ret_3;
    __asm__("ld4r { v16.4h, v17.4h, v18.4h, v19.4h }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN uint32x2x4_t
vld4_dup_u32(const uint32_t *__s0)
{
    uint32x2x4_t __ret;
    uint32x2_t __ret_0;
    uint32x2_t __ret_1;
    uint32x2_t __ret_2;
    uint32x2_t __ret_3;
    __asm__("ld4r { v16.2s, v17.2s, v18.2s, v19.2s }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN uint64x1x4_t
vld4_dup_u64(const uint64_t *__s0)
{
    uint64x1x4_t __ret;
    uint64x1_t __ret_0;
    uint64x1_t __ret_1;
    uint64x1_t __ret_2;
    uint64x1_t __ret_3;
    __asm__("ld4r { v16.1d, v17.1d, v18.1d, v19.1d }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN uint8x8x4_t
vld4_dup_u8(const uint8_t *__s0)
{
    uint8x8x4_t __ret;
    uint8x8_t __ret_0;
    uint8x8_t __ret_1;
    uint8x8_t __ret_2;
    uint8x8_t __ret_3;
    __asm__("ld4r { v16.8b, v17.8b, v18.8b, v19.8b }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN float32x2x4_t
vld4_f32(const float32_t *__s0)
{
    float32x2x4_t __ret;
    float32x2_t __ret_0;
    float32x2_t __ret_1;
    float32x2_t __ret_2;
    float32x2_t __ret_3;
    __asm__("ld4 { v16.2s, v17.2s, v18.2s, v19.2s }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN float64x1x4_t
vld4_f64(const float64_t *__s0)
{
    float64x1x4_t __ret;
    float64x1_t __ret_0;
    float64x1_t __ret_1;
    float64x1_t __ret_2;
    float64x1_t __ret_3;
    __asm__("ld1 { v16.1d, v17.1d, v18.1d, v19.1d }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

#define vld4_lane_f32(__p0, __p1, __p2) __extension__ ({ \
    const float32_t * __s0 = (__p0); \
    float32x2x4_t __s1 = (__p1); \
    float32x2x4_t __ret; \
    float32x2_t __s1_0 = __s1.val[0]; \
    float32x2_t __s1_1 = __s1.val[1]; \
    float32x2_t __s1_2 = __s1.val[2]; \
    float32x2_t __s1_3 = __s1.val[3]; \
    float32x2_t __ret_0; \
    float32x2_t __ret_1; \
    float32x2_t __ret_2; \
    float32x2_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.s, v17.s, v18.s, v19.s }[%c9], [%8]\n\tfmov %d0, d16\n\tfmov %d1, d17\n\tfmov %d2, d18\n\tfmov %d3, d19" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

#define vld4_lane_f64(__p0, __p1, __p2) __extension__ ({ \
    const float64_t * __s0 = (__p0); \
    float64x1x4_t __s1 = (__p1); \
    float64x1x4_t __ret; \
    float64x1_t __s1_0 = __s1.val[0]; \
    float64x1_t __s1_1 = __s1.val[1]; \
    float64x1_t __s1_2 = __s1.val[2]; \
    float64x1_t __s1_3 = __s1.val[3]; \
    float64x1_t __ret_0; \
    float64x1_t __ret_1; \
    float64x1_t __ret_2; \
    float64x1_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.d, v17.d, v18.d, v19.d }[0], [%8]\n\tfmov %d0, d16\n\tfmov %d1, d17\n\tfmov %d2, d18\n\tfmov %d3, d19" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

#define vld4_lane_p16(__p0, __p1, __p2) __extension__ ({ \
    const poly16_t * __s0 = (__p0); \
    poly16x4x4_t __s1 = (__p1); \
    poly16x4x4_t __ret; \
    poly16x4_t __s1_0 = __s1.val[0]; \
    poly16x4_t __s1_1 = __s1.val[1]; \
    poly16x4_t __s1_2 = __s1.val[2]; \
    poly16x4_t __s1_3 = __s1.val[3]; \
    poly16x4_t __ret_0; \
    poly16x4_t __ret_1; \
    poly16x4_t __ret_2; \
    poly16x4_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.h, v17.h, v18.h, v19.h }[%c9], [%8]\n\tfmov %d0, d16\n\tfmov %d1, d17\n\tfmov %d2, d18\n\tfmov %d3, d19" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

#define vld4_lane_p64(__p0, __p1, __p2) __extension__ ({ \
    const poly64_t * __s0 = (__p0); \
    poly64x1x4_t __s1 = (__p1); \
    poly64x1x4_t __ret; \
    poly64x1_t __s1_0 = __s1.val[0]; \
    poly64x1_t __s1_1 = __s1.val[1]; \
    poly64x1_t __s1_2 = __s1.val[2]; \
    poly64x1_t __s1_3 = __s1.val[3]; \
    poly64x1_t __ret_0; \
    poly64x1_t __ret_1; \
    poly64x1_t __ret_2; \
    poly64x1_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.d, v17.d, v18.d, v19.d }[0], [%8]\n\tfmov %d0, d16\n\tfmov %d1, d17\n\tfmov %d2, d18\n\tfmov %d3, d19" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

#define vld4_lane_p8(__p0, __p1, __p2) __extension__ ({ \
    const poly8_t * __s0 = (__p0); \
    poly8x8x4_t __s1 = (__p1); \
    poly8x8x4_t __ret; \
    poly8x8_t __s1_0 = __s1.val[0]; \
    poly8x8_t __s1_1 = __s1.val[1]; \
    poly8x8_t __s1_2 = __s1.val[2]; \
    poly8x8_t __s1_3 = __s1.val[3]; \
    poly8x8_t __ret_0; \
    poly8x8_t __ret_1; \
    poly8x8_t __ret_2; \
    poly8x8_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.b, v17.b, v18.b, v19.b }[%c9], [%8]\n\tfmov %d0, d16\n\tfmov %d1, d17\n\tfmov %d2, d18\n\tfmov %d3, d19" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

#define vld4_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    const int16_t * __s0 = (__p0); \
    int16x4x4_t __s1 = (__p1); \
    int16x4x4_t __ret; \
    int16x4_t __s1_0 = __s1.val[0]; \
    int16x4_t __s1_1 = __s1.val[1]; \
    int16x4_t __s1_2 = __s1.val[2]; \
    int16x4_t __s1_3 = __s1.val[3]; \
    int16x4_t __ret_0; \
    int16x4_t __ret_1; \
    int16x4_t __ret_2; \
    int16x4_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.h, v17.h, v18.h, v19.h }[%c9], [%8]\n\tfmov %d0, d16\n\tfmov %d1, d17\n\tfmov %d2, d18\n\tfmov %d3, d19" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

#define vld4_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    const int32_t * __s0 = (__p0); \
    int32x2x4_t __s1 = (__p1); \
    int32x2x4_t __ret; \
    int32x2_t __s1_0 = __s1.val[0]; \
    int32x2_t __s1_1 = __s1.val[1]; \
    int32x2_t __s1_2 = __s1.val[2]; \
    int32x2_t __s1_3 = __s1.val[3]; \
    int32x2_t __ret_0; \
    int32x2_t __ret_1; \
    int32x2_t __ret_2; \
    int32x2_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.s, v17.s, v18.s, v19.s }[%c9], [%8]\n\tfmov %d0, d16\n\tfmov %d1, d17\n\tfmov %d2, d18\n\tfmov %d3, d19" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

#define vld4_lane_s64(__p0, __p1, __p2) __extension__ ({ \
    const int64_t * __s0 = (__p0); \
    int64x1x4_t __s1 = (__p1); \
    int64x1x4_t __ret; \
    int64x1_t __s1_0 = __s1.val[0]; \
    int64x1_t __s1_1 = __s1.val[1]; \
    int64x1_t __s1_2 = __s1.val[2]; \
    int64x1_t __s1_3 = __s1.val[3]; \
    int64x1_t __ret_0; \
    int64x1_t __ret_1; \
    int64x1_t __ret_2; \
    int64x1_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.d, v17.d, v18.d, v19.d }[0], [%8]\n\tfmov %d0, d16\n\tfmov %d1, d17\n\tfmov %d2, d18\n\tfmov %d3, d19" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

#define vld4_lane_s8(__p0, __p1, __p2) __extension__ ({ \
    const int8_t * __s0 = (__p0); \
    int8x8x4_t __s1 = (__p1); \
    int8x8x4_t __ret; \
    int8x8_t __s1_0 = __s1.val[0]; \
    int8x8_t __s1_1 = __s1.val[1]; \
    int8x8_t __s1_2 = __s1.val[2]; \
    int8x8_t __s1_3 = __s1.val[3]; \
    int8x8_t __ret_0; \
    int8x8_t __ret_1; \
    int8x8_t __ret_2; \
    int8x8_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.b, v17.b, v18.b, v19.b }[%c9], [%8]\n\tfmov %d0, d16\n\tfmov %d1, d17\n\tfmov %d2, d18\n\tfmov %d3, d19" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

#define vld4_lane_u16(__p0, __p1, __p2) __extension__ ({ \
    const uint16_t * __s0 = (__p0); \
    uint16x4x4_t __s1 = (__p1); \
    uint16x4x4_t __ret; \
    uint16x4_t __s1_0 = __s1.val[0]; \
    uint16x4_t __s1_1 = __s1.val[1]; \
    uint16x4_t __s1_2 = __s1.val[2]; \
    uint16x4_t __s1_3 = __s1.val[3]; \
    uint16x4_t __ret_0; \
    uint16x4_t __ret_1; \
    uint16x4_t __ret_2; \
    uint16x4_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.h, v17.h, v18.h, v19.h }[%c9], [%8]\n\tfmov %d0, d16\n\tfmov %d1, d17\n\tfmov %d2, d18\n\tfmov %d3, d19" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

#define vld4_lane_u32(__p0, __p1, __p2) __extension__ ({ \
    const uint32_t * __s0 = (__p0); \
    uint32x2x4_t __s1 = (__p1); \
    uint32x2x4_t __ret; \
    uint32x2_t __s1_0 = __s1.val[0]; \
    uint32x2_t __s1_1 = __s1.val[1]; \
    uint32x2_t __s1_2 = __s1.val[2]; \
    uint32x2_t __s1_3 = __s1.val[3]; \
    uint32x2_t __ret_0; \
    uint32x2_t __ret_1; \
    uint32x2_t __ret_2; \
    uint32x2_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.s, v17.s, v18.s, v19.s }[%c9], [%8]\n\tfmov %d0, d16\n\tfmov %d1, d17\n\tfmov %d2, d18\n\tfmov %d3, d19" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

#define vld4_lane_u64(__p0, __p1, __p2) __extension__ ({ \
    const uint64_t * __s0 = (__p0); \
    uint64x1x4_t __s1 = (__p1); \
    uint64x1x4_t __ret; \
    uint64x1_t __s1_0 = __s1.val[0]; \
    uint64x1_t __s1_1 = __s1.val[1]; \
    uint64x1_t __s1_2 = __s1.val[2]; \
    uint64x1_t __s1_3 = __s1.val[3]; \
    uint64x1_t __ret_0; \
    uint64x1_t __ret_1; \
    uint64x1_t __ret_2; \
    uint64x1_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.d, v17.d, v18.d, v19.d }[0], [%8]\n\tfmov %d0, d16\n\tfmov %d1, d17\n\tfmov %d2, d18\n\tfmov %d3, d19" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

#define vld4_lane_u8(__p0, __p1, __p2) __extension__ ({ \
    const uint8_t * __s0 = (__p0); \
    uint8x8x4_t __s1 = (__p1); \
    uint8x8x4_t __ret; \
    uint8x8_t __s1_0 = __s1.val[0]; \
    uint8x8_t __s1_1 = __s1.val[1]; \
    uint8x8_t __s1_2 = __s1.val[2]; \
    uint8x8_t __s1_3 = __s1.val[3]; \
    uint8x8_t __ret_0; \
    uint8x8_t __ret_1; \
    uint8x8_t __ret_2; \
    uint8x8_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.b, v17.b, v18.b, v19.b }[%c9], [%8]\n\tfmov %d0, d16\n\tfmov %d1, d17\n\tfmov %d2, d18\n\tfmov %d3, d19" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

__CCC_NEON_FN poly16x4x4_t
vld4_p16(const poly16_t *__s0)
{
    poly16x4x4_t __ret;
    poly16x4_t __ret_0;
    poly16x4_t __ret_1;
    poly16x4_t __ret_2;
    poly16x4_t __ret_3;
    __asm__("ld4 { v16.4h, v17.4h, v18.4h, v19.4h }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN poly64x1x4_t
vld4_p64(const poly64_t *__s0)
{
    poly64x1x4_t __ret;
    poly64x1_t __ret_0;
    poly64x1_t __ret_1;
    poly64x1_t __ret_2;
    poly64x1_t __ret_3;
    __asm__("ld1 { v16.1d, v17.1d, v18.1d, v19.1d }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN poly8x8x4_t
vld4_p8(const poly8_t *__s0)
{
    poly8x8x4_t __ret;
    poly8x8_t __ret_0;
    poly8x8_t __ret_1;
    poly8x8_t __ret_2;
    poly8x8_t __ret_3;
    __asm__("ld4 { v16.8b, v17.8b, v18.8b, v19.8b }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN int16x4x4_t
vld4_s16(const int16_t *__s0)
{
    int16x4x4_t __ret;
    int16x4_t __ret_0;
    int16x4_t __ret_1;
    int16x4_t __ret_2;
    int16x4_t __ret_3;
    __asm__("ld4 { v16.4h, v17.4h, v18.4h, v19.4h }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN int32x2x4_t
vld4_s32(const int32_t *__s0)
{
    int32x2x4_t __ret;
    int32x2_t __ret_0;
    int32x2_t __ret_1;
    int32x2_t __ret_2;
    int32x2_t __ret_3;
    __asm__("ld4 { v16.2s, v17.2s, v18.2s, v19.2s }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN int64x1x4_t
vld4_s64(const int64_t *__s0)
{
    int64x1x4_t __ret;
    int64x1_t __ret_0;
    int64x1_t __ret_1;
    int64x1_t __ret_2;
    int64x1_t __ret_3;
    __asm__("ld1 { v16.1d, v17.1d, v18.1d, v19.1d }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN int8x8x4_t
vld4_s8(const int8_t *__s0)
{
    int8x8x4_t __ret;
    int8x8_t __ret_0;
    int8x8_t __ret_1;
    int8x8_t __ret_2;
    int8x8_t __ret_3;
    __asm__("ld4 { v16.8b, v17.8b, v18.8b, v19.8b }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN uint16x4x4_t
vld4_u16(const uint16_t *__s0)
{
    uint16x4x4_t __ret;
    uint16x4_t __ret_0;
    uint16x4_t __ret_1;
    uint16x4_t __ret_2;
    uint16x4_t __ret_3;
    __asm__("ld4 { v16.4h, v17.4h, v18.4h, v19.4h }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN uint64x1x4_t
vld4_u64(const uint64_t *__s0)
{
    uint64x1x4_t __ret;
    uint64x1_t __ret_0;
    uint64x1_t __ret_1;
    uint64x1_t __ret_2;
    uint64x1_t __ret_3;
    __asm__("ld1 { v16.1d, v17.1d, v18.1d, v19.1d }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN uint8x8x4_t
vld4_u8(const uint8_t *__s0)
{
    uint8x8x4_t __ret;
    uint8x8_t __ret_0;
    uint8x8_t __ret_1;
    uint8x8_t __ret_2;
    uint8x8_t __ret_3;
    __asm__("ld4 { v16.8b, v17.8b, v18.8b, v19.8b }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN float32x4x4_t
vld4q_dup_f32(const float32_t *__s0)
{
    float32x4x4_t __ret;
    float32x4_t __ret_0;
    float32x4_t __ret_1;
    float32x4_t __ret_2;
    float32x4_t __ret_3;
    __asm__("ld4r { v16.4s, v17.4s, v18.4s, v19.4s }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN float64x2x4_t
vld4q_dup_f64(const float64_t *__s0)
{
    float64x2x4_t __ret;
    float64x2_t __ret_0;
    float64x2_t __ret_1;
    float64x2_t __ret_2;
    float64x2_t __ret_3;
    __asm__("ld4r { v16.2d, v17.2d, v18.2d, v19.2d }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN poly16x8x4_t
vld4q_dup_p16(const poly16_t *__s0)
{
    poly16x8x4_t __ret;
    poly16x8_t __ret_0;
    poly16x8_t __ret_1;
    poly16x8_t __ret_2;
    poly16x8_t __ret_3;
    __asm__("ld4r { v16.8h, v17.8h, v18.8h, v19.8h }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN poly64x2x4_t
vld4q_dup_p64(const poly64_t *__s0)
{
    poly64x2x4_t __ret;
    poly64x2_t __ret_0;
    poly64x2_t __ret_1;
    poly64x2_t __ret_2;
    poly64x2_t __ret_3;
    __asm__("ld4r { v16.2d, v17.2d, v18.2d, v19.2d }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN poly8x16x4_t
vld4q_dup_p8(const poly8_t *__s0)
{
    poly8x16x4_t __ret;
    poly8x16_t __ret_0;
    poly8x16_t __ret_1;
    poly8x16_t __ret_2;
    poly8x16_t __ret_3;
    __asm__("ld4r { v16.16b, v17.16b, v18.16b, v19.16b }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN int16x8x4_t
vld4q_dup_s16(const int16_t *__s0)
{
    int16x8x4_t __ret;
    int16x8_t __ret_0;
    int16x8_t __ret_1;
    int16x8_t __ret_2;
    int16x8_t __ret_3;
    __asm__("ld4r { v16.8h, v17.8h, v18.8h, v19.8h }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN int32x4x4_t
vld4q_dup_s32(const int32_t *__s0)
{
    int32x4x4_t __ret;
    int32x4_t __ret_0;
    int32x4_t __ret_1;
    int32x4_t __ret_2;
    int32x4_t __ret_3;
    __asm__("ld4r { v16.4s, v17.4s, v18.4s, v19.4s }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN int64x2x4_t
vld4q_dup_s64(const int64_t *__s0)
{
    int64x2x4_t __ret;
    int64x2_t __ret_0;
    int64x2_t __ret_1;
    int64x2_t __ret_2;
    int64x2_t __ret_3;
    __asm__("ld4r { v16.2d, v17.2d, v18.2d, v19.2d }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN int8x16x4_t
vld4q_dup_s8(const int8_t *__s0)
{
    int8x16x4_t __ret;
    int8x16_t __ret_0;
    int8x16_t __ret_1;
    int8x16_t __ret_2;
    int8x16_t __ret_3;
    __asm__("ld4r { v16.16b, v17.16b, v18.16b, v19.16b }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN uint16x8x4_t
vld4q_dup_u16(const uint16_t *__s0)
{
    uint16x8x4_t __ret;
    uint16x8_t __ret_0;
    uint16x8_t __ret_1;
    uint16x8_t __ret_2;
    uint16x8_t __ret_3;
    __asm__("ld4r { v16.8h, v17.8h, v18.8h, v19.8h }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN uint32x4x4_t
vld4q_dup_u32(const uint32_t *__s0)
{
    uint32x4x4_t __ret;
    uint32x4_t __ret_0;
    uint32x4_t __ret_1;
    uint32x4_t __ret_2;
    uint32x4_t __ret_3;
    __asm__("ld4r { v16.4s, v17.4s, v18.4s, v19.4s }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN uint64x2x4_t
vld4q_dup_u64(const uint64_t *__s0)
{
    uint64x2x4_t __ret;
    uint64x2_t __ret_0;
    uint64x2_t __ret_1;
    uint64x2_t __ret_2;
    uint64x2_t __ret_3;
    __asm__("ld4r { v16.2d, v17.2d, v18.2d, v19.2d }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN uint8x16x4_t
vld4q_dup_u8(const uint8_t *__s0)
{
    uint8x16x4_t __ret;
    uint8x16_t __ret_0;
    uint8x16_t __ret_1;
    uint8x16_t __ret_2;
    uint8x16_t __ret_3;
    __asm__("ld4r { v16.16b, v17.16b, v18.16b, v19.16b }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN float32x4x4_t
vld4q_f32(const float32_t *__s0)
{
    float32x4x4_t __ret;
    float32x4_t __ret_0;
    float32x4_t __ret_1;
    float32x4_t __ret_2;
    float32x4_t __ret_3;
    __asm__("ld4 { v16.4s, v17.4s, v18.4s, v19.4s }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN float64x2x4_t
vld4q_f64(const float64_t *__s0)
{
    float64x2x4_t __ret;
    float64x2_t __ret_0;
    float64x2_t __ret_1;
    float64x2_t __ret_2;
    float64x2_t __ret_3;
    __asm__("ld4 { v16.2d, v17.2d, v18.2d, v19.2d }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

#define vld4q_lane_f32(__p0, __p1, __p2) __extension__ ({ \
    const float32_t * __s0 = (__p0); \
    float32x4x4_t __s1 = (__p1); \
    float32x4x4_t __ret; \
    float32x4_t __s1_0 = __s1.val[0]; \
    float32x4_t __s1_1 = __s1.val[1]; \
    float32x4_t __s1_2 = __s1.val[2]; \
    float32x4_t __s1_3 = __s1.val[3]; \
    float32x4_t __ret_0; \
    float32x4_t __ret_1; \
    float32x4_t __ret_2; \
    float32x4_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.s, v17.s, v18.s, v19.s }[%c9], [%8]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

#define vld4q_lane_f64(__p0, __p1, __p2) __extension__ ({ \
    const float64_t * __s0 = (__p0); \
    float64x2x4_t __s1 = (__p1); \
    float64x2x4_t __ret; \
    float64x2_t __s1_0 = __s1.val[0]; \
    float64x2_t __s1_1 = __s1.val[1]; \
    float64x2_t __s1_2 = __s1.val[2]; \
    float64x2_t __s1_3 = __s1.val[3]; \
    float64x2_t __ret_0; \
    float64x2_t __ret_1; \
    float64x2_t __ret_2; \
    float64x2_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.d, v17.d, v18.d, v19.d }[%c9], [%8]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

#define vld4q_lane_p16(__p0, __p1, __p2) __extension__ ({ \
    const poly16_t * __s0 = (__p0); \
    poly16x8x4_t __s1 = (__p1); \
    poly16x8x4_t __ret; \
    poly16x8_t __s1_0 = __s1.val[0]; \
    poly16x8_t __s1_1 = __s1.val[1]; \
    poly16x8_t __s1_2 = __s1.val[2]; \
    poly16x8_t __s1_3 = __s1.val[3]; \
    poly16x8_t __ret_0; \
    poly16x8_t __ret_1; \
    poly16x8_t __ret_2; \
    poly16x8_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.h, v17.h, v18.h, v19.h }[%c9], [%8]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

#define vld4q_lane_p64(__p0, __p1, __p2) __extension__ ({ \
    const poly64_t * __s0 = (__p0); \
    poly64x2x4_t __s1 = (__p1); \
    poly64x2x4_t __ret; \
    poly64x2_t __s1_0 = __s1.val[0]; \
    poly64x2_t __s1_1 = __s1.val[1]; \
    poly64x2_t __s1_2 = __s1.val[2]; \
    poly64x2_t __s1_3 = __s1.val[3]; \
    poly64x2_t __ret_0; \
    poly64x2_t __ret_1; \
    poly64x2_t __ret_2; \
    poly64x2_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.d, v17.d, v18.d, v19.d }[%c9], [%8]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

#define vld4q_lane_p8(__p0, __p1, __p2) __extension__ ({ \
    const poly8_t * __s0 = (__p0); \
    poly8x16x4_t __s1 = (__p1); \
    poly8x16x4_t __ret; \
    poly8x16_t __s1_0 = __s1.val[0]; \
    poly8x16_t __s1_1 = __s1.val[1]; \
    poly8x16_t __s1_2 = __s1.val[2]; \
    poly8x16_t __s1_3 = __s1.val[3]; \
    poly8x16_t __ret_0; \
    poly8x16_t __ret_1; \
    poly8x16_t __ret_2; \
    poly8x16_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.b, v17.b, v18.b, v19.b }[%c9], [%8]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

#define vld4q_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    const int16_t * __s0 = (__p0); \
    int16x8x4_t __s1 = (__p1); \
    int16x8x4_t __ret; \
    int16x8_t __s1_0 = __s1.val[0]; \
    int16x8_t __s1_1 = __s1.val[1]; \
    int16x8_t __s1_2 = __s1.val[2]; \
    int16x8_t __s1_3 = __s1.val[3]; \
    int16x8_t __ret_0; \
    int16x8_t __ret_1; \
    int16x8_t __ret_2; \
    int16x8_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.h, v17.h, v18.h, v19.h }[%c9], [%8]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

#define vld4q_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    const int32_t * __s0 = (__p0); \
    int32x4x4_t __s1 = (__p1); \
    int32x4x4_t __ret; \
    int32x4_t __s1_0 = __s1.val[0]; \
    int32x4_t __s1_1 = __s1.val[1]; \
    int32x4_t __s1_2 = __s1.val[2]; \
    int32x4_t __s1_3 = __s1.val[3]; \
    int32x4_t __ret_0; \
    int32x4_t __ret_1; \
    int32x4_t __ret_2; \
    int32x4_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.s, v17.s, v18.s, v19.s }[%c9], [%8]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

#define vld4q_lane_s64(__p0, __p1, __p2) __extension__ ({ \
    const int64_t * __s0 = (__p0); \
    int64x2x4_t __s1 = (__p1); \
    int64x2x4_t __ret; \
    int64x2_t __s1_0 = __s1.val[0]; \
    int64x2_t __s1_1 = __s1.val[1]; \
    int64x2_t __s1_2 = __s1.val[2]; \
    int64x2_t __s1_3 = __s1.val[3]; \
    int64x2_t __ret_0; \
    int64x2_t __ret_1; \
    int64x2_t __ret_2; \
    int64x2_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.d, v17.d, v18.d, v19.d }[%c9], [%8]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

#define vld4q_lane_s8(__p0, __p1, __p2) __extension__ ({ \
    const int8_t * __s0 = (__p0); \
    int8x16x4_t __s1 = (__p1); \
    int8x16x4_t __ret; \
    int8x16_t __s1_0 = __s1.val[0]; \
    int8x16_t __s1_1 = __s1.val[1]; \
    int8x16_t __s1_2 = __s1.val[2]; \
    int8x16_t __s1_3 = __s1.val[3]; \
    int8x16_t __ret_0; \
    int8x16_t __ret_1; \
    int8x16_t __ret_2; \
    int8x16_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.b, v17.b, v18.b, v19.b }[%c9], [%8]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

#define vld4q_lane_u16(__p0, __p1, __p2) __extension__ ({ \
    const uint16_t * __s0 = (__p0); \
    uint16x8x4_t __s1 = (__p1); \
    uint16x8x4_t __ret; \
    uint16x8_t __s1_0 = __s1.val[0]; \
    uint16x8_t __s1_1 = __s1.val[1]; \
    uint16x8_t __s1_2 = __s1.val[2]; \
    uint16x8_t __s1_3 = __s1.val[3]; \
    uint16x8_t __ret_0; \
    uint16x8_t __ret_1; \
    uint16x8_t __ret_2; \
    uint16x8_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.h, v17.h, v18.h, v19.h }[%c9], [%8]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

#define vld4q_lane_u32(__p0, __p1, __p2) __extension__ ({ \
    const uint32_t * __s0 = (__p0); \
    uint32x4x4_t __s1 = (__p1); \
    uint32x4x4_t __ret; \
    uint32x4_t __s1_0 = __s1.val[0]; \
    uint32x4_t __s1_1 = __s1.val[1]; \
    uint32x4_t __s1_2 = __s1.val[2]; \
    uint32x4_t __s1_3 = __s1.val[3]; \
    uint32x4_t __ret_0; \
    uint32x4_t __ret_1; \
    uint32x4_t __ret_2; \
    uint32x4_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.s, v17.s, v18.s, v19.s }[%c9], [%8]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

#define vld4q_lane_u64(__p0, __p1, __p2) __extension__ ({ \
    const uint64_t * __s0 = (__p0); \
    uint64x2x4_t __s1 = (__p1); \
    uint64x2x4_t __ret; \
    uint64x2_t __s1_0 = __s1.val[0]; \
    uint64x2_t __s1_1 = __s1.val[1]; \
    uint64x2_t __s1_2 = __s1.val[2]; \
    uint64x2_t __s1_3 = __s1.val[3]; \
    uint64x2_t __ret_0; \
    uint64x2_t __ret_1; \
    uint64x2_t __ret_2; \
    uint64x2_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.d, v17.d, v18.d, v19.d }[%c9], [%8]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

#define vld4q_lane_u8(__p0, __p1, __p2) __extension__ ({ \
    const uint8_t * __s0 = (__p0); \
    uint8x16x4_t __s1 = (__p1); \
    uint8x16x4_t __ret; \
    uint8x16_t __s1_0 = __s1.val[0]; \
    uint8x16_t __s1_1 = __s1.val[1]; \
    uint8x16_t __s1_2 = __s1.val[2]; \
    uint8x16_t __s1_3 = __s1.val[3]; \
    uint8x16_t __ret_0; \
    uint8x16_t __ret_1; \
    uint8x16_t __ret_2; \
    uint8x16_t __ret_3; \
    __asm__("mov v16.16b, %4.16b\n\tmov v17.16b, %5.16b\n\tmov v18.16b, %6.16b\n\tmov v19.16b, %7.16b\n\tld4 { v16.b, v17.b, v18.b, v19.b }[%c9], [%8]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
    __ret.val[0] = __ret_0; \
    __ret.val[1] = __ret_1; \
    __ret.val[2] = __ret_2; \
    __ret.val[3] = __ret_3; \
    __ret; \
})

__CCC_NEON_FN poly16x8x4_t
vld4q_p16(const poly16_t *__s0)
{
    poly16x8x4_t __ret;
    poly16x8_t __ret_0;
    poly16x8_t __ret_1;
    poly16x8_t __ret_2;
    poly16x8_t __ret_3;
    __asm__("ld4 { v16.8h, v17.8h, v18.8h, v19.8h }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN poly64x2x4_t
vld4q_p64(const poly64_t *__s0)
{
    poly64x2x4_t __ret;
    poly64x2_t __ret_0;
    poly64x2_t __ret_1;
    poly64x2_t __ret_2;
    poly64x2_t __ret_3;
    __asm__("ld4 { v16.2d, v17.2d, v18.2d, v19.2d }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN poly8x16x4_t
vld4q_p8(const poly8_t *__s0)
{
    poly8x16x4_t __ret;
    poly8x16_t __ret_0;
    poly8x16_t __ret_1;
    poly8x16_t __ret_2;
    poly8x16_t __ret_3;
    __asm__("ld4 { v16.16b, v17.16b, v18.16b, v19.16b }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN int16x8x4_t
vld4q_s16(const int16_t *__s0)
{
    int16x8x4_t __ret;
    int16x8_t __ret_0;
    int16x8_t __ret_1;
    int16x8_t __ret_2;
    int16x8_t __ret_3;
    __asm__("ld4 { v16.8h, v17.8h, v18.8h, v19.8h }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN int32x4x4_t
vld4q_s32(const int32_t *__s0)
{
    int32x4x4_t __ret;
    int32x4_t __ret_0;
    int32x4_t __ret_1;
    int32x4_t __ret_2;
    int32x4_t __ret_3;
    __asm__("ld4 { v16.4s, v17.4s, v18.4s, v19.4s }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN int64x2x4_t
vld4q_s64(const int64_t *__s0)
{
    int64x2x4_t __ret;
    int64x2_t __ret_0;
    int64x2_t __ret_1;
    int64x2_t __ret_2;
    int64x2_t __ret_3;
    __asm__("ld4 { v16.2d, v17.2d, v18.2d, v19.2d }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN int8x16x4_t
vld4q_s8(const int8_t *__s0)
{
    int8x16x4_t __ret;
    int8x16_t __ret_0;
    int8x16_t __ret_1;
    int8x16_t __ret_2;
    int8x16_t __ret_3;
    __asm__("ld4 { v16.16b, v17.16b, v18.16b, v19.16b }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN uint16x8x4_t
vld4q_u16(const uint16_t *__s0)
{
    uint16x8x4_t __ret;
    uint16x8_t __ret_0;
    uint16x8_t __ret_1;
    uint16x8_t __ret_2;
    uint16x8_t __ret_3;
    __asm__("ld4 { v16.8h, v17.8h, v18.8h, v19.8h }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN uint32x4x4_t
vld4q_u32(const uint32_t *__s0)
{
    uint32x4x4_t __ret;
    uint32x4_t __ret_0;
    uint32x4_t __ret_1;
    uint32x4_t __ret_2;
    uint32x4_t __ret_3;
    __asm__("ld4 { v16.4s, v17.4s, v18.4s, v19.4s }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN uint64x2x4_t
vld4q_u64(const uint64_t *__s0)
{
    uint64x2x4_t __ret;
    uint64x2_t __ret_0;
    uint64x2_t __ret_1;
    uint64x2_t __ret_2;
    uint64x2_t __ret_3;
    __asm__("ld4 { v16.2d, v17.2d, v18.2d, v19.2d }, [%4]\n\tmov %0.16b, v16.16b\n\tmov %1.16b, v17.16b\n\tmov %2.16b, v18.16b\n\tmov %3.16b, v19.16b" : "=&w"(__ret_0), "=&w"(__ret_1), "=&w"(__ret_2), "=&w"(__ret_3) : "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    __ret.val[2] = __ret_2;
    __ret.val[3] = __ret_3;
    return __ret;
}

__CCC_NEON_FN float32x2_t
vmax_f32(float32x2_t __s0, float32x2_t __s1)
{
    float32x2_t __ret;
    __asm__("fmax %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x1_t
vmax_f64(float64x1_t __s0, float64x1_t __s1)
{
    float64x1_t __ret;
    __asm__("fmax %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vmax_s16(int16x4_t __s0, int16x4_t __s1)
{
    int16x4_t __ret;
    __asm__("smax %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vmax_s32(int32x2_t __s0, int32x2_t __s1)
{
    int32x2_t __ret;
    __asm__("smax %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vmax_s8(int8x8_t __s0, int8x8_t __s1)
{
    int8x8_t __ret;
    __asm__("smax %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vmax_u16(uint16x4_t __s0, uint16x4_t __s1)
{
    uint16x4_t __ret;
    __asm__("umax %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vmax_u32(uint32x2_t __s0, uint32x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("umax %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vmax_u8(uint8x8_t __s0, uint8x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("umax %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32x2_t
vmaxnm_f32(float32x2_t __s0, float32x2_t __s1)
{
    float32x2_t __ret;
    __asm__("fmaxnm %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x1_t
vmaxnm_f64(float64x1_t __s0, float64x1_t __s1)
{
    float64x1_t __ret;
    __asm__("fmaxnm %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vmaxnmq_f32(float32x4_t __s0, float32x4_t __s1)
{
    float32x4_t __ret;
    __asm__("fmaxnm %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vmaxnmq_f64(float64x2_t __s0, float64x2_t __s1)
{
    float64x2_t __ret;
    __asm__("fmaxnm %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32_t
vmaxnmv_f32(float32x2_t __s0)
{
    float32_t __ret;
    __asm__("fmaxnmp %s0, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32_t
vmaxnmvq_f32(float32x4_t __s0)
{
    float32_t __ret;
    __asm__("fmaxnmv %s0, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64_t
vmaxnmvq_f64(float64x2_t __s0)
{
    float64_t __ret;
    __asm__("fmaxnmp %d0, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vmaxq_f32(float32x4_t __s0, float32x4_t __s1)
{
    float32x4_t __ret;
    __asm__("fmax %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vmaxq_f64(float64x2_t __s0, float64x2_t __s1)
{
    float64x2_t __ret;
    __asm__("fmax %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vmaxq_s32(int32x4_t __s0, int32x4_t __s1)
{
    int32x4_t __ret;
    __asm__("smax %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vmaxq_s8(int8x16_t __s0, int8x16_t __s1)
{
    int8x16_t __ret;
    __asm__("smax %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vmaxq_u32(uint32x4_t __s0, uint32x4_t __s1)
{
    uint32x4_t __ret;
    __asm__("umax %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32_t
vmaxv_f32(float32x2_t __s0)
{
    float32_t __ret;
    __asm__("fmaxp %s0, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int16_t
vmaxv_s16(int16x4_t __s0)
{
    int __ret;
    __asm__("smaxv %h1, %1.4h\n\tsmov %w0, %1.h[0]" : "=&r"(__ret), "+&w"(__s0) : );
    return (int16_t)__ret;
}

__CCC_NEON_FN int32_t
vmaxv_s32(int32x2_t __s0)
{
    int __ret;
    __asm__("smaxp %1.2s, %1.2s, %1.2s\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : );
    return (int32_t)__ret;
}

__CCC_NEON_FN int8_t
vmaxv_s8(int8x8_t __s0)
{
    int __ret;
    __asm__("smaxv %b1, %1.8b\n\tsmov %w0, %1.b[0]" : "=&r"(__ret), "+&w"(__s0) : );
    return (int8_t)__ret;
}

__CCC_NEON_FN uint16_t
vmaxv_u16(uint16x4_t __s0)
{
    int __ret;
    __asm__("umaxv %h1, %1.4h\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : );
    return (uint16_t)__ret;
}

__CCC_NEON_FN uint32_t
vmaxv_u32(uint32x2_t __s0)
{
    int __ret;
    __asm__("umaxp %1.2s, %1.2s, %1.2s\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : );
    return (uint32_t)__ret;
}

__CCC_NEON_FN uint8_t
vmaxv_u8(uint8x8_t __s0)
{
    int __ret;
    __asm__("umaxv %b1, %1.8b\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : );
    return (uint8_t)__ret;
}

__CCC_NEON_FN float32_t
vmaxvq_f32(float32x4_t __s0)
{
    float32_t __ret;
    __asm__("fmaxv %s0, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64_t
vmaxvq_f64(float64x2_t __s0)
{
    float64_t __ret;
    __asm__("fmaxp %d0, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int32_t
vmaxvq_s32(int32x4_t __s0)
{
    int __ret;
    __asm__("smaxv %s1, %1.4s\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : );
    return (int32_t)__ret;
}

__CCC_NEON_FN int8_t
vmaxvq_s8(int8x16_t __s0)
{
    int __ret;
    __asm__("smaxv %b1, %1.16b\n\tsmov %w0, %1.b[0]" : "=&r"(__ret), "+&w"(__s0) : );
    return (int8_t)__ret;
}

__CCC_NEON_FN float32x2_t
vmin_f32(float32x2_t __s0, float32x2_t __s1)
{
    float32x2_t __ret;
    __asm__("fmin %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x1_t
vmin_f64(float64x1_t __s0, float64x1_t __s1)
{
    float64x1_t __ret;
    __asm__("fmin %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vmin_s16(int16x4_t __s0, int16x4_t __s1)
{
    int16x4_t __ret;
    __asm__("smin %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vmin_s32(int32x2_t __s0, int32x2_t __s1)
{
    int32x2_t __ret;
    __asm__("smin %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vmin_s8(int8x8_t __s0, int8x8_t __s1)
{
    int8x8_t __ret;
    __asm__("smin %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vmin_u16(uint16x4_t __s0, uint16x4_t __s1)
{
    uint16x4_t __ret;
    __asm__("umin %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vmin_u32(uint32x2_t __s0, uint32x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("umin %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vmin_u8(uint8x8_t __s0, uint8x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("umin %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32x2_t
vminnm_f32(float32x2_t __s0, float32x2_t __s1)
{
    float32x2_t __ret;
    __asm__("fminnm %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x1_t
vminnm_f64(float64x1_t __s0, float64x1_t __s1)
{
    float64x1_t __ret;
    __asm__("fminnm %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vminnmq_f32(float32x4_t __s0, float32x4_t __s1)
{
    float32x4_t __ret;
    __asm__("fminnm %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vminnmq_f64(float64x2_t __s0, float64x2_t __s1)
{
    float64x2_t __ret;
    __asm__("fminnm %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32_t
vminnmv_f32(float32x2_t __s0)
{
    float32_t __ret;
    __asm__("fminnmp %s0, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32_t
vminnmvq_f32(float32x4_t __s0)
{
    float32_t __ret;
    __asm__("fminnmv %s0, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64_t
vminnmvq_f64(float64x2_t __s0)
{
    float64_t __ret;
    __asm__("fminnmp %d0, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vminq_f32(float32x4_t __s0, float32x4_t __s1)
{
    float32x4_t __ret;
    __asm__("fmin %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vminq_f64(float64x2_t __s0, float64x2_t __s1)
{
    float64x2_t __ret;
    __asm__("fmin %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vminq_s32(int32x4_t __s0, int32x4_t __s1)
{
    int32x4_t __ret;
    __asm__("smin %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vminq_s8(int8x16_t __s0, int8x16_t __s1)
{
    int8x16_t __ret;
    __asm__("smin %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vminq_u32(uint32x4_t __s0, uint32x4_t __s1)
{
    uint32x4_t __ret;
    __asm__("umin %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vminq_u8(uint8x16_t __s0, uint8x16_t __s1)
{
    uint8x16_t __ret;
    __asm__("umin %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32_t
vminv_f32(float32x2_t __s0)
{
    float32_t __ret;
    __asm__("fminp %s0, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int16_t
vminv_s16(int16x4_t __s0)
{
    int __ret;
    __asm__("sminv %h1, %1.4h\n\tsmov %w0, %1.h[0]" : "=&r"(__ret), "+&w"(__s0) : );
    return (int16_t)__ret;
}

__CCC_NEON_FN int32_t
vminv_s32(int32x2_t __s0)
{
    int __ret;
    __asm__("sminp %1.2s, %1.2s, %1.2s\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : );
    return (int32_t)__ret;
}

__CCC_NEON_FN int8_t
vminv_s8(int8x8_t __s0)
{
    int __ret;
    __asm__("sminv %b1, %1.8b\n\tsmov %w0, %1.b[0]" : "=&r"(__ret), "+&w"(__s0) : );
    return (int8_t)__ret;
}

__CCC_NEON_FN uint16_t
vminv_u16(uint16x4_t __s0)
{
    int __ret;
    __asm__("uminv %h1, %1.4h\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : );
    return (uint16_t)__ret;
}

__CCC_NEON_FN uint32_t
vminv_u32(uint32x2_t __s0)
{
    int __ret;
    __asm__("uminp %1.2s, %1.2s, %1.2s\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : );
    return (uint32_t)__ret;
}

__CCC_NEON_FN uint8_t
vminv_u8(uint8x8_t __s0)
{
    int __ret;
    __asm__("uminv %b1, %1.8b\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : );
    return (uint8_t)__ret;
}

__CCC_NEON_FN float32_t
vminvq_f32(float32x4_t __s0)
{
    float32_t __ret;
    __asm__("fminv %s0, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64_t
vminvq_f64(float64x2_t __s0)
{
    float64_t __ret;
    __asm__("fminp %d0, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int16_t
vminvq_s16(int16x8_t __s0)
{
    int __ret;
    __asm__("sminv %h1, %1.8h\n\tsmov %w0, %1.h[0]" : "=&r"(__ret), "+&w"(__s0) : );
    return (int16_t)__ret;
}

__CCC_NEON_FN int32_t
vminvq_s32(int32x4_t __s0)
{
    int __ret;
    __asm__("sminv %s1, %1.4s\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : );
    return (int32_t)__ret;
}

__CCC_NEON_FN uint16_t
vminvq_u16(uint16x8_t __s0)
{
    int __ret;
    __asm__("uminv %h1, %1.8h\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s0) : );
    return (uint16_t)__ret;
}

__CCC_NEON_FN float32x2_t
vmla_f32(float32x2_t __s0, float32x2_t __s1, float32x2_t __s2)
{
    __asm__("fmla %0.2s, %2.2s, %1.2s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN float64x1_t
vmla_f64(float64x1_t __s0, float64x1_t __s1, float64x1_t __s2)
{
    float64x1_t __ret;
    __asm__("fmadd %d0, %d2, %d3, %d1" : "=w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

#define vmla_lane_f32(__p0, __p1, __p2, __p3) __extension__ ({ \
    float32x2_t __s0 = (__p0); \
    float32x2_t __s1 = (__p1); \
    float32x2_t __s2 = (__p2); \
    __asm__("fmla %0.2s, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmla_lane_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int16x4_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tmla %0.4h, %1.4h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmla_lane_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    int32x2_t __s2 = (__p2); \
    __asm__("mla %0.2s, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmla_lane_u16(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint16x4_t __s0 = (__p0); \
    uint16x4_t __s1 = (__p1); \
    uint16x4_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tmla %0.4h, %1.4h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmla_lane_u32(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint32x2_t __s0 = (__p0); \
    uint32x2_t __s1 = (__p1); \
    uint32x2_t __s2 = (__p2); \
    __asm__("mla %0.2s, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmla_laneq_f32(__p0, __p1, __p2, __p3) __extension__ ({ \
    float32x2_t __s0 = (__p0); \
    float32x2_t __s1 = (__p1); \
    float32x4_t __s2 = (__p2); \
    __asm__("fmla %0.2s, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmla_laneq_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int16x8_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tmla %0.4h, %1.4h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmla_laneq_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    int32x4_t __s2 = (__p2); \
    __asm__("mla %0.2s, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmla_laneq_u16(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint16x4_t __s0 = (__p0); \
    uint16x4_t __s1 = (__p1); \
    uint16x8_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tmla %0.4h, %1.4h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmla_laneq_u32(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint32x2_t __s0 = (__p0); \
    uint32x2_t __s1 = (__p1); \
    uint32x4_t __s2 = (__p2); \
    __asm__("mla %0.2s, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmlal_high_lane_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int16x4_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tsmlal2 %0.4s, %1.8h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmlal_high_lane_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int32x2_t __s2 = (__p2); \
    __asm__("smlal2 %0.2d, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmlal_high_lane_u16(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint16x8_t __s1 = (__p1); \
    uint16x4_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tumlal2 %0.4s, %1.8h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmlal_high_lane_u32(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint64x2_t __s0 = (__p0); \
    uint32x4_t __s1 = (__p1); \
    uint32x2_t __s2 = (__p2); \
    __asm__("umlal2 %0.2d, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmlal_high_laneq_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int16x8_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tsmlal2 %0.4s, %1.8h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmlal_high_laneq_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int32x4_t __s2 = (__p2); \
    __asm__("smlal2 %0.2d, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmlal_high_laneq_u16(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint16x8_t __s1 = (__p1); \
    uint16x8_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tumlal2 %0.4s, %1.8h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmlal_high_laneq_u32(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint64x2_t __s0 = (__p0); \
    uint32x4_t __s1 = (__p1); \
    uint32x4_t __s2 = (__p2); \
    __asm__("umlal2 %0.2d, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

__CCC_NEON_FN int32x4_t
vmlal_high_n_s16(int32x4_t __s0, int16x8_t __s1, int16_t __s2)
{
    int __w2 = __s2;
    int32x4_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tdup %1.8h, %w3\n\tsmlal2 %0.4s, %2.8h, %1.8h" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1), "r"(__w2));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vmlal_high_n_s32(int64x2_t __s0, int32x4_t __s1, int32_t __s2)
{
    int __w2 = __s2;
    int64x2_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tdup %1.4s, %w3\n\tsmlal2 %0.2d, %2.4s, %1.4s" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1), "r"(__w2));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vmlal_high_n_u16(uint32x4_t __s0, uint16x8_t __s1, uint16_t __s2)
{
    int __w2 = __s2;
    uint32x4_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tdup %1.8h, %w3\n\tumlal2 %0.4s, %2.8h, %1.8h" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1), "r"(__w2));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vmlal_high_n_u32(uint64x2_t __s0, uint32x4_t __s1, uint32_t __s2)
{
    int __w2 = __s2;
    uint64x2_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tdup %1.4s, %w3\n\tumlal2 %0.2d, %2.4s, %1.4s" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1), "r"(__w2));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vmlal_high_s16(int32x4_t __s0, int16x8_t __s1, int16x8_t __s2)
{
    __asm__("smlal2 %0.4s, %1.8h, %2.8h" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int64x2_t
vmlal_high_s32(int64x2_t __s0, int32x4_t __s1, int32x4_t __s2)
{
    __asm__("smlal2 %0.2d, %1.4s, %2.4s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int16x8_t
vmlal_high_s8(int16x8_t __s0, int8x16_t __s1, int8x16_t __s2)
{
    __asm__("smlal2 %0.8h, %1.16b, %2.16b" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN uint32x4_t
vmlal_high_u16(uint32x4_t __s0, uint16x8_t __s1, uint16x8_t __s2)
{
    __asm__("umlal2 %0.4s, %1.8h, %2.8h" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN uint16x8_t
vmlal_high_u8(uint16x8_t __s0, uint8x16_t __s1, uint8x16_t __s2)
{
    __asm__("umlal2 %0.8h, %1.16b, %2.16b" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

#define vmlal_lane_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int16x4_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tsmlal %0.4s, %1.4h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmlal_lane_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    int32x2_t __s2 = (__p2); \
    __asm__("smlal %0.2d, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmlal_lane_u16(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint16x4_t __s1 = (__p1); \
    uint16x4_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tumlal %0.4s, %1.4h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmlal_lane_u32(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint64x2_t __s0 = (__p0); \
    uint32x2_t __s1 = (__p1); \
    uint32x2_t __s2 = (__p2); \
    __asm__("umlal %0.2d, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmlal_laneq_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int16x8_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tsmlal %0.4s, %1.4h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmlal_laneq_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    int32x4_t __s2 = (__p2); \
    __asm__("smlal %0.2d, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmlal_laneq_u16(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint16x4_t __s1 = (__p1); \
    uint16x8_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tumlal %0.4s, %1.4h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmlal_laneq_u32(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint64x2_t __s0 = (__p0); \
    uint32x2_t __s1 = (__p1); \
    uint32x4_t __s2 = (__p2); \
    __asm__("umlal %0.2d, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

__CCC_NEON_FN int32x4_t
vmlal_n_s16(int32x4_t __s0, int16x4_t __s1, int16_t __s2)
{
    int __w2 = __s2;
    int32x4_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tdup %1.4h, %w3\n\tsmlal %0.4s, %2.4h, %1.4h" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1), "r"(__w2));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vmlal_n_s32(int64x2_t __s0, int32x2_t __s1, int32_t __s2)
{
    int __w2 = __s2;
    int64x2_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tdup %1.2s, %w3\n\tsmlal %0.2d, %2.2s, %1.2s" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1), "r"(__w2));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vmlal_n_u16(uint32x4_t __s0, uint16x4_t __s1, uint16_t __s2)
{
    int __w2 = __s2;
    uint32x4_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tdup %1.4h, %w3\n\tumlal %0.4s, %2.4h, %1.4h" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1), "r"(__w2));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vmlal_n_u32(uint64x2_t __s0, uint32x2_t __s1, uint32_t __s2)
{
    int __w2 = __s2;
    uint64x2_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tdup %1.2s, %w3\n\tumlal %0.2d, %2.2s, %1.2s" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1), "r"(__w2));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vmlal_s16(int32x4_t __s0, int16x4_t __s1, int16x4_t __s2)
{
    __asm__("smlal %0.4s, %1.4h, %2.4h" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int64x2_t
vmlal_s32(int64x2_t __s0, int32x2_t __s1, int32x2_t __s2)
{
    __asm__("smlal %0.2d, %1.2s, %2.2s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int16x8_t
vmlal_s8(int16x8_t __s0, int8x8_t __s1, int8x8_t __s2)
{
    __asm__("smlal %0.8h, %1.8b, %2.8b" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN uint32x4_t
vmlal_u16(uint32x4_t __s0, uint16x4_t __s1, uint16x4_t __s2)
{
    __asm__("umlal %0.4s, %1.4h, %2.4h" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN uint16x8_t
vmlal_u8(uint16x8_t __s0, uint8x8_t __s1, uint8x8_t __s2)
{
    __asm__("umlal %0.8h, %1.8b, %2.8b" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN float32x4_t
vmlaq_f32(float32x4_t __s0, float32x4_t __s1, float32x4_t __s2)
{
    __asm__("fmla %0.4s, %2.4s, %1.4s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN float64x2_t
vmlaq_f64(float64x2_t __s0, float64x2_t __s1, float64x2_t __s2)
{
    __asm__("fmla %0.2d, %2.2d, %1.2d" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

#define vmlaq_lane_f32(__p0, __p1, __p2, __p3) __extension__ ({ \
    float32x4_t __s0 = (__p0); \
    float32x4_t __s1 = (__p1); \
    float32x2_t __s2 = (__p2); \
    __asm__("fmla %0.4s, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmlaq_lane_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int16x4_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tmla %0.8h, %1.8h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmlaq_lane_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int32x2_t __s2 = (__p2); \
    __asm__("mla %0.4s, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmlaq_lane_u16(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint16x8_t __s0 = (__p0); \
    uint16x8_t __s1 = (__p1); \
    uint16x4_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tmla %0.8h, %1.8h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmlaq_lane_u32(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint32x4_t __s1 = (__p1); \
    uint32x2_t __s2 = (__p2); \
    __asm__("mla %0.4s, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmlaq_laneq_f32(__p0, __p1, __p2, __p3) __extension__ ({ \
    float32x4_t __s0 = (__p0); \
    float32x4_t __s1 = (__p1); \
    float32x4_t __s2 = (__p2); \
    __asm__("fmla %0.4s, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmlaq_laneq_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int16x8_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tmla %0.8h, %1.8h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmlaq_laneq_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int32x4_t __s2 = (__p2); \
    __asm__("mla %0.4s, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmlaq_laneq_u16(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint16x8_t __s0 = (__p0); \
    uint16x8_t __s1 = (__p1); \
    uint16x8_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tmla %0.8h, %1.8h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmlaq_laneq_u32(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint32x4_t __s1 = (__p1); \
    uint32x4_t __s2 = (__p2); \
    __asm__("mla %0.4s, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

__CCC_NEON_FN float32x2_t
vmls_f32(float32x2_t __s0, float32x2_t __s1, float32x2_t __s2)
{
    __asm__("fmls %0.2s, %2.2s, %1.2s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN float64x1_t
vmls_f64(float64x1_t __s0, float64x1_t __s1, float64x1_t __s2)
{
    float64x1_t __ret;
    __asm__("fmsub %d0, %d2, %d3, %d1" : "=w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

#define vmls_lane_f32(__p0, __p1, __p2, __p3) __extension__ ({ \
    float32x2_t __s0 = (__p0); \
    float32x2_t __s1 = (__p1); \
    float32x2_t __s2 = (__p2); \
    __asm__("fmls %0.2s, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmls_lane_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int16x4_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tmls %0.4h, %1.4h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmls_lane_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    int32x2_t __s2 = (__p2); \
    __asm__("mls %0.2s, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmls_lane_u16(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint16x4_t __s0 = (__p0); \
    uint16x4_t __s1 = (__p1); \
    uint16x4_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tmls %0.4h, %1.4h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmls_lane_u32(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint32x2_t __s0 = (__p0); \
    uint32x2_t __s1 = (__p1); \
    uint32x2_t __s2 = (__p2); \
    __asm__("mls %0.2s, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmls_laneq_f32(__p0, __p1, __p2, __p3) __extension__ ({ \
    float32x2_t __s0 = (__p0); \
    float32x2_t __s1 = (__p1); \
    float32x4_t __s2 = (__p2); \
    __asm__("fmls %0.2s, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmls_laneq_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int16x8_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tmls %0.4h, %1.4h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmls_laneq_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    int32x4_t __s2 = (__p2); \
    __asm__("mls %0.2s, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmls_laneq_u16(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint16x4_t __s0 = (__p0); \
    uint16x4_t __s1 = (__p1); \
    uint16x8_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tmls %0.4h, %1.4h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmls_laneq_u32(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint32x2_t __s0 = (__p0); \
    uint32x2_t __s1 = (__p1); \
    uint32x4_t __s2 = (__p2); \
    __asm__("mls %0.2s, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmlsl_high_lane_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int16x4_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tsmlsl2 %0.4s, %1.8h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmlsl_high_lane_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int32x2_t __s2 = (__p2); \
    __asm__("smlsl2 %0.2d, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmlsl_high_lane_u16(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint16x8_t __s1 = (__p1); \
    uint16x4_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tumlsl2 %0.4s, %1.8h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmlsl_high_lane_u32(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint64x2_t __s0 = (__p0); \
    uint32x4_t __s1 = (__p1); \
    uint32x2_t __s2 = (__p2); \
    __asm__("umlsl2 %0.2d, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmlsl_high_laneq_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int16x8_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tsmlsl2 %0.4s, %1.8h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmlsl_high_laneq_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int32x4_t __s2 = (__p2); \
    __asm__("smlsl2 %0.2d, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmlsl_high_laneq_u16(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint16x8_t __s1 = (__p1); \
    uint16x8_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tumlsl2 %0.4s, %1.8h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmlsl_high_laneq_u32(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint64x2_t __s0 = (__p0); \
    uint32x4_t __s1 = (__p1); \
    uint32x4_t __s2 = (__p2); \
    __asm__("umlsl2 %0.2d, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

__CCC_NEON_FN int32x4_t
vmlsl_high_n_s16(int32x4_t __s0, int16x8_t __s1, int16_t __s2)
{
    int __w2 = __s2;
    int32x4_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tdup %1.8h, %w3\n\tsmlsl2 %0.4s, %2.8h, %1.8h" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1), "r"(__w2));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vmlsl_high_n_s32(int64x2_t __s0, int32x4_t __s1, int32_t __s2)
{
    int __w2 = __s2;
    int64x2_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tdup %1.4s, %w3\n\tsmlsl2 %0.2d, %2.4s, %1.4s" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1), "r"(__w2));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vmlsl_high_n_u16(uint32x4_t __s0, uint16x8_t __s1, uint16_t __s2)
{
    int __w2 = __s2;
    uint32x4_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tdup %1.8h, %w3\n\tumlsl2 %0.4s, %2.8h, %1.8h" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1), "r"(__w2));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vmlsl_high_n_u32(uint64x2_t __s0, uint32x4_t __s1, uint32_t __s2)
{
    int __w2 = __s2;
    uint64x2_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tdup %1.4s, %w3\n\tumlsl2 %0.2d, %2.4s, %1.4s" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1), "r"(__w2));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vmlsl_high_s16(int32x4_t __s0, int16x8_t __s1, int16x8_t __s2)
{
    __asm__("smlsl2 %0.4s, %1.8h, %2.8h" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int64x2_t
vmlsl_high_s32(int64x2_t __s0, int32x4_t __s1, int32x4_t __s2)
{
    __asm__("smlsl2 %0.2d, %1.4s, %2.4s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int16x8_t
vmlsl_high_s8(int16x8_t __s0, int8x16_t __s1, int8x16_t __s2)
{
    __asm__("smlsl2 %0.8h, %1.16b, %2.16b" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN uint32x4_t
vmlsl_high_u16(uint32x4_t __s0, uint16x8_t __s1, uint16x8_t __s2)
{
    __asm__("umlsl2 %0.4s, %1.8h, %2.8h" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN uint64x2_t
vmlsl_high_u32(uint64x2_t __s0, uint32x4_t __s1, uint32x4_t __s2)
{
    __asm__("umlsl2 %0.2d, %1.4s, %2.4s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN uint16x8_t
vmlsl_high_u8(uint16x8_t __s0, uint8x16_t __s1, uint8x16_t __s2)
{
    __asm__("umlsl2 %0.8h, %1.16b, %2.16b" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

#define vmlsl_lane_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int16x4_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tsmlsl %0.4s, %1.4h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmlsl_lane_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    int32x2_t __s2 = (__p2); \
    __asm__("smlsl %0.2d, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmlsl_lane_u16(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint16x4_t __s1 = (__p1); \
    uint16x4_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tumlsl %0.4s, %1.4h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmlsl_lane_u32(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint64x2_t __s0 = (__p0); \
    uint32x2_t __s1 = (__p1); \
    uint32x2_t __s2 = (__p2); \
    __asm__("umlsl %0.2d, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmlsl_laneq_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int16x8_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tsmlsl %0.4s, %1.4h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmlsl_laneq_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    int32x4_t __s2 = (__p2); \
    __asm__("smlsl %0.2d, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmlsl_laneq_u16(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint16x4_t __s1 = (__p1); \
    uint16x8_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tumlsl %0.4s, %1.4h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmlsl_laneq_u32(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint64x2_t __s0 = (__p0); \
    uint32x2_t __s1 = (__p1); \
    uint32x4_t __s2 = (__p2); \
    __asm__("umlsl %0.2d, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

__CCC_NEON_FN int32x4_t
vmlsl_n_s16(int32x4_t __s0, int16x4_t __s1, int16_t __s2)
{
    int __w2 = __s2;
    int32x4_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tdup %1.4h, %w3\n\tsmlsl %0.4s, %2.4h, %1.4h" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1), "r"(__w2));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vmlsl_n_s32(int64x2_t __s0, int32x2_t __s1, int32_t __s2)
{
    int __w2 = __s2;
    int64x2_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tdup %1.2s, %w3\n\tsmlsl %0.2d, %2.2s, %1.2s" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1), "r"(__w2));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vmlsl_n_u16(uint32x4_t __s0, uint16x4_t __s1, uint16_t __s2)
{
    int __w2 = __s2;
    uint32x4_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tdup %1.4h, %w3\n\tumlsl %0.4s, %2.4h, %1.4h" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1), "r"(__w2));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vmlsl_n_u32(uint64x2_t __s0, uint32x2_t __s1, uint32_t __s2)
{
    int __w2 = __s2;
    uint64x2_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tdup %1.2s, %w3\n\tumlsl %0.2d, %2.2s, %1.2s" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1), "r"(__w2));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vmlsl_s16(int32x4_t __s0, int16x4_t __s1, int16x4_t __s2)
{
    __asm__("smlsl %0.4s, %1.4h, %2.4h" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int64x2_t
vmlsl_s32(int64x2_t __s0, int32x2_t __s1, int32x2_t __s2)
{
    __asm__("smlsl %0.2d, %1.2s, %2.2s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int16x8_t
vmlsl_s8(int16x8_t __s0, int8x8_t __s1, int8x8_t __s2)
{
    __asm__("smlsl %0.8h, %1.8b, %2.8b" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN uint32x4_t
vmlsl_u16(uint32x4_t __s0, uint16x4_t __s1, uint16x4_t __s2)
{
    __asm__("umlsl %0.4s, %1.4h, %2.4h" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN uint64x2_t
vmlsl_u32(uint64x2_t __s0, uint32x2_t __s1, uint32x2_t __s2)
{
    __asm__("umlsl %0.2d, %1.2s, %2.2s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN uint16x8_t
vmlsl_u8(uint16x8_t __s0, uint8x8_t __s1, uint8x8_t __s2)
{
    __asm__("umlsl %0.8h, %1.8b, %2.8b" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN float32x4_t
vmlsq_f32(float32x4_t __s0, float32x4_t __s1, float32x4_t __s2)
{
    __asm__("fmls %0.4s, %2.4s, %1.4s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN float64x2_t
vmlsq_f64(float64x2_t __s0, float64x2_t __s1, float64x2_t __s2)
{
    __asm__("fmls %0.2d, %2.2d, %1.2d" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

#define vmlsq_lane_f32(__p0, __p1, __p2, __p3) __extension__ ({ \
    float32x4_t __s0 = (__p0); \
    float32x4_t __s1 = (__p1); \
    float32x2_t __s2 = (__p2); \
    __asm__("fmls %0.4s, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmlsq_lane_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int16x4_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tmls %0.8h, %1.8h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmlsq_lane_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int32x2_t __s2 = (__p2); \
    __asm__("mls %0.4s, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmlsq_lane_u16(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint16x8_t __s0 = (__p0); \
    uint16x8_t __s1 = (__p1); \
    uint16x4_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tmls %0.8h, %1.8h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmlsq_lane_u32(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint32x4_t __s1 = (__p1); \
    uint32x2_t __s2 = (__p2); \
    __asm__("mls %0.4s, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmlsq_laneq_f32(__p0, __p1, __p2, __p3) __extension__ ({ \
    float32x4_t __s0 = (__p0); \
    float32x4_t __s1 = (__p1); \
    float32x4_t __s2 = (__p2); \
    __asm__("fmls %0.4s, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmlsq_laneq_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int16x8_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tmls %0.8h, %1.8h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmlsq_laneq_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int32x4_t __s2 = (__p2); \
    __asm__("mls %0.4s, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vmlsq_laneq_u16(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint16x8_t __s0 = (__p0); \
    uint16x8_t __s1 = (__p1); \
    uint16x8_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tmls %0.8h, %1.8h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vmlsq_laneq_u32(__p0, __p1, __p2, __p3) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint32x4_t __s1 = (__p1); \
    uint32x4_t __s2 = (__p2); \
    __asm__("mls %0.4s, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

__CCC_NEON_FN poly16x4_t
vmov_n_p16(poly16_t __s0)
{
    int __w0 = __s0;
    poly16x4_t __ret;
    __asm__("dup %0.4h, %w1" : "=w"(__ret) : "r"(__w0));
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vmov_n_p8(poly8_t __s0)
{
    int __w0 = __s0;
    poly8x8_t __ret;
    __asm__("dup %0.8b, %w1" : "=w"(__ret) : "r"(__w0));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vmovl_high_s16(int16x8_t __s0)
{
    int32x4_t __ret;
    __asm__("sshll2 %0.4s, %1.8h, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vmovl_high_s32(int32x4_t __s0)
{
    int64x2_t __ret;
    __asm__("sshll2 %0.2d, %1.4s, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vmovl_high_s8(int8x16_t __s0)
{
    int16x8_t __ret;
    __asm__("sshll2 %0.8h, %1.16b, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vmovl_high_u32(uint32x4_t __s0)
{
    uint64x2_t __ret;
    __asm__("ushll2 %0.2d, %1.4s, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vmovl_s32(int32x2_t __s0)
{
    int64x2_t __ret;
    __asm__("sshll %0.2d, %1.2s, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vmovl_s8(int8x8_t __s0)
{
    int16x8_t __ret;
    __asm__("sshll %0.8h, %1.8b, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vmovl_u32(uint32x2_t __s0)
{
    uint64x2_t __ret;
    __asm__("ushll %0.2d, %1.2s, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vmovl_u8(uint8x8_t __s0)
{
    uint16x8_t __ret;
    __asm__("ushll %0.8h, %1.8b, #0" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vmovn_high_s16(int8x8_t __s0, int16x8_t __s1)
{
    int8x16_t __ret;
    __asm__("fmov %d0, %d1\n\txtn2 %0.16b, %2.8h" : "=&w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vmovn_high_s32(int16x4_t __s0, int32x4_t __s1)
{
    int16x8_t __ret;
    __asm__("fmov %d0, %d1\n\txtn2 %0.8h, %2.4s" : "=&w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vmovn_high_s64(int32x2_t __s0, int64x2_t __s1)
{
    int32x4_t __ret;
    __asm__("fmov %d0, %d1\n\txtn2 %0.4s, %2.2d" : "=&w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vmovn_high_u16(uint8x8_t __s0, uint16x8_t __s1)
{
    uint8x16_t __ret;
    __asm__("fmov %d0, %d1\n\txtn2 %0.16b, %2.8h" : "=&w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vmovn_high_u32(uint16x4_t __s0, uint32x4_t __s1)
{
    uint16x8_t __ret;
    __asm__("fmov %d0, %d1\n\txtn2 %0.8h, %2.4s" : "=&w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vmovn_high_u64(uint32x2_t __s0, uint64x2_t __s1)
{
    uint32x4_t __ret;
    __asm__("fmov %d0, %d1\n\txtn2 %0.4s, %2.2d" : "=&w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vmovn_s16(int16x8_t __s0)
{
    int8x8_t __ret;
    __asm__("xtn %0.8b, %1.8h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vmovn_s32(int32x4_t __s0)
{
    int16x4_t __ret;
    __asm__("xtn %0.4h, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vmovn_s64(int64x2_t __s0)
{
    int32x2_t __ret;
    __asm__("xtn %0.2s, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN poly16x8_t
vmovq_n_p16(poly16_t __s0)
{
    int __w0 = __s0;
    poly16x8_t __ret;
    __asm__("dup %0.8h, %w1" : "=w"(__ret) : "r"(__w0));
    return __ret;
}

__CCC_NEON_FN poly64x2_t
vmovq_n_p64(poly64_t __s0)
{
    poly64x2_t __ret;
    __asm__("dup %0.2d, %1" : "=w"(__ret) : "r"(__s0));
    return __ret;
}

__CCC_NEON_FN poly8x16_t
vmovq_n_p8(poly8_t __s0)
{
    int __w0 = __s0;
    poly8x16_t __ret;
    __asm__("dup %0.16b, %w1" : "=w"(__ret) : "r"(__w0));
    return __ret;
}

#define vmul_lane_f32(__p0, __p1, __p2) __extension__ ({ \
    float32x2_t __s0 = (__p0); \
    float32x2_t __s1 = (__p1); \
    float32x2_t __ret; \
    __asm__("fmul %0.2s, %1.2s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vmul_lane_f64(__p0, __p1, __p2) __extension__ ({ \
    float64x1_t __s0 = (__p0); \
    float64x1_t __s1 = (__p1); \
    float64x1_t __ret; \
    __asm__("fmul %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1)); \
    __ret; \
})

#define vmul_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int16x4_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tmul %0.4h, %1.4h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vmul_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    int32x2_t __ret; \
    __asm__("mul %0.2s, %1.2s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vmul_lane_u16(__p0, __p1, __p2) __extension__ ({ \
    uint16x4_t __s0 = (__p0); \
    uint16x4_t __s1 = (__p1); \
    uint16x4_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tmul %0.4h, %1.4h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vmul_lane_u32(__p0, __p1, __p2) __extension__ ({ \
    uint32x2_t __s0 = (__p0); \
    uint32x2_t __s1 = (__p1); \
    uint32x2_t __ret; \
    __asm__("mul %0.2s, %1.2s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vmul_laneq_f32(__p0, __p1, __p2) __extension__ ({ \
    float32x2_t __s0 = (__p0); \
    float32x4_t __s1 = (__p1); \
    float32x2_t __ret; \
    __asm__("fmul %0.2s, %1.2s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vmul_laneq_f64(__p0, __p1, __p2) __extension__ ({ \
    float64x1_t __s0 = (__p0); \
    float64x2_t __s1 = (__p1); \
    float64x1_t __ret; \
    __asm__("fmul %d0, %d1, %2.d[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vmul_laneq_s16(__p0, __p1, __p2) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int16x4_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tmul %0.4h, %1.4h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vmul_laneq_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int32x2_t __ret; \
    __asm__("mul %0.2s, %1.2s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vmul_laneq_u16(__p0, __p1, __p2) __extension__ ({ \
    uint16x4_t __s0 = (__p0); \
    uint16x8_t __s1 = (__p1); \
    uint16x4_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tmul %0.4h, %1.4h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vmul_laneq_u32(__p0, __p1, __p2) __extension__ ({ \
    uint32x2_t __s0 = (__p0); \
    uint32x4_t __s1 = (__p1); \
    uint32x2_t __ret; \
    __asm__("mul %0.2s, %1.2s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

__CCC_NEON_FN float64x1_t
vmul_n_f64(float64x1_t __s0, float64_t __s1)
{
    float64x1_t __ret;
    __asm__("fmul %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vmul_p8(poly8x8_t __s0, poly8x8_t __s1)
{
    poly8x8_t __ret;
    __asm__("pmul %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

#define vmuld_lane_f64(__p0, __p1, __p2) __extension__ ({ \
    float64_t __s0 = (__p0); \
    float64x1_t __s1 = (__p1); \
    float64_t __ret; \
    __asm__("fmul %d0, %d2, %d1" : "=w"(__ret) : "w"(__s0), "w"(__s1)); \
    __ret; \
})

#define vmuld_laneq_f64(__p0, __p1, __p2) __extension__ ({ \
    float64_t __s0 = (__p0); \
    float64x2_t __s1 = (__p1); \
    float64_t __ret; \
    __asm__("fmul %d0, %d1, %2.d[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vmull_high_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int32x4_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tsmull2 %0.4s, %1.8h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vmull_high_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    int64x2_t __ret; \
    __asm__("smull2 %0.2d, %1.4s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vmull_high_lane_u16(__p0, __p1, __p2) __extension__ ({ \
    uint16x8_t __s0 = (__p0); \
    uint16x4_t __s1 = (__p1); \
    uint32x4_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tumull2 %0.4s, %1.8h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vmull_high_lane_u32(__p0, __p1, __p2) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint32x2_t __s1 = (__p1); \
    uint64x2_t __ret; \
    __asm__("umull2 %0.2d, %1.4s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vmull_high_laneq_s16(__p0, __p1, __p2) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int32x4_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tsmull2 %0.4s, %1.8h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vmull_high_laneq_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int64x2_t __ret; \
    __asm__("smull2 %0.2d, %1.4s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vmull_high_laneq_u16(__p0, __p1, __p2) __extension__ ({ \
    uint16x8_t __s0 = (__p0); \
    uint16x8_t __s1 = (__p1); \
    uint32x4_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tumull2 %0.4s, %1.8h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vmull_high_laneq_u32(__p0, __p1, __p2) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint32x4_t __s1 = (__p1); \
    uint64x2_t __ret; \
    __asm__("umull2 %0.2d, %1.4s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

__CCC_NEON_FN int32x4_t
vmull_high_n_s16(int16x8_t __s0, int16_t __s1)
{
    int __w1 = __s1;
    int32x4_t __ret;
    __asm__("dup %0.8h, %w2\n\tsmull2 %0.4s, %1.8h, %0.8h" : "=&w"(__ret) : "w"(__s0), "r"(__w1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vmull_high_n_s32(int32x4_t __s0, int32_t __s1)
{
    int __w1 = __s1;
    int64x2_t __ret;
    __asm__("dup %0.4s, %w2\n\tsmull2 %0.2d, %1.4s, %0.4s" : "=&w"(__ret) : "w"(__s0), "r"(__w1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vmull_high_n_u16(uint16x8_t __s0, uint16_t __s1)
{
    int __w1 = __s1;
    uint32x4_t __ret;
    __asm__("dup %0.8h, %w2\n\tumull2 %0.4s, %1.8h, %0.8h" : "=&w"(__ret) : "w"(__s0), "r"(__w1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vmull_high_n_u32(uint32x4_t __s0, uint32_t __s1)
{
    int __w1 = __s1;
    uint64x2_t __ret;
    __asm__("dup %0.4s, %w2\n\tumull2 %0.2d, %1.4s, %0.4s" : "=&w"(__ret) : "w"(__s0), "r"(__w1));
    return __ret;
}

__CCC_NEON_FN poly16x8_t
vmull_high_p8(poly8x16_t __s0, poly8x16_t __s1)
{
    poly16x8_t __ret;
    __asm__("pmull2 %0.8h, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vmull_high_s16(int16x8_t __s0, int16x8_t __s1)
{
    int32x4_t __ret;
    __asm__("smull2 %0.4s, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vmull_high_s32(int32x4_t __s0, int32x4_t __s1)
{
    int64x2_t __ret;
    __asm__("smull2 %0.2d, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vmull_high_s8(int8x16_t __s0, int8x16_t __s1)
{
    int16x8_t __ret;
    __asm__("smull2 %0.8h, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vmull_high_u16(uint16x8_t __s0, uint16x8_t __s1)
{
    uint32x4_t __ret;
    __asm__("umull2 %0.4s, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vmull_high_u32(uint32x4_t __s0, uint32x4_t __s1)
{
    uint64x2_t __ret;
    __asm__("umull2 %0.2d, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vmull_high_u8(uint8x16_t __s0, uint8x16_t __s1)
{
    uint16x8_t __ret;
    __asm__("umull2 %0.8h, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

#define vmull_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int32x4_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tsmull %0.4s, %1.4h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vmull_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    int64x2_t __ret; \
    __asm__("smull %0.2d, %1.2s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vmull_lane_u16(__p0, __p1, __p2) __extension__ ({ \
    uint16x4_t __s0 = (__p0); \
    uint16x4_t __s1 = (__p1); \
    uint32x4_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tumull %0.4s, %1.4h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vmull_lane_u32(__p0, __p1, __p2) __extension__ ({ \
    uint32x2_t __s0 = (__p0); \
    uint32x2_t __s1 = (__p1); \
    uint64x2_t __ret; \
    __asm__("umull %0.2d, %1.2s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vmull_laneq_s16(__p0, __p1, __p2) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int32x4_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tsmull %0.4s, %1.4h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vmull_laneq_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int64x2_t __ret; \
    __asm__("smull %0.2d, %1.2s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vmull_laneq_u16(__p0, __p1, __p2) __extension__ ({ \
    uint16x4_t __s0 = (__p0); \
    uint16x8_t __s1 = (__p1); \
    uint32x4_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tumull %0.4s, %1.4h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vmull_laneq_u32(__p0, __p1, __p2) __extension__ ({ \
    uint32x2_t __s0 = (__p0); \
    uint32x4_t __s1 = (__p1); \
    uint64x2_t __ret; \
    __asm__("umull %0.2d, %1.2s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

__CCC_NEON_FN int32x4_t
vmull_n_s16(int16x4_t __s0, int16_t __s1)
{
    int __w1 = __s1;
    int32x4_t __ret;
    __asm__("dup %0.4h, %w2\n\tsmull %0.4s, %1.4h, %0.4h" : "=&w"(__ret) : "w"(__s0), "r"(__w1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vmull_n_s32(int32x2_t __s0, int32_t __s1)
{
    int __w1 = __s1;
    int64x2_t __ret;
    __asm__("dup %0.2s, %w2\n\tsmull %0.2d, %1.2s, %0.2s" : "=&w"(__ret) : "w"(__s0), "r"(__w1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vmull_n_u16(uint16x4_t __s0, uint16_t __s1)
{
    int __w1 = __s1;
    uint32x4_t __ret;
    __asm__("dup %0.4h, %w2\n\tumull %0.4s, %1.4h, %0.4h" : "=&w"(__ret) : "w"(__s0), "r"(__w1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vmull_n_u32(uint32x2_t __s0, uint32_t __s1)
{
    int __w1 = __s1;
    uint64x2_t __ret;
    __asm__("dup %0.2s, %w2\n\tumull %0.2d, %1.2s, %0.2s" : "=&w"(__ret) : "w"(__s0), "r"(__w1));
    return __ret;
}

__CCC_NEON_FN poly16x8_t
vmull_p8(poly8x8_t __s0, poly8x8_t __s1)
{
    poly16x8_t __ret;
    __asm__("pmull %0.8h, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vmull_s16(int16x4_t __s0, int16x4_t __s1)
{
    int32x4_t __ret;
    __asm__("smull %0.4s, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vmull_s32(int32x2_t __s0, int32x2_t __s1)
{
    int64x2_t __ret;
    __asm__("smull %0.2d, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vmull_s8(int8x8_t __s0, int8x8_t __s1)
{
    int16x8_t __ret;
    __asm__("smull %0.8h, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vmull_u16(uint16x4_t __s0, uint16x4_t __s1)
{
    uint32x4_t __ret;
    __asm__("umull %0.4s, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vmull_u32(uint32x2_t __s0, uint32x2_t __s1)
{
    uint64x2_t __ret;
    __asm__("umull %0.2d, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vmull_u8(uint8x8_t __s0, uint8x8_t __s1)
{
    uint16x8_t __ret;
    __asm__("umull %0.8h, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

#define vmulq_lane_f32(__p0, __p1, __p2) __extension__ ({ \
    float32x4_t __s0 = (__p0); \
    float32x2_t __s1 = (__p1); \
    float32x4_t __ret; \
    __asm__("fmul %0.4s, %1.4s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vmulq_lane_f64(__p0, __p1, __p2) __extension__ ({ \
    float64x2_t __s0 = (__p0); \
    float64x1_t __s1 = (__p1); \
    float64x2_t __ret; \
    __asm__("fmul %0.2d, %1.2d, %2.d[0]" : "=w"(__ret) : "w"(__s0), "w"(__s1)); \
    __ret; \
})

#define vmulq_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int16x8_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tmul %0.8h, %1.8h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vmulq_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    int32x4_t __ret; \
    __asm__("mul %0.4s, %1.4s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vmulq_lane_u16(__p0, __p1, __p2) __extension__ ({ \
    uint16x8_t __s0 = (__p0); \
    uint16x4_t __s1 = (__p1); \
    uint16x8_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tmul %0.8h, %1.8h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vmulq_lane_u32(__p0, __p1, __p2) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint32x2_t __s1 = (__p1); \
    uint32x4_t __ret; \
    __asm__("mul %0.4s, %1.4s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vmulq_laneq_f32(__p0, __p1, __p2) __extension__ ({ \
    float32x4_t __s0 = (__p0); \
    float32x4_t __s1 = (__p1); \
    float32x4_t __ret; \
    __asm__("fmul %0.4s, %1.4s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vmulq_laneq_f64(__p0, __p1, __p2) __extension__ ({ \
    float64x2_t __s0 = (__p0); \
    float64x2_t __s1 = (__p1); \
    float64x2_t __ret; \
    __asm__("fmul %0.2d, %1.2d, %2.d[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vmulq_laneq_s16(__p0, __p1, __p2) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int16x8_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tmul %0.8h, %1.8h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vmulq_laneq_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int32x4_t __ret; \
    __asm__("mul %0.4s, %1.4s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vmulq_laneq_u16(__p0, __p1, __p2) __extension__ ({ \
    uint16x8_t __s0 = (__p0); \
    uint16x8_t __s1 = (__p1); \
    uint16x8_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tmul %0.8h, %1.8h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vmulq_laneq_u32(__p0, __p1, __p2) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint32x4_t __s1 = (__p1); \
    uint32x4_t __ret; \
    __asm__("mul %0.4s, %1.4s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

__CCC_NEON_FN float64x2_t
vmulq_n_f64(float64x2_t __s0, float64_t __s1)
{
    float64x2_t __ret;
    __asm__("fmul %0.2d, %1.2d, %2.d[0]" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

#define vmuls_lane_f32(__p0, __p1, __p2) __extension__ ({ \
    float32_t __s0 = (__p0); \
    float32x2_t __s1 = (__p1); \
    float32_t __ret; \
    __asm__("fmul %s0, %s1, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vmuls_laneq_f32(__p0, __p1, __p2) __extension__ ({ \
    float32_t __s0 = (__p0); \
    float32x4_t __s1 = (__p1); \
    float32_t __ret; \
    __asm__("fmul %s0, %s1, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

__CCC_NEON_FN float32x2_t
vmulx_f32(float32x2_t __s0, float32x2_t __s1)
{
    float32x2_t __ret;
    __asm__("fmulx %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x1_t
vmulx_f64(float64x1_t __s0, float64x1_t __s1)
{
    float64x1_t __ret;
    __asm__("fmulx %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

#define vmulx_lane_f32(__p0, __p1, __p2) __extension__ ({ \
    float32x2_t __s0 = (__p0); \
    float32x2_t __s1 = (__p1); \
    float32x2_t __ret; \
    __asm__("fmulx %0.2s, %1.2s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vmulx_lane_f64(__p0, __p1, __p2) __extension__ ({ \
    float64x1_t __s0 = (__p0); \
    float64x1_t __s1 = (__p1); \
    float64x1_t __ret; \
    __asm__("fmulx %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1)); \
    __ret; \
})

#define vmulx_laneq_f32(__p0, __p1, __p2) __extension__ ({ \
    float32x2_t __s0 = (__p0); \
    float32x4_t __s1 = (__p1); \
    float32x2_t __ret; \
    __asm__("fmulx %0.2s, %1.2s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vmulx_laneq_f64(__p0, __p1, __p2) __extension__ ({ \
    float64x1_t __s0 = (__p0); \
    float64x2_t __s1 = (__p1); \
    float64x1_t __ret; \
    __asm__("fmulx %d0, %d1, %2.d[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

__CCC_NEON_FN float64_t
vmulxd_f64(float64_t __s0, float64_t __s1)
{
    float64_t __ret;
    __asm__("fmulx %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

#define vmulxd_lane_f64(__p0, __p1, __p2) __extension__ ({ \
    float64_t __s0 = (__p0); \
    float64x1_t __s1 = (__p1); \
    float64_t __ret; \
    __asm__("fmulx %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1)); \
    __ret; \
})

#define vmulxd_laneq_f64(__p0, __p1, __p2) __extension__ ({ \
    float64_t __s0 = (__p0); \
    float64x2_t __s1 = (__p1); \
    float64_t __ret; \
    __asm__("fmulx %d0, %d1, %2.d[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

__CCC_NEON_FN float32x4_t
vmulxq_f32(float32x4_t __s0, float32x4_t __s1)
{
    float32x4_t __ret;
    __asm__("fmulx %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vmulxq_f64(float64x2_t __s0, float64x2_t __s1)
{
    float64x2_t __ret;
    __asm__("fmulx %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

#define vmulxq_lane_f32(__p0, __p1, __p2) __extension__ ({ \
    float32x4_t __s0 = (__p0); \
    float32x2_t __s1 = (__p1); \
    float32x4_t __ret; \
    __asm__("fmulx %0.4s, %1.4s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vmulxq_lane_f64(__p0, __p1, __p2) __extension__ ({ \
    float64x2_t __s0 = (__p0); \
    float64x1_t __s1 = (__p1); \
    float64x2_t __ret; \
    __asm__("fmulx %0.2d, %1.2d, %2.d[0]" : "=w"(__ret) : "w"(__s0), "w"(__s1)); \
    __ret; \
})

#define vmulxq_laneq_f32(__p0, __p1, __p2) __extension__ ({ \
    float32x4_t __s0 = (__p0); \
    float32x4_t __s1 = (__p1); \
    float32x4_t __ret; \
    __asm__("fmulx %0.4s, %1.4s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vmulxq_laneq_f64(__p0, __p1, __p2) __extension__ ({ \
    float64x2_t __s0 = (__p0); \
    float64x2_t __s1 = (__p1); \
    float64x2_t __ret; \
    __asm__("fmulx %0.2d, %1.2d, %2.d[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

__CCC_NEON_FN float32_t
vmulxs_f32(float32_t __s0, float32_t __s1)
{
    float32_t __ret;
    __asm__("fmulx %s0, %s1, %s2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

#define vmulxs_lane_f32(__p0, __p1, __p2) __extension__ ({ \
    float32_t __s0 = (__p0); \
    float32x2_t __s1 = (__p1); \
    float32_t __ret; \
    __asm__("fmulx %s0, %s1, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vmulxs_laneq_f32(__p0, __p1, __p2) __extension__ ({ \
    float32_t __s0 = (__p0); \
    float32x4_t __s1 = (__p1); \
    float32_t __ret; \
    __asm__("fmulx %s0, %s1, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

__CCC_NEON_FN poly8x8_t
vmvn_p8(poly8x8_t __s0)
{
    poly8x8_t __ret;
    __asm__("mvn %0.8b, %1.8b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN poly8x16_t
vmvnq_p8(poly8x16_t __s0)
{
    poly8x16_t __ret;
    __asm__("mvn %0.16b, %1.16b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vpadal_s16(int32x2_t __s0, int16x4_t __s1)
{
    __asm__("sadalp %0.2s, %1.4h" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN int64x1_t
vpadal_s32(int64x1_t __s0, int32x2_t __s1)
{
    __asm__("sadalp %0.1d, %1.2s" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN int16x4_t
vpadal_s8(int16x4_t __s0, int8x8_t __s1)
{
    __asm__("sadalp %0.4h, %1.8b" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN uint32x2_t
vpadal_u16(uint32x2_t __s0, uint16x4_t __s1)
{
    __asm__("uadalp %0.2s, %1.4h" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN uint64x1_t
vpadal_u32(uint64x1_t __s0, uint32x2_t __s1)
{
    __asm__("uadalp %0.1d, %1.2s" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN uint16x4_t
vpadal_u8(uint16x4_t __s0, uint8x8_t __s1)
{
    __asm__("uadalp %0.4h, %1.8b" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN int32x4_t
vpadalq_s16(int32x4_t __s0, int16x8_t __s1)
{
    __asm__("sadalp %0.4s, %1.8h" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN int64x2_t
vpadalq_s32(int64x2_t __s0, int32x4_t __s1)
{
    __asm__("sadalp %0.2d, %1.4s" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN int16x8_t
vpadalq_s8(int16x8_t __s0, int8x16_t __s1)
{
    __asm__("sadalp %0.8h, %1.16b" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN uint32x4_t
vpadalq_u16(uint32x4_t __s0, uint16x8_t __s1)
{
    __asm__("uadalp %0.4s, %1.8h" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN uint64x2_t
vpadalq_u32(uint64x2_t __s0, uint32x4_t __s1)
{
    __asm__("uadalp %0.2d, %1.4s" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN float32x2_t
vpadd_f32(float32x2_t __s0, float32x2_t __s1)
{
    float32x2_t __ret;
    __asm__("faddp %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vpadd_s16(int16x4_t __s0, int16x4_t __s1)
{
    int16x4_t __ret;
    __asm__("addp %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vpadd_s32(int32x2_t __s0, int32x2_t __s1)
{
    int32x2_t __ret;
    __asm__("addp %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vpadd_s8(int8x8_t __s0, int8x8_t __s1)
{
    int8x8_t __ret;
    __asm__("addp %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vpadd_u16(uint16x4_t __s0, uint16x4_t __s1)
{
    uint16x4_t __ret;
    __asm__("addp %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vpadd_u32(uint32x2_t __s0, uint32x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("addp %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vpadd_u8(uint8x8_t __s0, uint8x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("addp %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64_t
vpaddd_f64(float64x2_t __s0)
{
    float64_t __ret;
    __asm__("faddp %d0, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64_t
vpaddd_s64(int64x2_t __s0)
{
    unsigned long long __ret;
    __asm__("addp %d1, %1.2d\n\tfmov %0, %d1" : "=&r"(__ret), "+&w"(__s0) : );
    return (int64_t)__ret;
}

__CCC_NEON_FN uint64_t
vpaddd_u64(uint64x2_t __s0)
{
    unsigned long long __ret;
    __asm__("addp %d1, %1.2d\n\tfmov %0, %d1" : "=&r"(__ret), "+&w"(__s0) : );
    return (uint64_t)__ret;
}

__CCC_NEON_FN int32x2_t
vpaddl_s16(int16x4_t __s0)
{
    int32x2_t __ret;
    __asm__("saddlp %0.2s, %1.4h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64x1_t
vpaddl_s32(int32x2_t __s0)
{
    int64x1_t __ret;
    __asm__("saddlp %0.1d, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vpaddl_s8(int8x8_t __s0)
{
    int16x4_t __ret;
    __asm__("saddlp %0.4h, %1.8b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vpaddl_u16(uint16x4_t __s0)
{
    uint32x2_t __ret;
    __asm__("uaddlp %0.2s, %1.4h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vpaddl_u32(uint32x2_t __s0)
{
    uint64x1_t __ret;
    __asm__("uaddlp %0.1d, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vpaddl_u8(uint8x8_t __s0)
{
    uint16x4_t __ret;
    __asm__("uaddlp %0.4h, %1.8b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vpaddlq_s16(int16x8_t __s0)
{
    int32x4_t __ret;
    __asm__("saddlp %0.4s, %1.8h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vpaddlq_s32(int32x4_t __s0)
{
    int64x2_t __ret;
    __asm__("saddlp %0.2d, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vpaddlq_s8(int8x16_t __s0)
{
    int16x8_t __ret;
    __asm__("saddlp %0.8h, %1.16b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vpaddq_f32(float32x4_t __s0, float32x4_t __s1)
{
    float32x4_t __ret;
    __asm__("faddp %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vpaddq_f64(float64x2_t __s0, float64x2_t __s1)
{
    float64x2_t __ret;
    __asm__("faddp %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vpaddq_s16(int16x8_t __s0, int16x8_t __s1)
{
    int16x8_t __ret;
    __asm__("addp %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vpaddq_s32(int32x4_t __s0, int32x4_t __s1)
{
    int32x4_t __ret;
    __asm__("addp %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vpaddq_s64(int64x2_t __s0, int64x2_t __s1)
{
    int64x2_t __ret;
    __asm__("addp %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vpaddq_s8(int8x16_t __s0, int8x16_t __s1)
{
    int8x16_t __ret;
    __asm__("addp %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vpaddq_u16(uint16x8_t __s0, uint16x8_t __s1)
{
    uint16x8_t __ret;
    __asm__("addp %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vpaddq_u32(uint32x4_t __s0, uint32x4_t __s1)
{
    uint32x4_t __ret;
    __asm__("addp %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vpaddq_u64(uint64x2_t __s0, uint64x2_t __s1)
{
    uint64x2_t __ret;
    __asm__("addp %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vpaddq_u8(uint8x16_t __s0, uint8x16_t __s1)
{
    uint8x16_t __ret;
    __asm__("addp %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32_t
vpadds_f32(float32x2_t __s0)
{
    float32_t __ret;
    __asm__("faddp %s0, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x2_t
vpmax_f32(float32x2_t __s0, float32x2_t __s1)
{
    float32x2_t __ret;
    __asm__("fmaxp %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vpmax_s16(int16x4_t __s0, int16x4_t __s1)
{
    int16x4_t __ret;
    __asm__("smaxp %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vpmax_s32(int32x2_t __s0, int32x2_t __s1)
{
    int32x2_t __ret;
    __asm__("smaxp %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vpmax_s8(int8x8_t __s0, int8x8_t __s1)
{
    int8x8_t __ret;
    __asm__("smaxp %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vpmax_u16(uint16x4_t __s0, uint16x4_t __s1)
{
    uint16x4_t __ret;
    __asm__("umaxp %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vpmax_u32(uint32x2_t __s0, uint32x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("umaxp %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vpmax_u8(uint8x8_t __s0, uint8x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("umaxp %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32x2_t
vpmaxnm_f32(float32x2_t __s0, float32x2_t __s1)
{
    float32x2_t __ret;
    __asm__("fmaxnmp %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vpmaxnmq_f32(float32x4_t __s0, float32x4_t __s1)
{
    float32x4_t __ret;
    __asm__("fmaxnmp %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vpmaxnmq_f64(float64x2_t __s0, float64x2_t __s1)
{
    float64x2_t __ret;
    __asm__("fmaxnmp %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64_t
vpmaxnmqd_f64(float64x2_t __s0)
{
    float64_t __ret;
    __asm__("fmaxnmp %d0, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32_t
vpmaxnms_f32(float32x2_t __s0)
{
    float32_t __ret;
    __asm__("fmaxnmp %s0, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vpmaxq_f32(float32x4_t __s0, float32x4_t __s1)
{
    float32x4_t __ret;
    __asm__("fmaxp %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vpmaxq_f64(float64x2_t __s0, float64x2_t __s1)
{
    float64x2_t __ret;
    __asm__("fmaxp %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vpmaxq_s16(int16x8_t __s0, int16x8_t __s1)
{
    int16x8_t __ret;
    __asm__("smaxp %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vpmaxq_s32(int32x4_t __s0, int32x4_t __s1)
{
    int32x4_t __ret;
    __asm__("smaxp %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vpmaxq_s8(int8x16_t __s0, int8x16_t __s1)
{
    int8x16_t __ret;
    __asm__("smaxp %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vpmaxq_u16(uint16x8_t __s0, uint16x8_t __s1)
{
    uint16x8_t __ret;
    __asm__("umaxp %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vpmaxq_u32(uint32x4_t __s0, uint32x4_t __s1)
{
    uint32x4_t __ret;
    __asm__("umaxp %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vpmaxq_u8(uint8x16_t __s0, uint8x16_t __s1)
{
    uint8x16_t __ret;
    __asm__("umaxp %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64_t
vpmaxqd_f64(float64x2_t __s0)
{
    float64_t __ret;
    __asm__("fmaxp %d0, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32_t
vpmaxs_f32(float32x2_t __s0)
{
    float32_t __ret;
    __asm__("fmaxp %s0, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x2_t
vpmin_f32(float32x2_t __s0, float32x2_t __s1)
{
    float32x2_t __ret;
    __asm__("fminp %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vpmin_s16(int16x4_t __s0, int16x4_t __s1)
{
    int16x4_t __ret;
    __asm__("sminp %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vpmin_s32(int32x2_t __s0, int32x2_t __s1)
{
    int32x2_t __ret;
    __asm__("sminp %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vpmin_u16(uint16x4_t __s0, uint16x4_t __s1)
{
    uint16x4_t __ret;
    __asm__("uminp %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vpmin_u32(uint32x2_t __s0, uint32x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("uminp %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vpmin_u8(uint8x8_t __s0, uint8x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("uminp %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32x2_t
vpminnm_f32(float32x2_t __s0, float32x2_t __s1)
{
    float32x2_t __ret;
    __asm__("fminnmp %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vpminnmq_f32(float32x4_t __s0, float32x4_t __s1)
{
    float32x4_t __ret;
    __asm__("fminnmp %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vpminnmq_f64(float64x2_t __s0, float64x2_t __s1)
{
    float64x2_t __ret;
    __asm__("fminnmp %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64_t
vpminnmqd_f64(float64x2_t __s0)
{
    float64_t __ret;
    __asm__("fminnmp %d0, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32_t
vpminnms_f32(float32x2_t __s0)
{
    float32_t __ret;
    __asm__("fminnmp %s0, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vpminq_f32(float32x4_t __s0, float32x4_t __s1)
{
    float32x4_t __ret;
    __asm__("fminp %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vpminq_f64(float64x2_t __s0, float64x2_t __s1)
{
    float64x2_t __ret;
    __asm__("fminp %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vpminq_s16(int16x8_t __s0, int16x8_t __s1)
{
    int16x8_t __ret;
    __asm__("sminp %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vpminq_s32(int32x4_t __s0, int32x4_t __s1)
{
    int32x4_t __ret;
    __asm__("sminp %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vpminq_s8(int8x16_t __s0, int8x16_t __s1)
{
    int8x16_t __ret;
    __asm__("sminp %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vpminq_u16(uint16x8_t __s0, uint16x8_t __s1)
{
    uint16x8_t __ret;
    __asm__("uminp %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vpminq_u32(uint32x4_t __s0, uint32x4_t __s1)
{
    uint32x4_t __ret;
    __asm__("uminp %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vpminq_u8(uint8x16_t __s0, uint8x16_t __s1)
{
    uint8x16_t __ret;
    __asm__("uminp %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64_t
vpminqd_f64(float64x2_t __s0)
{
    float64_t __ret;
    __asm__("fminp %d0, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32_t
vpmins_f32(float32x2_t __s0)
{
    float32_t __ret;
    __asm__("fminp %s0, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vqabs_s16(int16x4_t __s0)
{
    int16x4_t __ret;
    __asm__("sqabs %0.4h, %1.4h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vqabs_s32(int32x2_t __s0)
{
    int32x2_t __ret;
    __asm__("sqabs %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64x1_t
vqabs_s64(int64x1_t __s0)
{
    int64x1_t __ret;
    __asm__("sqabs %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vqabs_s8(int8x8_t __s0)
{
    int8x8_t __ret;
    __asm__("sqabs %0.8b, %1.8b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int8_t
vqabsb_s8(int8_t __s0)
{
    int __w0 = __s0;
    int __ret;
    float64x2_t __t0;
    __asm__("fmov %s1, %w2\n\tsqabs %b1, %b1\n\tsmov %w0, %1.b[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__w0));
    return (int8_t)__ret;
}

__CCC_NEON_FN int64_t
vqabsd_s64(int64_t __s0)
{
    unsigned long long __ret;
    float64x2_t __t0;
    __asm__("fmov %d1, %2\n\tsqabs %d1, %d1\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0));
    return (int64_t)__ret;
}

__CCC_NEON_FN int16_t
vqabsh_s16(int16_t __s0)
{
    int __w0 = __s0;
    int __ret;
    float64x2_t __t0;
    __asm__("fmov %s1, %w2\n\tsqabs %h1, %h1\n\tsmov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__w0));
    return (int16_t)__ret;
}

__CCC_NEON_FN int16x8_t
vqabsq_s16(int16x8_t __s0)
{
    int16x8_t __ret;
    __asm__("sqabs %0.8h, %1.8h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vqabsq_s32(int32x4_t __s0)
{
    int32x4_t __ret;
    __asm__("sqabs %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vqabsq_s64(int64x2_t __s0)
{
    int64x2_t __ret;
    __asm__("sqabs %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vqabsq_s8(int8x16_t __s0)
{
    int8x16_t __ret;
    __asm__("sqabs %0.16b, %1.16b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int32_t
vqabss_s32(int32_t __s0)
{
    int __w0 = __s0;
    int __ret;
    float64x2_t __t0;
    __asm__("fmov %s1, %w2\n\tsqabs %s1, %s1\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0) : "r"(__w0));
    return (int32_t)__ret;
}

__CCC_NEON_FN int16x4_t
vqadd_s16(int16x4_t __s0, int16x4_t __s1)
{
    int16x4_t __ret;
    __asm__("sqadd %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vqadd_s32(int32x2_t __s0, int32x2_t __s1)
{
    int32x2_t __ret;
    __asm__("sqadd %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x1_t
vqadd_s64(int64x1_t __s0, int64x1_t __s1)
{
    int64x1_t __ret;
    __asm__("sqadd %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vqadd_s8(int8x8_t __s0, int8x8_t __s1)
{
    int8x8_t __ret;
    __asm__("sqadd %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vqadd_u16(uint16x4_t __s0, uint16x4_t __s1)
{
    uint16x4_t __ret;
    __asm__("uqadd %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vqadd_u32(uint32x2_t __s0, uint32x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("uqadd %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vqadd_u64(uint64x1_t __s0, uint64x1_t __s1)
{
    uint64x1_t __ret;
    __asm__("uqadd %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vqadd_u8(uint8x8_t __s0, uint8x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("uqadd %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8_t
vqaddb_s8(int8_t __s0, int8_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tsqadd %b1, %b1, %b2\n\tsmov %w0, %1.b[0]" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (int8_t)__ret;
}

__CCC_NEON_FN uint8_t
vqaddb_u8(uint8_t __s0, uint8_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tuqadd %b1, %b1, %b2\n\tumov %w0, %1.b[0]" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (uint8_t)__ret;
}

__CCC_NEON_FN int64_t
vqaddd_s64(int64_t __s0, int64_t __s1)
{
    unsigned long long __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %d1, %3\n\tfmov %d2, %4\n\tsqadd %d1, %d1, %d2\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__s0), "r"(__s1));
    return (int64_t)__ret;
}

__CCC_NEON_FN uint64_t
vqaddd_u64(uint64_t __s0, uint64_t __s1)
{
    unsigned long long __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %d1, %3\n\tfmov %d2, %4\n\tuqadd %d1, %d1, %d2\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__s0), "r"(__s1));
    return (uint64_t)__ret;
}

__CCC_NEON_FN int16_t
vqaddh_s16(int16_t __s0, int16_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tsqadd %h1, %h1, %h2\n\tsmov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (int16_t)__ret;
}

__CCC_NEON_FN uint16_t
vqaddh_u16(uint16_t __s0, uint16_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tuqadd %h1, %h1, %h2\n\tumov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (uint16_t)__ret;
}

__CCC_NEON_FN int64x2_t
vqaddq_s64(int64x2_t __s0, int64x2_t __s1)
{
    int64x2_t __ret;
    __asm__("sqadd %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vqaddq_s8(int8x16_t __s0, int8x16_t __s1)
{
    int8x16_t __ret;
    __asm__("sqadd %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vqaddq_u16(uint16x8_t __s0, uint16x8_t __s1)
{
    uint16x8_t __ret;
    __asm__("uqadd %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vqaddq_u32(uint32x4_t __s0, uint32x4_t __s1)
{
    uint32x4_t __ret;
    __asm__("uqadd %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vqaddq_u64(uint64x2_t __s0, uint64x2_t __s1)
{
    uint64x2_t __ret;
    __asm__("uqadd %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32_t
vqadds_s32(int32_t __s0, int32_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tsqadd %s1, %s1, %s2\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (int32_t)__ret;
}

__CCC_NEON_FN uint32_t
vqadds_u32(uint32_t __s0, uint32_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tuqadd %s1, %s1, %s2\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (uint32_t)__ret;
}

#define vqdmlal_high_lane_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int16x4_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tsqdmlal2 %0.4s, %1.8h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vqdmlal_high_lane_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int32x2_t __s2 = (__p2); \
    __asm__("sqdmlal2 %0.2d, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vqdmlal_high_laneq_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int16x8_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tsqdmlal2 %0.4s, %1.8h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vqdmlal_high_laneq_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int32x4_t __s2 = (__p2); \
    __asm__("sqdmlal2 %0.2d, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

__CCC_NEON_FN int32x4_t
vqdmlal_high_n_s16(int32x4_t __s0, int16x8_t __s1, int16_t __s2)
{
    int __w2 = __s2;
    int32x4_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tdup %1.8h, %w3\n\tsqdmlal2 %0.4s, %2.8h, %1.8h" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1), "r"(__w2));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vqdmlal_high_n_s32(int64x2_t __s0, int32x4_t __s1, int32_t __s2)
{
    int __w2 = __s2;
    int64x2_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tdup %1.4s, %w3\n\tsqdmlal2 %0.2d, %2.4s, %1.4s" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1), "r"(__w2));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vqdmlal_high_s16(int32x4_t __s0, int16x8_t __s1, int16x8_t __s2)
{
    __asm__("sqdmlal2 %0.4s, %1.8h, %2.8h" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int64x2_t
vqdmlal_high_s32(int64x2_t __s0, int32x4_t __s1, int32x4_t __s2)
{
    __asm__("sqdmlal2 %0.2d, %1.4s, %2.4s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

#define vqdmlal_lane_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int16x4_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tsqdmlal %0.4s, %1.4h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vqdmlal_lane_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    int32x2_t __s2 = (__p2); \
    __asm__("sqdmlal %0.2d, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vqdmlal_laneq_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int16x8_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tsqdmlal %0.4s, %1.4h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vqdmlal_laneq_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    int32x4_t __s2 = (__p2); \
    __asm__("sqdmlal %0.2d, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

__CCC_NEON_FN int32x4_t
vqdmlal_n_s16(int32x4_t __s0, int16x4_t __s1, int16_t __s2)
{
    int __w2 = __s2;
    int32x4_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tdup %1.4h, %w3\n\tsqdmlal %0.4s, %2.4h, %1.4h" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1), "r"(__w2));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vqdmlal_n_s32(int64x2_t __s0, int32x2_t __s1, int32_t __s2)
{
    int __w2 = __s2;
    int64x2_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tdup %1.2s, %w3\n\tsqdmlal %0.2d, %2.2s, %1.2s" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1), "r"(__w2));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vqdmlal_s16(int32x4_t __s0, int16x4_t __s1, int16x4_t __s2)
{
    __asm__("sqdmlal %0.4s, %1.4h, %2.4h" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int64x2_t
vqdmlal_s32(int64x2_t __s0, int32x2_t __s1, int32x2_t __s2)
{
    __asm__("sqdmlal %0.2d, %1.2s, %2.2s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

#define vqdmlalh_lane_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int __s0 = (__p0); \
    int __s1 = (__p1); \
    int16x4_t __s2 = (__p2); \
    int __ret; \
    float64x2_t __t0; \
    float64x2_t __t1; \
    __asm__("mov v7.16b, %3.16b\n\tfmov %s1, %w5\n\tfmov %s2, %w4\n\tsqdmlal %s2, %h1, v7.h[%c6]\n\tfmov %w0, %s2" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "w"(__s2), "r"(__s0), "r"(__s1), "i"((__p3)) : "v7"); \
    (int32_t)__ret; \
})

#define vqdmlalh_laneq_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int __s0 = (__p0); \
    int __s1 = (__p1); \
    int16x8_t __s2 = (__p2); \
    int __ret; \
    float64x2_t __t0; \
    float64x2_t __t1; \
    __asm__("mov v7.16b, %3.16b\n\tfmov %s1, %w5\n\tfmov %s2, %w4\n\tsqdmlal %s2, %h1, v7.h[%c6]\n\tfmov %w0, %s2" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "w"(__s2), "r"(__s0), "r"(__s1), "i"((__p3)) : "v7"); \
    (int32_t)__ret; \
})

__CCC_NEON_FN int32_t
vqdmlalh_s16(int32_t __s0, int16_t __s1, int16_t __s2)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __w2 = __s2;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w4\n\tfmov s7, %w5\n\tfmov %s2, %w3\n\tsqdmlal %s2, %h1, v7.h[0]\n\tfmov %w0, %s2" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1), "r"(__w2) : "v7");
    return (int32_t)__ret;
}

#define vqdmlals_lane_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    int __s1 = (__p1); \
    int32x2_t __s2 = (__p2); \
    unsigned long long __ret; \
    float64x2_t __t0; \
    float64x2_t __t1; \
    __asm__("fmov %d1, %4\n\tfmov %s2, %w5\n\tsqdmlal %d1, %s2, %3.s[%c6]\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "w"(__s2), "r"(__s0), "r"(__s1), "i"((__p3))); \
    (int64_t)__ret; \
})

#define vqdmlals_laneq_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    int __s1 = (__p1); \
    int32x4_t __s2 = (__p2); \
    unsigned long long __ret; \
    float64x2_t __t0; \
    float64x2_t __t1; \
    __asm__("fmov %d1, %4\n\tfmov %s2, %w5\n\tsqdmlal %d1, %s2, %3.s[%c6]\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "w"(__s2), "r"(__s0), "r"(__s1), "i"((__p3))); \
    (int64_t)__ret; \
})

__CCC_NEON_FN int64_t
vqdmlals_s32(int64_t __s0, int32_t __s1, int32_t __s2)
{
    int __w1 = __s1;
    int __w2 = __s2;
    unsigned long long __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    float64x2_t __t2;
    __asm__("fmov %d1, %4\n\tfmov %s2, %w5\n\tfmov %s3, %w6\n\tsqdmlal %d1, %s2, %s3\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1), "=&w"(__t2) : "r"(__s0), "r"(__w1), "r"(__w2));
    return (int64_t)__ret;
}

#define vqdmlsl_high_lane_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int16x4_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tsqdmlsl2 %0.4s, %1.8h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vqdmlsl_high_lane_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int32x2_t __s2 = (__p2); \
    __asm__("sqdmlsl2 %0.2d, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vqdmlsl_high_laneq_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int16x8_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tsqdmlsl2 %0.4s, %1.8h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vqdmlsl_high_laneq_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int32x4_t __s2 = (__p2); \
    __asm__("sqdmlsl2 %0.2d, %1.4s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

__CCC_NEON_FN int32x4_t
vqdmlsl_high_n_s16(int32x4_t __s0, int16x8_t __s1, int16_t __s2)
{
    int __w2 = __s2;
    int32x4_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tdup %1.8h, %w3\n\tsqdmlsl2 %0.4s, %2.8h, %1.8h" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1), "r"(__w2));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vqdmlsl_high_n_s32(int64x2_t __s0, int32x4_t __s1, int32_t __s2)
{
    int __w2 = __s2;
    int64x2_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tdup %1.4s, %w3\n\tsqdmlsl2 %0.2d, %2.4s, %1.4s" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1), "r"(__w2));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vqdmlsl_high_s16(int32x4_t __s0, int16x8_t __s1, int16x8_t __s2)
{
    __asm__("sqdmlsl2 %0.4s, %1.8h, %2.8h" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int64x2_t
vqdmlsl_high_s32(int64x2_t __s0, int32x4_t __s1, int32x4_t __s2)
{
    __asm__("sqdmlsl2 %0.2d, %1.4s, %2.4s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

#define vqdmlsl_lane_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int16x4_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tsqdmlsl %0.4s, %1.4h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vqdmlsl_lane_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    int32x2_t __s2 = (__p2); \
    __asm__("sqdmlsl %0.2d, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

#define vqdmlsl_laneq_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int16x8_t __s2 = (__p2); \
    __asm__("mov v7.16b, %2.16b\n\tsqdmlsl %0.4s, %1.4h, v7.h[%c3]" : "+&w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3)) : "v7"); \
    __s0; \
})

#define vqdmlsl_laneq_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    int32x4_t __s2 = (__p2); \
    __asm__("sqdmlsl %0.2d, %1.2s, %2.s[%c3]" : "+w"(__s0) : "w"(__s1), "w"(__s2), "i"((__p3))); \
    __s0; \
})

__CCC_NEON_FN int32x4_t
vqdmlsl_n_s16(int32x4_t __s0, int16x4_t __s1, int16_t __s2)
{
    int __w2 = __s2;
    int32x4_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tdup %1.4h, %w3\n\tsqdmlsl %0.4s, %2.4h, %1.4h" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1), "r"(__w2));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vqdmlsl_n_s32(int64x2_t __s0, int32x2_t __s1, int32_t __s2)
{
    int __w2 = __s2;
    int64x2_t __ret;
    __asm__("mov %0.16b, %1.16b\n\tdup %1.2s, %w3\n\tsqdmlsl %0.2d, %2.2s, %1.2s" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1), "r"(__w2));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vqdmlsl_s16(int32x4_t __s0, int16x4_t __s1, int16x4_t __s2)
{
    __asm__("sqdmlsl %0.4s, %1.4h, %2.4h" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int64x2_t
vqdmlsl_s32(int64x2_t __s0, int32x2_t __s1, int32x2_t __s2)
{
    __asm__("sqdmlsl %0.2d, %1.2s, %2.2s" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

#define vqdmlslh_lane_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int __s0 = (__p0); \
    int __s1 = (__p1); \
    int16x4_t __s2 = (__p2); \
    int __ret; \
    float64x2_t __t0; \
    float64x2_t __t1; \
    __asm__("mov v7.16b, %3.16b\n\tfmov %s1, %w5\n\tfmov %s2, %w4\n\tsqdmlsl %s2, %h1, v7.h[%c6]\n\tfmov %w0, %s2" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "w"(__s2), "r"(__s0), "r"(__s1), "i"((__p3)) : "v7"); \
    (int32_t)__ret; \
})

#define vqdmlslh_laneq_s16(__p0, __p1, __p2, __p3) __extension__ ({ \
    int __s0 = (__p0); \
    int __s1 = (__p1); \
    int16x8_t __s2 = (__p2); \
    int __ret; \
    float64x2_t __t0; \
    float64x2_t __t1; \
    __asm__("mov v7.16b, %3.16b\n\tfmov %s1, %w5\n\tfmov %s2, %w4\n\tsqdmlsl %s2, %h1, v7.h[%c6]\n\tfmov %w0, %s2" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "w"(__s2), "r"(__s0), "r"(__s1), "i"((__p3)) : "v7"); \
    (int32_t)__ret; \
})

__CCC_NEON_FN int32_t
vqdmlslh_s16(int32_t __s0, int16_t __s1, int16_t __s2)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __w2 = __s2;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w4\n\tfmov s7, %w5\n\tfmov %s2, %w3\n\tsqdmlsl %s2, %h1, v7.h[0]\n\tfmov %w0, %s2" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1), "r"(__w2) : "v7");
    return (int32_t)__ret;
}

#define vqdmlsls_lane_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    int __s1 = (__p1); \
    int32x2_t __s2 = (__p2); \
    unsigned long long __ret; \
    float64x2_t __t0; \
    float64x2_t __t1; \
    __asm__("fmov %d1, %4\n\tfmov %s2, %w5\n\tsqdmlsl %d1, %s2, %3.s[%c6]\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "w"(__s2), "r"(__s0), "r"(__s1), "i"((__p3))); \
    (int64_t)__ret; \
})

#define vqdmlsls_laneq_s32(__p0, __p1, __p2, __p3) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    int __s1 = (__p1); \
    int32x4_t __s2 = (__p2); \
    unsigned long long __ret; \
    float64x2_t __t0; \
    float64x2_t __t1; \
    __asm__("fmov %d1, %4\n\tfmov %s2, %w5\n\tsqdmlsl %d1, %s2, %3.s[%c6]\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "w"(__s2), "r"(__s0), "r"(__s1), "i"((__p3))); \
    (int64_t)__ret; \
})

__CCC_NEON_FN int64_t
vqdmlsls_s32(int64_t __s0, int32_t __s1, int32_t __s2)
{
    int __w1 = __s1;
    int __w2 = __s2;
    unsigned long long __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    float64x2_t __t2;
    __asm__("fmov %d1, %4\n\tfmov %s2, %w5\n\tfmov %s3, %w6\n\tsqdmlsl %d1, %s2, %s3\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1), "=&w"(__t2) : "r"(__s0), "r"(__w1), "r"(__w2));
    return (int64_t)__ret;
}

#define vqdmulh_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int16x4_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tsqdmulh %0.4h, %1.4h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vqdmulh_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    int32x2_t __ret; \
    __asm__("sqdmulh %0.2s, %1.2s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vqdmulh_laneq_s16(__p0, __p1, __p2) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int16x4_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tsqdmulh %0.4h, %1.4h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vqdmulh_laneq_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int32x2_t __ret; \
    __asm__("sqdmulh %0.2s, %1.2s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

__CCC_NEON_FN int16x4_t
vqdmulh_n_s16(int16x4_t __s0, int16_t __s1)
{
    int __w1 = __s1;
    int16x4_t __ret;
    __asm__("dup %0.4h, %w2\n\tsqdmulh %0.4h, %1.4h, %0.4h" : "=&w"(__ret) : "w"(__s0), "r"(__w1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vqdmulh_n_s32(int32x2_t __s0, int32_t __s1)
{
    int __w1 = __s1;
    int32x2_t __ret;
    __asm__("dup %0.2s, %w2\n\tsqdmulh %0.2s, %1.2s, %0.2s" : "=&w"(__ret) : "w"(__s0), "r"(__w1));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vqdmulh_s16(int16x4_t __s0, int16x4_t __s1)
{
    int16x4_t __ret;
    __asm__("sqdmulh %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vqdmulh_s32(int32x2_t __s0, int32x2_t __s1)
{
    int32x2_t __ret;
    __asm__("sqdmulh %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

#define vqdmulhh_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    int __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("mov v7.16b, %2.16b\n\tfmov %s1, %w3\n\tsqdmulh h7, %h1, v7.h[%c4]\n\tsmov %w0, v7.h[0]" : "=&r"(__ret), "=&w"(__t0) : "w"(__s1), "r"(__s0), "i"((__p2)) : "v7"); \
    (int16_t)__ret; \
})

#define vqdmulhh_laneq_s16(__p0, __p1, __p2) __extension__ ({ \
    int __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("mov v7.16b, %2.16b\n\tfmov %s1, %w3\n\tsqdmulh h7, %h1, v7.h[%c4]\n\tsmov %w0, v7.h[0]" : "=&r"(__ret), "=&w"(__t0) : "w"(__s1), "r"(__s0), "i"((__p2)) : "v7"); \
    (int16_t)__ret; \
})

__CCC_NEON_FN int16_t
vqdmulhh_s16(int16_t __s0, int16_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tsqdmulh %h1, %h1, %h2\n\tsmov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (int16_t)__ret;
}

#define vqdmulhq_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int16x8_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tsqdmulh %0.8h, %1.8h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vqdmulhq_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    int32x4_t __ret; \
    __asm__("sqdmulh %0.4s, %1.4s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vqdmulhq_laneq_s16(__p0, __p1, __p2) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int16x8_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tsqdmulh %0.8h, %1.8h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vqdmulhq_laneq_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int32x4_t __ret; \
    __asm__("sqdmulh %0.4s, %1.4s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

__CCC_NEON_FN int16x8_t
vqdmulhq_n_s16(int16x8_t __s0, int16_t __s1)
{
    int __w1 = __s1;
    int16x8_t __ret;
    __asm__("dup %0.8h, %w2\n\tsqdmulh %0.8h, %1.8h, %0.8h" : "=&w"(__ret) : "w"(__s0), "r"(__w1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vqdmulhq_n_s32(int32x4_t __s0, int32_t __s1)
{
    int __w1 = __s1;
    int32x4_t __ret;
    __asm__("dup %0.4s, %w2\n\tsqdmulh %0.4s, %1.4s, %0.4s" : "=&w"(__ret) : "w"(__s0), "r"(__w1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vqdmulhq_s16(int16x8_t __s0, int16x8_t __s1)
{
    int16x8_t __ret;
    __asm__("sqdmulh %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vqdmulhq_s32(int32x4_t __s0, int32x4_t __s1)
{
    int32x4_t __ret;
    __asm__("sqdmulh %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

#define vqdmulhs_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    int __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s2, %w3\n\tsqdmulh %s1, %s2, %1.s[%c4]\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s1), "=&w"(__t0) : "r"(__s0), "i"((__p2))); \
    (int32_t)__ret; \
})

#define vqdmulhs_laneq_s32(__p0, __p1, __p2) __extension__ ({ \
    int __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s2, %w3\n\tsqdmulh %s1, %s2, %1.s[%c4]\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s1), "=&w"(__t0) : "r"(__s0), "i"((__p2))); \
    (int32_t)__ret; \
})

__CCC_NEON_FN int32_t
vqdmulhs_s32(int32_t __s0, int32_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tsqdmulh %s1, %s1, %s2\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (int32_t)__ret;
}

#define vqdmull_high_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int32x4_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tsqdmull2 %0.4s, %1.8h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vqdmull_high_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    int64x2_t __ret; \
    __asm__("sqdmull2 %0.2d, %1.4s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vqdmull_high_laneq_s16(__p0, __p1, __p2) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int32x4_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tsqdmull2 %0.4s, %1.8h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vqdmull_high_laneq_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int64x2_t __ret; \
    __asm__("sqdmull2 %0.2d, %1.4s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

__CCC_NEON_FN int32x4_t
vqdmull_high_n_s16(int16x8_t __s0, int16_t __s1)
{
    int __w1 = __s1;
    int32x4_t __ret;
    __asm__("dup %0.8h, %w2\n\tsqdmull2 %0.4s, %1.8h, %0.8h" : "=&w"(__ret) : "w"(__s0), "r"(__w1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vqdmull_high_n_s32(int32x4_t __s0, int32_t __s1)
{
    int __w1 = __s1;
    int64x2_t __ret;
    __asm__("dup %0.4s, %w2\n\tsqdmull2 %0.2d, %1.4s, %0.4s" : "=&w"(__ret) : "w"(__s0), "r"(__w1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vqdmull_high_s16(int16x8_t __s0, int16x8_t __s1)
{
    int32x4_t __ret;
    __asm__("sqdmull2 %0.4s, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vqdmull_high_s32(int32x4_t __s0, int32x4_t __s1)
{
    int64x2_t __ret;
    __asm__("sqdmull2 %0.2d, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

#define vqdmull_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int32x4_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tsqdmull %0.4s, %1.4h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vqdmull_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    int64x2_t __ret; \
    __asm__("sqdmull %0.2d, %1.2s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vqdmull_laneq_s16(__p0, __p1, __p2) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int32x4_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tsqdmull %0.4s, %1.4h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vqdmull_laneq_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int64x2_t __ret; \
    __asm__("sqdmull %0.2d, %1.2s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

__CCC_NEON_FN int32x4_t
vqdmull_n_s16(int16x4_t __s0, int16_t __s1)
{
    int __w1 = __s1;
    int32x4_t __ret;
    __asm__("dup %0.4h, %w2\n\tsqdmull %0.4s, %1.4h, %0.4h" : "=&w"(__ret) : "w"(__s0), "r"(__w1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vqdmull_n_s32(int32x2_t __s0, int32_t __s1)
{
    int __w1 = __s1;
    int64x2_t __ret;
    __asm__("dup %0.2s, %w2\n\tsqdmull %0.2d, %1.2s, %0.2s" : "=&w"(__ret) : "w"(__s0), "r"(__w1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vqdmull_s16(int16x4_t __s0, int16x4_t __s1)
{
    int32x4_t __ret;
    __asm__("sqdmull %0.4s, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vqdmull_s32(int32x2_t __s0, int32x2_t __s1)
{
    int64x2_t __ret;
    __asm__("sqdmull %0.2d, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

#define vqdmullh_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    int __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("mov v7.16b, %2.16b\n\tfmov %s1, %w3\n\tsqdmull s7, %h1, v7.h[%c4]\n\tfmov %w0, s7" : "=&r"(__ret), "=&w"(__t0) : "w"(__s1), "r"(__s0), "i"((__p2)) : "v7"); \
    (int32_t)__ret; \
})

#define vqdmullh_laneq_s16(__p0, __p1, __p2) __extension__ ({ \
    int __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("mov v7.16b, %2.16b\n\tfmov %s1, %w3\n\tsqdmull s7, %h1, v7.h[%c4]\n\tfmov %w0, s7" : "=&r"(__ret), "=&w"(__t0) : "w"(__s1), "r"(__s0), "i"((__p2)) : "v7"); \
    (int32_t)__ret; \
})

__CCC_NEON_FN int32_t
vqdmullh_s16(int16_t __s0, int16_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tsqdmull %s1, %h1, %h2\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (int32_t)__ret;
}

#define vqdmulls_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    int __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    unsigned long long __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s2, %w3\n\tsqdmull %d1, %s2, %1.s[%c4]\n\tfmov %0, %d1" : "=&r"(__ret), "+&w"(__s1), "=&w"(__t0) : "r"(__s0), "i"((__p2))); \
    (int64_t)__ret; \
})

#define vqdmulls_laneq_s32(__p0, __p1, __p2) __extension__ ({ \
    int __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    unsigned long long __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s2, %w3\n\tsqdmull %d1, %s2, %1.s[%c4]\n\tfmov %0, %d1" : "=&r"(__ret), "+&w"(__s1), "=&w"(__t0) : "r"(__s0), "i"((__p2))); \
    (int64_t)__ret; \
})

__CCC_NEON_FN int64_t
vqdmulls_s32(int32_t __s0, int32_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    unsigned long long __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tsqdmull %d1, %s1, %s2\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (int64_t)__ret;
}

__CCC_NEON_FN int8x16_t
vqmovn_high_s16(int8x8_t __s0, int16x8_t __s1)
{
    int8x16_t __ret;
    __asm__("fmov %d0, %d1\n\tsqxtn2 %0.16b, %2.8h" : "=&w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vqmovn_high_s32(int16x4_t __s0, int32x4_t __s1)
{
    int16x8_t __ret;
    __asm__("fmov %d0, %d1\n\tsqxtn2 %0.8h, %2.4s" : "=&w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vqmovn_high_s64(int32x2_t __s0, int64x2_t __s1)
{
    int32x4_t __ret;
    __asm__("fmov %d0, %d1\n\tsqxtn2 %0.4s, %2.2d" : "=&w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vqmovn_high_u16(uint8x8_t __s0, uint16x8_t __s1)
{
    uint8x16_t __ret;
    __asm__("fmov %d0, %d1\n\tuqxtn2 %0.16b, %2.8h" : "=&w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vqmovn_high_u32(uint16x4_t __s0, uint32x4_t __s1)
{
    uint16x8_t __ret;
    __asm__("fmov %d0, %d1\n\tuqxtn2 %0.8h, %2.4s" : "=&w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vqmovn_high_u64(uint32x2_t __s0, uint64x2_t __s1)
{
    uint32x4_t __ret;
    __asm__("fmov %d0, %d1\n\tuqxtn2 %0.4s, %2.2d" : "=&w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vqmovn_s16(int16x8_t __s0)
{
    int8x8_t __ret;
    __asm__("sqxtn %0.8b, %1.8h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vqmovn_s64(int64x2_t __s0)
{
    int32x2_t __ret;
    __asm__("sqxtn %0.2s, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vqmovn_u16(uint16x8_t __s0)
{
    uint8x8_t __ret;
    __asm__("uqxtn %0.8b, %1.8h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vqmovn_u32(uint32x4_t __s0)
{
    uint16x4_t __ret;
    __asm__("uqxtn %0.4h, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vqmovn_u64(uint64x2_t __s0)
{
    uint32x2_t __ret;
    __asm__("uqxtn %0.2s, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int32_t
vqmovnd_s64(int64_t __s0)
{
    int __ret;
    float64x2_t __t0;
    __asm__("fmov %d1, %2\n\tsqxtn %s1, %d1\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0));
    return (int32_t)__ret;
}

__CCC_NEON_FN uint32_t
vqmovnd_u64(uint64_t __s0)
{
    int __ret;
    float64x2_t __t0;
    __asm__("fmov %d1, %2\n\tuqxtn %s1, %d1\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0));
    return (uint32_t)__ret;
}

__CCC_NEON_FN int8_t
vqmovnh_s16(int16_t __s0)
{
    int __w0 = __s0;
    int __ret;
    float64x2_t __t0;
    __asm__("fmov %s1, %w2\n\tsqxtn %b1, %h1\n\tsmov %w0, %1.b[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__w0));
    return (int8_t)__ret;
}

__CCC_NEON_FN uint8_t
vqmovnh_u16(uint16_t __s0)
{
    int __w0 = __s0;
    int __ret;
    float64x2_t __t0;
    __asm__("fmov %s1, %w2\n\tuqxtn %b1, %h1\n\tumov %w0, %1.b[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__w0));
    return (uint8_t)__ret;
}

__CCC_NEON_FN int16_t
vqmovns_s32(int32_t __s0)
{
    int __w0 = __s0;
    int __ret;
    float64x2_t __t0;
    __asm__("fmov %s1, %w2\n\tsqxtn %h1, %s1\n\tsmov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__w0));
    return (int16_t)__ret;
}

__CCC_NEON_FN uint16_t
vqmovns_u32(uint32_t __s0)
{
    int __w0 = __s0;
    int __ret;
    float64x2_t __t0;
    __asm__("fmov %s1, %w2\n\tuqxtn %h1, %s1\n\tumov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__w0));
    return (uint16_t)__ret;
}

__CCC_NEON_FN uint8x16_t
vqmovun_high_s16(uint8x8_t __s0, int16x8_t __s1)
{
    uint8x16_t __ret;
    __asm__("fmov %d0, %d1\n\tsqxtun2 %0.16b, %2.8h" : "=&w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vqmovun_high_s32(uint16x4_t __s0, int32x4_t __s1)
{
    uint16x8_t __ret;
    __asm__("fmov %d0, %d1\n\tsqxtun2 %0.8h, %2.4s" : "=&w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vqmovun_high_s64(uint32x2_t __s0, int64x2_t __s1)
{
    uint32x4_t __ret;
    __asm__("fmov %d0, %d1\n\tsqxtun2 %0.4s, %2.2d" : "=&w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vqmovun_s16(int16x8_t __s0)
{
    uint8x8_t __ret;
    __asm__("sqxtun %0.8b, %1.8h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vqmovun_s32(int32x4_t __s0)
{
    uint16x4_t __ret;
    __asm__("sqxtun %0.4h, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vqmovun_s64(int64x2_t __s0)
{
    uint32x2_t __ret;
    __asm__("sqxtun %0.2s, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32_t
vqmovund_s64(int64_t __s0)
{
    int __ret;
    float64x2_t __t0;
    __asm__("fmov %d1, %2\n\tsqxtun %s1, %d1\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0));
    return (uint32_t)__ret;
}

__CCC_NEON_FN uint8_t
vqmovunh_s16(int16_t __s0)
{
    int __w0 = __s0;
    int __ret;
    float64x2_t __t0;
    __asm__("fmov %s1, %w2\n\tsqxtun %b1, %h1\n\tumov %w0, %1.b[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__w0));
    return (uint8_t)__ret;
}

__CCC_NEON_FN uint16_t
vqmovuns_s32(int32_t __s0)
{
    int __w0 = __s0;
    int __ret;
    float64x2_t __t0;
    __asm__("fmov %s1, %w2\n\tsqxtun %h1, %s1\n\tumov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__w0));
    return (uint16_t)__ret;
}

__CCC_NEON_FN int16x4_t
vqneg_s16(int16x4_t __s0)
{
    int16x4_t __ret;
    __asm__("sqneg %0.4h, %1.4h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vqneg_s32(int32x2_t __s0)
{
    int32x2_t __ret;
    __asm__("sqneg %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64x1_t
vqneg_s64(int64x1_t __s0)
{
    int64x1_t __ret;
    __asm__("sqneg %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vqneg_s8(int8x8_t __s0)
{
    int8x8_t __ret;
    __asm__("sqneg %0.8b, %1.8b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int8_t
vqnegb_s8(int8_t __s0)
{
    int __w0 = __s0;
    int __ret;
    float64x2_t __t0;
    __asm__("fmov %s1, %w2\n\tsqneg %b1, %b1\n\tsmov %w0, %1.b[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__w0));
    return (int8_t)__ret;
}

__CCC_NEON_FN int64_t
vqnegd_s64(int64_t __s0)
{
    unsigned long long __ret;
    float64x2_t __t0;
    __asm__("fmov %d1, %2\n\tsqneg %d1, %d1\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0));
    return (int64_t)__ret;
}

__CCC_NEON_FN int16_t
vqnegh_s16(int16_t __s0)
{
    int __w0 = __s0;
    int __ret;
    float64x2_t __t0;
    __asm__("fmov %s1, %w2\n\tsqneg %h1, %h1\n\tsmov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__w0));
    return (int16_t)__ret;
}

__CCC_NEON_FN int16x8_t
vqnegq_s16(int16x8_t __s0)
{
    int16x8_t __ret;
    __asm__("sqneg %0.8h, %1.8h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vqnegq_s32(int32x4_t __s0)
{
    int32x4_t __ret;
    __asm__("sqneg %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vqnegq_s64(int64x2_t __s0)
{
    int64x2_t __ret;
    __asm__("sqneg %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vqnegq_s8(int8x16_t __s0)
{
    int8x16_t __ret;
    __asm__("sqneg %0.16b, %1.16b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int32_t
vqnegs_s32(int32_t __s0)
{
    int __w0 = __s0;
    int __ret;
    float64x2_t __t0;
    __asm__("fmov %s1, %w2\n\tsqneg %s1, %s1\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0) : "r"(__w0));
    return (int32_t)__ret;
}

#define vqrdmulh_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int16x4_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tsqrdmulh %0.4h, %1.4h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vqrdmulh_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    int32x2_t __ret; \
    __asm__("sqrdmulh %0.2s, %1.2s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vqrdmulh_laneq_s16(__p0, __p1, __p2) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int16x4_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tsqrdmulh %0.4h, %1.4h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vqrdmulh_laneq_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int32x2_t __ret; \
    __asm__("sqrdmulh %0.2s, %1.2s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

__CCC_NEON_FN int16x4_t
vqrdmulh_n_s16(int16x4_t __s0, int16_t __s1)
{
    int __w1 = __s1;
    int16x4_t __ret;
    __asm__("dup %0.4h, %w2\n\tsqrdmulh %0.4h, %1.4h, %0.4h" : "=&w"(__ret) : "w"(__s0), "r"(__w1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vqrdmulh_n_s32(int32x2_t __s0, int32_t __s1)
{
    int __w1 = __s1;
    int32x2_t __ret;
    __asm__("dup %0.2s, %w2\n\tsqrdmulh %0.2s, %1.2s, %0.2s" : "=&w"(__ret) : "w"(__s0), "r"(__w1));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vqrdmulh_s16(int16x4_t __s0, int16x4_t __s1)
{
    int16x4_t __ret;
    __asm__("sqrdmulh %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vqrdmulh_s32(int32x2_t __s0, int32x2_t __s1)
{
    int32x2_t __ret;
    __asm__("sqrdmulh %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

#define vqrdmulhh_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    int __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("mov v7.16b, %2.16b\n\tfmov %s1, %w3\n\tsqrdmulh h7, %h1, v7.h[%c4]\n\tsmov %w0, v7.h[0]" : "=&r"(__ret), "=&w"(__t0) : "w"(__s1), "r"(__s0), "i"((__p2)) : "v7"); \
    (int16_t)__ret; \
})

#define vqrdmulhh_laneq_s16(__p0, __p1, __p2) __extension__ ({ \
    int __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("mov v7.16b, %2.16b\n\tfmov %s1, %w3\n\tsqrdmulh h7, %h1, v7.h[%c4]\n\tsmov %w0, v7.h[0]" : "=&r"(__ret), "=&w"(__t0) : "w"(__s1), "r"(__s0), "i"((__p2)) : "v7"); \
    (int16_t)__ret; \
})

__CCC_NEON_FN int16_t
vqrdmulhh_s16(int16_t __s0, int16_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tsqrdmulh %h1, %h1, %h2\n\tsmov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (int16_t)__ret;
}

#define vqrdmulhq_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    int16x8_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tsqrdmulh %0.8h, %1.8h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vqrdmulhq_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    int32x4_t __ret; \
    __asm__("sqrdmulh %0.4s, %1.4s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vqrdmulhq_laneq_s16(__p0, __p1, __p2) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int16x8_t __ret; \
    __asm__("mov v7.16b, %2.16b\n\tsqrdmulh %0.8h, %1.8h, v7.h[%c3]" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2)) : "v7"); \
    __ret; \
})

#define vqrdmulhq_laneq_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int32x4_t __ret; \
    __asm__("sqrdmulh %0.4s, %1.4s, %2.s[%c3]" : "=w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

__CCC_NEON_FN int16x8_t
vqrdmulhq_n_s16(int16x8_t __s0, int16_t __s1)
{
    int __w1 = __s1;
    int16x8_t __ret;
    __asm__("dup %0.8h, %w2\n\tsqrdmulh %0.8h, %1.8h, %0.8h" : "=&w"(__ret) : "w"(__s0), "r"(__w1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vqrdmulhq_n_s32(int32x4_t __s0, int32_t __s1)
{
    int __w1 = __s1;
    int32x4_t __ret;
    __asm__("dup %0.4s, %w2\n\tsqrdmulh %0.4s, %1.4s, %0.4s" : "=&w"(__ret) : "w"(__s0), "r"(__w1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vqrdmulhq_s16(int16x8_t __s0, int16x8_t __s1)
{
    int16x8_t __ret;
    __asm__("sqrdmulh %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vqrdmulhq_s32(int32x4_t __s0, int32x4_t __s1)
{
    int32x4_t __ret;
    __asm__("sqrdmulh %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

#define vqrdmulhs_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    int __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s2, %w3\n\tsqrdmulh %s1, %s2, %1.s[%c4]\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s1), "=&w"(__t0) : "r"(__s0), "i"((__p2))); \
    (int32_t)__ret; \
})

#define vqrdmulhs_laneq_s32(__p0, __p1, __p2) __extension__ ({ \
    int __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s2, %w3\n\tsqrdmulh %s1, %s2, %1.s[%c4]\n\tfmov %w0, %s1" : "=&r"(__ret), "+&w"(__s1), "=&w"(__t0) : "r"(__s0), "i"((__p2))); \
    (int32_t)__ret; \
})

__CCC_NEON_FN int32_t
vqrdmulhs_s32(int32_t __s0, int32_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tsqrdmulh %s1, %s1, %s2\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (int32_t)__ret;
}

__CCC_NEON_FN int16x4_t
vqrshl_s16(int16x4_t __s0, int16x4_t __s1)
{
    int16x4_t __ret;
    __asm__("sqrshl %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vqrshl_s32(int32x2_t __s0, int32x2_t __s1)
{
    int32x2_t __ret;
    __asm__("sqrshl %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x1_t
vqrshl_s64(int64x1_t __s0, int64x1_t __s1)
{
    int64x1_t __ret;
    __asm__("sqrshl %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vqrshl_s8(int8x8_t __s0, int8x8_t __s1)
{
    int8x8_t __ret;
    __asm__("sqrshl %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vqrshl_u16(uint16x4_t __s0, int16x4_t __s1)
{
    uint16x4_t __ret;
    __asm__("uqrshl %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vqrshl_u32(uint32x2_t __s0, int32x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("uqrshl %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vqrshl_u64(uint64x1_t __s0, int64x1_t __s1)
{
    uint64x1_t __ret;
    __asm__("uqrshl %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vqrshl_u8(uint8x8_t __s0, int8x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("uqrshl %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8_t
vqrshlb_s8(int8_t __s0, int8_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tsqrshl %b1, %b1, %b2\n\tsmov %w0, %1.b[0]" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (int8_t)__ret;
}

__CCC_NEON_FN uint8_t
vqrshlb_u8(uint8_t __s0, int8_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tuqrshl %b1, %b1, %b2\n\tumov %w0, %1.b[0]" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (uint8_t)__ret;
}

__CCC_NEON_FN int64_t
vqrshld_s64(int64_t __s0, int64_t __s1)
{
    unsigned long long __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %d1, %3\n\tfmov %d2, %4\n\tsqrshl %d1, %d1, %d2\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__s0), "r"(__s1));
    return (int64_t)__ret;
}

__CCC_NEON_FN uint64_t
vqrshld_u64(uint64_t __s0, int64_t __s1)
{
    unsigned long long __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %d1, %3\n\tfmov %d2, %4\n\tuqrshl %d1, %d1, %d2\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__s0), "r"(__s1));
    return (uint64_t)__ret;
}

__CCC_NEON_FN int16_t
vqrshlh_s16(int16_t __s0, int16_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tsqrshl %h1, %h1, %h2\n\tsmov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (int16_t)__ret;
}

__CCC_NEON_FN uint16_t
vqrshlh_u16(uint16_t __s0, int16_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tuqrshl %h1, %h1, %h2\n\tumov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (uint16_t)__ret;
}

__CCC_NEON_FN int16x8_t
vqrshlq_s16(int16x8_t __s0, int16x8_t __s1)
{
    int16x8_t __ret;
    __asm__("sqrshl %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vqrshlq_s32(int32x4_t __s0, int32x4_t __s1)
{
    int32x4_t __ret;
    __asm__("sqrshl %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vqrshlq_s64(int64x2_t __s0, int64x2_t __s1)
{
    int64x2_t __ret;
    __asm__("sqrshl %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vqrshlq_s8(int8x16_t __s0, int8x16_t __s1)
{
    int8x16_t __ret;
    __asm__("sqrshl %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vqrshlq_u16(uint16x8_t __s0, int16x8_t __s1)
{
    uint16x8_t __ret;
    __asm__("uqrshl %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vqrshlq_u32(uint32x4_t __s0, int32x4_t __s1)
{
    uint32x4_t __ret;
    __asm__("uqrshl %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vqrshlq_u64(uint64x2_t __s0, int64x2_t __s1)
{
    uint64x2_t __ret;
    __asm__("uqrshl %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vqrshlq_u8(uint8x16_t __s0, int8x16_t __s1)
{
    uint8x16_t __ret;
    __asm__("uqrshl %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32_t
vqrshls_s32(int32_t __s0, int32_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tsqrshl %s1, %s1, %s2\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (int32_t)__ret;
}

__CCC_NEON_FN uint32_t
vqrshls_u32(uint32_t __s0, int32_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tuqrshl %s1, %s1, %s2\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (uint32_t)__ret;
}

#define vqrshrn_high_n_s16(__p0, __p1, __p2) __extension__ ({ \
    int8x8_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int8x16_t __ret; \
    __asm__("fmov %d0, %d1\n\tsqrshrn2 %0.16b, %2.8h, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vqrshrn_high_n_s32(__p0, __p1, __p2) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int16x8_t __ret; \
    __asm__("fmov %d0, %d1\n\tsqrshrn2 %0.8h, %2.4s, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vqrshrn_high_n_s64(__p0, __p1, __p2) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int64x2_t __s1 = (__p1); \
    int32x4_t __ret; \
    __asm__("fmov %d0, %d1\n\tsqrshrn2 %0.4s, %2.2d, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vqrshrn_high_n_u16(__p0, __p1, __p2) __extension__ ({ \
    uint8x8_t __s0 = (__p0); \
    uint16x8_t __s1 = (__p1); \
    uint8x16_t __ret; \
    __asm__("fmov %d0, %d1\n\tuqrshrn2 %0.16b, %2.8h, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vqrshrn_high_n_u32(__p0, __p1, __p2) __extension__ ({ \
    uint16x4_t __s0 = (__p0); \
    uint32x4_t __s1 = (__p1); \
    uint16x8_t __ret; \
    __asm__("fmov %d0, %d1\n\tuqrshrn2 %0.8h, %2.4s, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vqrshrn_high_n_u64(__p0, __p1, __p2) __extension__ ({ \
    uint32x2_t __s0 = (__p0); \
    uint64x2_t __s1 = (__p1); \
    uint32x4_t __ret; \
    __asm__("fmov %d0, %d1\n\tuqrshrn2 %0.4s, %2.2d, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vqrshrn_n_s16(__p0, __p1) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int8x8_t __ret; \
    __asm__("sqrshrn %0.8b, %1.8h, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqrshrn_n_s32(__p0, __p1) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int16x4_t __ret; \
    __asm__("sqrshrn %0.4h, %1.4s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqrshrn_n_s64(__p0, __p1) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int32x2_t __ret; \
    __asm__("sqrshrn %0.2s, %1.2d, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqrshrn_n_u16(__p0, __p1) __extension__ ({ \
    uint16x8_t __s0 = (__p0); \
    uint8x8_t __ret; \
    __asm__("uqrshrn %0.8b, %1.8h, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqrshrn_n_u32(__p0, __p1) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint16x4_t __ret; \
    __asm__("uqrshrn %0.4h, %1.4s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqrshrn_n_u64(__p0, __p1) __extension__ ({ \
    uint64x2_t __s0 = (__p0); \
    uint32x2_t __ret; \
    __asm__("uqrshrn %0.2s, %1.2d, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqrshrnd_n_s64(__p0, __p1) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %d1, %2\n\tsqrshrn %s1, %d1, #%c3\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (int32_t)__ret; \
})

#define vqrshrnd_n_u64(__p0, __p1) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %d1, %2\n\tuqrshrn %s1, %d1, #%c3\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (uint32_t)__ret; \
})

#define vqrshrnh_n_s16(__p0, __p1) __extension__ ({ \
    int __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s1, %w2\n\tsqrshrn %b1, %h1, #%c3\n\tsmov %w0, %1.b[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (int8_t)__ret; \
})

#define vqrshrnh_n_u16(__p0, __p1) __extension__ ({ \
    int __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s1, %w2\n\tuqrshrn %b1, %h1, #%c3\n\tumov %w0, %1.b[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (uint8_t)__ret; \
})

#define vqrshrns_n_s32(__p0, __p1) __extension__ ({ \
    int __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s1, %w2\n\tsqrshrn %h1, %s1, #%c3\n\tsmov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (int16_t)__ret; \
})

#define vqrshrns_n_u32(__p0, __p1) __extension__ ({ \
    int __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s1, %w2\n\tuqrshrn %h1, %s1, #%c3\n\tumov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (uint16_t)__ret; \
})

#define vqrshrun_high_n_s16(__p0, __p1, __p2) __extension__ ({ \
    int8x8_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int8x16_t __ret; \
    __asm__("fmov %d0, %d1\n\tsqrshrun2 %0.16b, %2.8h, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vqrshrun_high_n_s32(__p0, __p1, __p2) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int16x8_t __ret; \
    __asm__("fmov %d0, %d1\n\tsqrshrun2 %0.8h, %2.4s, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vqrshrun_high_n_s64(__p0, __p1, __p2) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int64x2_t __s1 = (__p1); \
    int32x4_t __ret; \
    __asm__("fmov %d0, %d1\n\tsqrshrun2 %0.4s, %2.2d, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vqrshrun_n_s16(__p0, __p1) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    uint8x8_t __ret; \
    __asm__("sqrshrun %0.8b, %1.8h, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqrshrun_n_s32(__p0, __p1) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    uint16x4_t __ret; \
    __asm__("sqrshrun %0.4h, %1.4s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqrshrun_n_s64(__p0, __p1) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    uint32x2_t __ret; \
    __asm__("sqrshrun %0.2s, %1.2d, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqrshrund_n_s64(__p0, __p1) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %d1, %2\n\tsqrshrun %s1, %d1, #%c3\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (int32_t)__ret; \
})

#define vqrshrunh_n_s16(__p0, __p1) __extension__ ({ \
    int __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s1, %w2\n\tsqrshrun %b1, %h1, #%c3\n\tsmov %w0, %1.b[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (int8_t)__ret; \
})

#define vqrshruns_n_s32(__p0, __p1) __extension__ ({ \
    int __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s1, %w2\n\tsqrshrun %h1, %s1, #%c3\n\tsmov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (int16_t)__ret; \
})

#define vqshl_n_s16(__p0, __p1) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int16x4_t __ret; \
    __asm__("sqshl %0.4h, %1.4h, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshl_n_s32(__p0, __p1) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int32x2_t __ret; \
    __asm__("sqshl %0.2s, %1.2s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshl_n_s64(__p0, __p1) __extension__ ({ \
    int64x1_t __s0 = (__p0); \
    int64x1_t __ret; \
    __asm__("sqshl %d0, %d1, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshl_n_s8(__p0, __p1) __extension__ ({ \
    int8x8_t __s0 = (__p0); \
    int8x8_t __ret; \
    __asm__("sqshl %0.8b, %1.8b, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshl_n_u16(__p0, __p1) __extension__ ({ \
    uint16x4_t __s0 = (__p0); \
    uint16x4_t __ret; \
    __asm__("uqshl %0.4h, %1.4h, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshl_n_u32(__p0, __p1) __extension__ ({ \
    uint32x2_t __s0 = (__p0); \
    uint32x2_t __ret; \
    __asm__("uqshl %0.2s, %1.2s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshl_n_u64(__p0, __p1) __extension__ ({ \
    uint64x1_t __s0 = (__p0); \
    uint64x1_t __ret; \
    __asm__("uqshl %d0, %d1, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshl_n_u8(__p0, __p1) __extension__ ({ \
    uint8x8_t __s0 = (__p0); \
    uint8x8_t __ret; \
    __asm__("uqshl %0.8b, %1.8b, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

__CCC_NEON_FN int16x4_t
vqshl_s16(int16x4_t __s0, int16x4_t __s1)
{
    int16x4_t __ret;
    __asm__("sqshl %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vqshl_s32(int32x2_t __s0, int32x2_t __s1)
{
    int32x2_t __ret;
    __asm__("sqshl %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x1_t
vqshl_s64(int64x1_t __s0, int64x1_t __s1)
{
    int64x1_t __ret;
    __asm__("sqshl %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vqshl_s8(int8x8_t __s0, int8x8_t __s1)
{
    int8x8_t __ret;
    __asm__("sqshl %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vqshl_u16(uint16x4_t __s0, int16x4_t __s1)
{
    uint16x4_t __ret;
    __asm__("uqshl %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vqshl_u32(uint32x2_t __s0, int32x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("uqshl %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vqshl_u64(uint64x1_t __s0, int64x1_t __s1)
{
    uint64x1_t __ret;
    __asm__("uqshl %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vqshl_u8(uint8x8_t __s0, int8x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("uqshl %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

#define vqshlb_n_s8(__p0, __p1) __extension__ ({ \
    int __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s1, %w2\n\tsqshl %b1, %b1, #%c3\n\tsmov %w0, %1.b[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (int8_t)__ret; \
})

#define vqshlb_n_u8(__p0, __p1) __extension__ ({ \
    int __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s1, %w2\n\tuqshl %b1, %b1, #%c3\n\tumov %w0, %1.b[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (uint8_t)__ret; \
})

__CCC_NEON_FN int8_t
vqshlb_s8(int8_t __s0, int8_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tsqshl %b1, %b1, %b2\n\tsmov %w0, %1.b[0]" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (int8_t)__ret;
}

__CCC_NEON_FN uint8_t
vqshlb_u8(uint8_t __s0, int8_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tuqshl %b1, %b1, %b2\n\tumov %w0, %1.b[0]" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (uint8_t)__ret;
}

#define vqshld_n_s64(__p0, __p1) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    unsigned long long __ret; \
    float64x2_t __t0; \
    __asm__("fmov %d1, %2\n\tsqshl %d1, %d1, #%c3\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (int64_t)__ret; \
})

#define vqshld_n_u64(__p0, __p1) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    unsigned long long __ret; \
    float64x2_t __t0; \
    __asm__("fmov %d1, %2\n\tuqshl %d1, %d1, #%c3\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (uint64_t)__ret; \
})

__CCC_NEON_FN int64_t
vqshld_s64(int64_t __s0, int64_t __s1)
{
    unsigned long long __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %d1, %3\n\tfmov %d2, %4\n\tsqshl %d1, %d1, %d2\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__s0), "r"(__s1));
    return (int64_t)__ret;
}

__CCC_NEON_FN uint64_t
vqshld_u64(uint64_t __s0, int64_t __s1)
{
    unsigned long long __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %d1, %3\n\tfmov %d2, %4\n\tuqshl %d1, %d1, %d2\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__s0), "r"(__s1));
    return (uint64_t)__ret;
}

#define vqshlh_n_s16(__p0, __p1) __extension__ ({ \
    int __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s1, %w2\n\tsqshl %h1, %h1, #%c3\n\tsmov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (int16_t)__ret; \
})

#define vqshlh_n_u16(__p0, __p1) __extension__ ({ \
    int __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s1, %w2\n\tuqshl %h1, %h1, #%c3\n\tumov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (uint16_t)__ret; \
})

__CCC_NEON_FN int16_t
vqshlh_s16(int16_t __s0, int16_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tsqshl %h1, %h1, %h2\n\tsmov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (int16_t)__ret;
}

__CCC_NEON_FN uint16_t
vqshlh_u16(uint16_t __s0, int16_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tuqshl %h1, %h1, %h2\n\tumov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (uint16_t)__ret;
}

#define vqshlq_n_s16(__p0, __p1) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int16x8_t __ret; \
    __asm__("sqshl %0.8h, %1.8h, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshlq_n_s32(__p0, __p1) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int32x4_t __ret; \
    __asm__("sqshl %0.4s, %1.4s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshlq_n_s64(__p0, __p1) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int64x2_t __ret; \
    __asm__("sqshl %0.2d, %1.2d, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshlq_n_s8(__p0, __p1) __extension__ ({ \
    int8x16_t __s0 = (__p0); \
    int8x16_t __ret; \
    __asm__("sqshl %0.16b, %1.16b, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshlq_n_u16(__p0, __p1) __extension__ ({ \
    uint16x8_t __s0 = (__p0); \
    uint16x8_t __ret; \
    __asm__("uqshl %0.8h, %1.8h, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshlq_n_u32(__p0, __p1) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint32x4_t __ret; \
    __asm__("uqshl %0.4s, %1.4s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshlq_n_u64(__p0, __p1) __extension__ ({ \
    uint64x2_t __s0 = (__p0); \
    uint64x2_t __ret; \
    __asm__("uqshl %0.2d, %1.2d, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshlq_n_u8(__p0, __p1) __extension__ ({ \
    uint8x16_t __s0 = (__p0); \
    uint8x16_t __ret; \
    __asm__("uqshl %0.16b, %1.16b, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

__CCC_NEON_FN int16x8_t
vqshlq_s16(int16x8_t __s0, int16x8_t __s1)
{
    int16x8_t __ret;
    __asm__("sqshl %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vqshlq_s32(int32x4_t __s0, int32x4_t __s1)
{
    int32x4_t __ret;
    __asm__("sqshl %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vqshlq_s64(int64x2_t __s0, int64x2_t __s1)
{
    int64x2_t __ret;
    __asm__("sqshl %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vqshlq_s8(int8x16_t __s0, int8x16_t __s1)
{
    int8x16_t __ret;
    __asm__("sqshl %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vqshlq_u16(uint16x8_t __s0, int16x8_t __s1)
{
    uint16x8_t __ret;
    __asm__("uqshl %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vqshlq_u32(uint32x4_t __s0, int32x4_t __s1)
{
    uint32x4_t __ret;
    __asm__("uqshl %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vqshlq_u64(uint64x2_t __s0, int64x2_t __s1)
{
    uint64x2_t __ret;
    __asm__("uqshl %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vqshlq_u8(uint8x16_t __s0, int8x16_t __s1)
{
    uint8x16_t __ret;
    __asm__("uqshl %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

#define vqshls_n_s32(__p0, __p1) __extension__ ({ \
    int __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s1, %w2\n\tsqshl %s1, %s1, #%c3\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (int32_t)__ret; \
})

#define vqshls_n_u32(__p0, __p1) __extension__ ({ \
    int __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s1, %w2\n\tuqshl %s1, %s1, #%c3\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (uint32_t)__ret; \
})

__CCC_NEON_FN int32_t
vqshls_s32(int32_t __s0, int32_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tsqshl %s1, %s1, %s2\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (int32_t)__ret;
}

__CCC_NEON_FN uint32_t
vqshls_u32(uint32_t __s0, int32_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tuqshl %s1, %s1, %s2\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (uint32_t)__ret;
}

#define vqshlu_n_s16(__p0, __p1) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    uint16x4_t __ret; \
    __asm__("sqshlu %0.4h, %1.4h, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshlu_n_s32(__p0, __p1) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    uint32x2_t __ret; \
    __asm__("sqshlu %0.2s, %1.2s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshlu_n_s64(__p0, __p1) __extension__ ({ \
    int64x1_t __s0 = (__p0); \
    uint64x1_t __ret; \
    __asm__("sqshlu %d0, %d1, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshlu_n_s8(__p0, __p1) __extension__ ({ \
    int8x8_t __s0 = (__p0); \
    uint8x8_t __ret; \
    __asm__("sqshlu %0.8b, %1.8b, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshlub_n_s8(__p0, __p1) __extension__ ({ \
    int __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s1, %w2\n\tsqshlu %b1, %b1, #%c3\n\tsmov %w0, %1.b[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (int8_t)__ret; \
})

#define vqshlud_n_s64(__p0, __p1) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    unsigned long long __ret; \
    float64x2_t __t0; \
    __asm__("fmov %d1, %2\n\tsqshlu %d1, %d1, #%c3\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (int64_t)__ret; \
})

#define vqshluh_n_s16(__p0, __p1) __extension__ ({ \
    int __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s1, %w2\n\tsqshlu %h1, %h1, #%c3\n\tsmov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (int16_t)__ret; \
})

#define vqshluq_n_s16(__p0, __p1) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    uint16x8_t __ret; \
    __asm__("sqshlu %0.8h, %1.8h, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshluq_n_s32(__p0, __p1) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    uint32x4_t __ret; \
    __asm__("sqshlu %0.4s, %1.4s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshluq_n_s64(__p0, __p1) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    uint64x2_t __ret; \
    __asm__("sqshlu %0.2d, %1.2d, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshluq_n_s8(__p0, __p1) __extension__ ({ \
    int8x16_t __s0 = (__p0); \
    uint8x16_t __ret; \
    __asm__("sqshlu %0.16b, %1.16b, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshlus_n_s32(__p0, __p1) __extension__ ({ \
    int __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s1, %w2\n\tsqshlu %s1, %s1, #%c3\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (int32_t)__ret; \
})

#define vqshrn_high_n_s16(__p0, __p1, __p2) __extension__ ({ \
    int8x8_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int8x16_t __ret; \
    __asm__("fmov %d0, %d1\n\tsqshrn2 %0.16b, %2.8h, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vqshrn_high_n_s32(__p0, __p1, __p2) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int16x8_t __ret; \
    __asm__("fmov %d0, %d1\n\tsqshrn2 %0.8h, %2.4s, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vqshrn_high_n_s64(__p0, __p1, __p2) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int64x2_t __s1 = (__p1); \
    int32x4_t __ret; \
    __asm__("fmov %d0, %d1\n\tsqshrn2 %0.4s, %2.2d, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vqshrn_high_n_u16(__p0, __p1, __p2) __extension__ ({ \
    uint8x8_t __s0 = (__p0); \
    uint16x8_t __s1 = (__p1); \
    uint8x16_t __ret; \
    __asm__("fmov %d0, %d1\n\tuqshrn2 %0.16b, %2.8h, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vqshrn_high_n_u32(__p0, __p1, __p2) __extension__ ({ \
    uint16x4_t __s0 = (__p0); \
    uint32x4_t __s1 = (__p1); \
    uint16x8_t __ret; \
    __asm__("fmov %d0, %d1\n\tuqshrn2 %0.8h, %2.4s, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vqshrn_high_n_u64(__p0, __p1, __p2) __extension__ ({ \
    uint32x2_t __s0 = (__p0); \
    uint64x2_t __s1 = (__p1); \
    uint32x4_t __ret; \
    __asm__("fmov %d0, %d1\n\tuqshrn2 %0.4s, %2.2d, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vqshrn_n_s16(__p0, __p1) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int8x8_t __ret; \
    __asm__("sqshrn %0.8b, %1.8h, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshrn_n_s32(__p0, __p1) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int16x4_t __ret; \
    __asm__("sqshrn %0.4h, %1.4s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshrn_n_s64(__p0, __p1) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int32x2_t __ret; \
    __asm__("sqshrn %0.2s, %1.2d, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshrn_n_u16(__p0, __p1) __extension__ ({ \
    uint16x8_t __s0 = (__p0); \
    uint8x8_t __ret; \
    __asm__("uqshrn %0.8b, %1.8h, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshrn_n_u32(__p0, __p1) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint16x4_t __ret; \
    __asm__("uqshrn %0.4h, %1.4s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshrn_n_u64(__p0, __p1) __extension__ ({ \
    uint64x2_t __s0 = (__p0); \
    uint32x2_t __ret; \
    __asm__("uqshrn %0.2s, %1.2d, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshrnd_n_s64(__p0, __p1) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %d1, %2\n\tsqshrn %s1, %d1, #%c3\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (int32_t)__ret; \
})

#define vqshrnd_n_u64(__p0, __p1) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %d1, %2\n\tuqshrn %s1, %d1, #%c3\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (uint32_t)__ret; \
})

#define vqshrnh_n_s16(__p0, __p1) __extension__ ({ \
    int __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s1, %w2\n\tsqshrn %b1, %h1, #%c3\n\tsmov %w0, %1.b[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (int8_t)__ret; \
})

#define vqshrnh_n_u16(__p0, __p1) __extension__ ({ \
    int __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s1, %w2\n\tuqshrn %b1, %h1, #%c3\n\tumov %w0, %1.b[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (uint8_t)__ret; \
})

#define vqshrns_n_s32(__p0, __p1) __extension__ ({ \
    int __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s1, %w2\n\tsqshrn %h1, %s1, #%c3\n\tsmov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (int16_t)__ret; \
})

#define vqshrns_n_u32(__p0, __p1) __extension__ ({ \
    int __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s1, %w2\n\tuqshrn %h1, %s1, #%c3\n\tumov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (uint16_t)__ret; \
})

#define vqshrun_high_n_s16(__p0, __p1, __p2) __extension__ ({ \
    int8x8_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int8x16_t __ret; \
    __asm__("fmov %d0, %d1\n\tsqshrun2 %0.16b, %2.8h, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vqshrun_high_n_s32(__p0, __p1, __p2) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int16x8_t __ret; \
    __asm__("fmov %d0, %d1\n\tsqshrun2 %0.8h, %2.4s, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vqshrun_high_n_s64(__p0, __p1, __p2) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int64x2_t __s1 = (__p1); \
    int32x4_t __ret; \
    __asm__("fmov %d0, %d1\n\tsqshrun2 %0.4s, %2.2d, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vqshrun_n_s16(__p0, __p1) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    uint8x8_t __ret; \
    __asm__("sqshrun %0.8b, %1.8h, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshrun_n_s32(__p0, __p1) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    uint16x4_t __ret; \
    __asm__("sqshrun %0.4h, %1.4s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshrun_n_s64(__p0, __p1) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    uint32x2_t __ret; \
    __asm__("sqshrun %0.2s, %1.2d, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vqshrund_n_s64(__p0, __p1) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %d1, %2\n\tsqshrun %s1, %d1, #%c3\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (int32_t)__ret; \
})

#define vqshrunh_n_s16(__p0, __p1) __extension__ ({ \
    int __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s1, %w2\n\tsqshrun %b1, %h1, #%c3\n\tsmov %w0, %1.b[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (int8_t)__ret; \
})

#define vqshruns_n_s32(__p0, __p1) __extension__ ({ \
    int __s0 = (__p0); \
    int __ret; \
    float64x2_t __t0; \
    __asm__("fmov %s1, %w2\n\tsqshrun %h1, %s1, #%c3\n\tsmov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (int16_t)__ret; \
})

__CCC_NEON_FN int16x4_t
vqsub_s16(int16x4_t __s0, int16x4_t __s1)
{
    int16x4_t __ret;
    __asm__("sqsub %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vqsub_s32(int32x2_t __s0, int32x2_t __s1)
{
    int32x2_t __ret;
    __asm__("sqsub %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x1_t
vqsub_s64(int64x1_t __s0, int64x1_t __s1)
{
    int64x1_t __ret;
    __asm__("sqsub %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vqsub_s8(int8x8_t __s0, int8x8_t __s1)
{
    int8x8_t __ret;
    __asm__("sqsub %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vqsub_u16(uint16x4_t __s0, uint16x4_t __s1)
{
    uint16x4_t __ret;
    __asm__("uqsub %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vqsub_u32(uint32x2_t __s0, uint32x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("uqsub %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vqsub_u64(uint64x1_t __s0, uint64x1_t __s1)
{
    uint64x1_t __ret;
    __asm__("uqsub %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vqsub_u8(uint8x8_t __s0, uint8x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("uqsub %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8_t
vqsubb_s8(int8_t __s0, int8_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tsqsub %b1, %b1, %b2\n\tsmov %w0, %1.b[0]" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (int8_t)__ret;
}

__CCC_NEON_FN uint8_t
vqsubb_u8(uint8_t __s0, uint8_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tuqsub %b1, %b1, %b2\n\tumov %w0, %1.b[0]" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (uint8_t)__ret;
}

__CCC_NEON_FN int64_t
vqsubd_s64(int64_t __s0, int64_t __s1)
{
    unsigned long long __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %d1, %3\n\tfmov %d2, %4\n\tsqsub %d1, %d1, %d2\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__s0), "r"(__s1));
    return (int64_t)__ret;
}

__CCC_NEON_FN uint64_t
vqsubd_u64(uint64_t __s0, uint64_t __s1)
{
    unsigned long long __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %d1, %3\n\tfmov %d2, %4\n\tuqsub %d1, %d1, %d2\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__s0), "r"(__s1));
    return (uint64_t)__ret;
}

__CCC_NEON_FN int16_t
vqsubh_s16(int16_t __s0, int16_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tsqsub %h1, %h1, %h2\n\tsmov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (int16_t)__ret;
}

__CCC_NEON_FN uint16_t
vqsubh_u16(uint16_t __s0, uint16_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tuqsub %h1, %h1, %h2\n\tumov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (uint16_t)__ret;
}

__CCC_NEON_FN int16x8_t
vqsubq_s16(int16x8_t __s0, int16x8_t __s1)
{
    int16x8_t __ret;
    __asm__("sqsub %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vqsubq_s32(int32x4_t __s0, int32x4_t __s1)
{
    int32x4_t __ret;
    __asm__("sqsub %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vqsubq_s64(int64x2_t __s0, int64x2_t __s1)
{
    int64x2_t __ret;
    __asm__("sqsub %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vqsubq_s8(int8x16_t __s0, int8x16_t __s1)
{
    int8x16_t __ret;
    __asm__("sqsub %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vqsubq_u32(uint32x4_t __s0, uint32x4_t __s1)
{
    uint32x4_t __ret;
    __asm__("uqsub %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vqsubq_u64(uint64x2_t __s0, uint64x2_t __s1)
{
    uint64x2_t __ret;
    __asm__("uqsub %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32_t
vqsubs_s32(int32_t __s0, int32_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tsqsub %s1, %s1, %s2\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (int32_t)__ret;
}

__CCC_NEON_FN uint32_t
vqsubs_u32(uint32_t __s0, uint32_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tuqsub %s1, %s1, %s2\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (uint32_t)__ret;
}

__CCC_NEON_FN poly8x8_t
vqtbl1_p8(poly8x16_t __s0, uint8x8_t __s1)
{
    poly8x8_t __ret;
    __asm__("tbl %0.8b, { %1.16b }, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vqtbl1_s8(int8x16_t __s0, uint8x8_t __s1)
{
    int8x8_t __ret;
    __asm__("tbl %0.8b, { %1.16b }, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vqtbl1_u8(uint8x16_t __s0, uint8x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("tbl %0.8b, { %1.16b }, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly8x16_t
vqtbl1q_p8(poly8x16_t __s0, uint8x16_t __s1)
{
    poly8x16_t __ret;
    __asm__("tbl %0.16b, { %1.16b }, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vqtbl1q_s8(int8x16_t __s0, uint8x16_t __s1)
{
    int8x16_t __ret;
    __asm__("tbl %0.16b, { %1.16b }, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vqtbl2_p8(poly8x16x2_t __s0, uint8x8_t __s1)
{
    poly8x8_t __ret;
    poly8x16_t __s0_0 = __s0.val[0];
    poly8x16_t __s0_1 = __s0.val[1];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\ttbl %0.8b, { v16.16b, v17.16b }, %3.8b" : "=&w"(__ret) : "w"(__s0_0), "w"(__s0_1), "w"(__s1) : "v16", "v17");
    return __ret;
}

__CCC_NEON_FN int8x8_t
vqtbl2_s8(int8x16x2_t __s0, uint8x8_t __s1)
{
    int8x8_t __ret;
    int8x16_t __s0_0 = __s0.val[0];
    int8x16_t __s0_1 = __s0.val[1];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\ttbl %0.8b, { v16.16b, v17.16b }, %3.8b" : "=&w"(__ret) : "w"(__s0_0), "w"(__s0_1), "w"(__s1) : "v16", "v17");
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vqtbl2_u8(uint8x16x2_t __s0, uint8x8_t __s1)
{
    uint8x8_t __ret;
    uint8x16_t __s0_0 = __s0.val[0];
    uint8x16_t __s0_1 = __s0.val[1];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\ttbl %0.8b, { v16.16b, v17.16b }, %3.8b" : "=&w"(__ret) : "w"(__s0_0), "w"(__s0_1), "w"(__s1) : "v16", "v17");
    return __ret;
}

__CCC_NEON_FN poly8x16_t
vqtbl2q_p8(poly8x16x2_t __s0, uint8x16_t __s1)
{
    poly8x16_t __ret;
    poly8x16_t __s0_0 = __s0.val[0];
    poly8x16_t __s0_1 = __s0.val[1];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\ttbl %0.16b, { v16.16b, v17.16b }, %3.16b" : "=&w"(__ret) : "w"(__s0_0), "w"(__s0_1), "w"(__s1) : "v16", "v17");
    return __ret;
}

__CCC_NEON_FN int8x16_t
vqtbl2q_s8(int8x16x2_t __s0, uint8x16_t __s1)
{
    int8x16_t __ret;
    int8x16_t __s0_0 = __s0.val[0];
    int8x16_t __s0_1 = __s0.val[1];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\ttbl %0.16b, { v16.16b, v17.16b }, %3.16b" : "=&w"(__ret) : "w"(__s0_0), "w"(__s0_1), "w"(__s1) : "v16", "v17");
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vqtbl3_p8(poly8x16x3_t __s0, uint8x8_t __s1)
{
    poly8x8_t __ret;
    poly8x16_t __s0_0 = __s0.val[0];
    poly8x16_t __s0_1 = __s0.val[1];
    poly8x16_t __s0_2 = __s0.val[2];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\tmov v18.16b, %3.16b\n\ttbl %0.8b, { v16.16b, v17.16b, v18.16b }, %4.8b" : "=&w"(__ret) : "w"(__s0_0), "w"(__s0_1), "w"(__s0_2), "w"(__s1) : "v16", "v17", "v18");
    return __ret;
}

__CCC_NEON_FN int8x8_t
vqtbl3_s8(int8x16x3_t __s0, uint8x8_t __s1)
{
    int8x8_t __ret;
    int8x16_t __s0_0 = __s0.val[0];
    int8x16_t __s0_1 = __s0.val[1];
    int8x16_t __s0_2 = __s0.val[2];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\tmov v18.16b, %3.16b\n\ttbl %0.8b, { v16.16b, v17.16b, v18.16b }, %4.8b" : "=&w"(__ret) : "w"(__s0_0), "w"(__s0_1), "w"(__s0_2), "w"(__s1) : "v16", "v17", "v18");
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vqtbl3_u8(uint8x16x3_t __s0, uint8x8_t __s1)
{
    uint8x8_t __ret;
    uint8x16_t __s0_0 = __s0.val[0];
    uint8x16_t __s0_1 = __s0.val[1];
    uint8x16_t __s0_2 = __s0.val[2];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\tmov v18.16b, %3.16b\n\ttbl %0.8b, { v16.16b, v17.16b, v18.16b }, %4.8b" : "=&w"(__ret) : "w"(__s0_0), "w"(__s0_1), "w"(__s0_2), "w"(__s1) : "v16", "v17", "v18");
    return __ret;
}

__CCC_NEON_FN poly8x16_t
vqtbl3q_p8(poly8x16x3_t __s0, uint8x16_t __s1)
{
    poly8x16_t __ret;
    poly8x16_t __s0_0 = __s0.val[0];
    poly8x16_t __s0_1 = __s0.val[1];
    poly8x16_t __s0_2 = __s0.val[2];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\tmov v18.16b, %3.16b\n\ttbl %0.16b, { v16.16b, v17.16b, v18.16b }, %4.16b" : "=&w"(__ret) : "w"(__s0_0), "w"(__s0_1), "w"(__s0_2), "w"(__s1) : "v16", "v17", "v18");
    return __ret;
}

__CCC_NEON_FN int8x16_t
vqtbl3q_s8(int8x16x3_t __s0, uint8x16_t __s1)
{
    int8x16_t __ret;
    int8x16_t __s0_0 = __s0.val[0];
    int8x16_t __s0_1 = __s0.val[1];
    int8x16_t __s0_2 = __s0.val[2];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\tmov v18.16b, %3.16b\n\ttbl %0.16b, { v16.16b, v17.16b, v18.16b }, %4.16b" : "=&w"(__ret) : "w"(__s0_0), "w"(__s0_1), "w"(__s0_2), "w"(__s1) : "v16", "v17", "v18");
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vqtbl4_p8(poly8x16x4_t __s0, uint8x8_t __s1)
{
    poly8x8_t __ret;
    poly8x16_t __s0_0 = __s0.val[0];
    poly8x16_t __s0_1 = __s0.val[1];
    poly8x16_t __s0_2 = __s0.val[2];
    poly8x16_t __s0_3 = __s0.val[3];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\tmov v18.16b, %3.16b\n\tmov v19.16b, %4.16b\n\ttbl %0.8b, { v16.16b, v17.16b, v18.16b, v19.16b }, %5.8b" : "=&w"(__ret) : "w"(__s0_0), "w"(__s0_1), "w"(__s0_2), "w"(__s0_3), "w"(__s1) : "v16", "v17", "v18", "v19");
    return __ret;
}

__CCC_NEON_FN int8x8_t
vqtbl4_s8(int8x16x4_t __s0, uint8x8_t __s1)
{
    int8x8_t __ret;
    int8x16_t __s0_0 = __s0.val[0];
    int8x16_t __s0_1 = __s0.val[1];
    int8x16_t __s0_2 = __s0.val[2];
    int8x16_t __s0_3 = __s0.val[3];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\tmov v18.16b, %3.16b\n\tmov v19.16b, %4.16b\n\ttbl %0.8b, { v16.16b, v17.16b, v18.16b, v19.16b }, %5.8b" : "=&w"(__ret) : "w"(__s0_0), "w"(__s0_1), "w"(__s0_2), "w"(__s0_3), "w"(__s1) : "v16", "v17", "v18", "v19");
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vqtbl4_u8(uint8x16x4_t __s0, uint8x8_t __s1)
{
    uint8x8_t __ret;
    uint8x16_t __s0_0 = __s0.val[0];
    uint8x16_t __s0_1 = __s0.val[1];
    uint8x16_t __s0_2 = __s0.val[2];
    uint8x16_t __s0_3 = __s0.val[3];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\tmov v18.16b, %3.16b\n\tmov v19.16b, %4.16b\n\ttbl %0.8b, { v16.16b, v17.16b, v18.16b, v19.16b }, %5.8b" : "=&w"(__ret) : "w"(__s0_0), "w"(__s0_1), "w"(__s0_2), "w"(__s0_3), "w"(__s1) : "v16", "v17", "v18", "v19");
    return __ret;
}

__CCC_NEON_FN poly8x16_t
vqtbl4q_p8(poly8x16x4_t __s0, uint8x16_t __s1)
{
    poly8x16_t __ret;
    poly8x16_t __s0_0 = __s0.val[0];
    poly8x16_t __s0_1 = __s0.val[1];
    poly8x16_t __s0_2 = __s0.val[2];
    poly8x16_t __s0_3 = __s0.val[3];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\tmov v18.16b, %3.16b\n\tmov v19.16b, %4.16b\n\ttbl %0.16b, { v16.16b, v17.16b, v18.16b, v19.16b }, %5.16b" : "=&w"(__ret) : "w"(__s0_0), "w"(__s0_1), "w"(__s0_2), "w"(__s0_3), "w"(__s1) : "v16", "v17", "v18", "v19");
    return __ret;
}

__CCC_NEON_FN int8x16_t
vqtbl4q_s8(int8x16x4_t __s0, uint8x16_t __s1)
{
    int8x16_t __ret;
    int8x16_t __s0_0 = __s0.val[0];
    int8x16_t __s0_1 = __s0.val[1];
    int8x16_t __s0_2 = __s0.val[2];
    int8x16_t __s0_3 = __s0.val[3];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\tmov v18.16b, %3.16b\n\tmov v19.16b, %4.16b\n\ttbl %0.16b, { v16.16b, v17.16b, v18.16b, v19.16b }, %5.16b" : "=&w"(__ret) : "w"(__s0_0), "w"(__s0_1), "w"(__s0_2), "w"(__s0_3), "w"(__s1) : "v16", "v17", "v18", "v19");
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vqtbx1_p8(poly8x8_t __s0, poly8x16_t __s1, uint8x8_t __s2)
{
    __asm__("tbx %0.8b, { %1.16b }, %2.8b" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int8x8_t
vqtbx1_s8(int8x8_t __s0, int8x16_t __s1, uint8x8_t __s2)
{
    __asm__("tbx %0.8b, { %1.16b }, %2.8b" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN uint8x8_t
vqtbx1_u8(uint8x8_t __s0, uint8x16_t __s1, uint8x8_t __s2)
{
    __asm__("tbx %0.8b, { %1.16b }, %2.8b" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN poly8x16_t
vqtbx1q_p8(poly8x16_t __s0, poly8x16_t __s1, uint8x16_t __s2)
{
    __asm__("tbx %0.16b, { %1.16b }, %2.16b" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int8x16_t
vqtbx1q_s8(int8x16_t __s0, int8x16_t __s1, uint8x16_t __s2)
{
    __asm__("tbx %0.16b, { %1.16b }, %2.16b" : "+w"(__s0) : "w"(__s1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN poly8x8_t
vqtbx2_p8(poly8x8_t __s0, poly8x16x2_t __s1, uint8x8_t __s2)
{
    poly8x16_t __s1_0 = __s1.val[0];
    poly8x16_t __s1_1 = __s1.val[1];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\ttbx %0.8b, { v16.16b, v17.16b }, %3.8b" : "+&w"(__s0) : "w"(__s1_0), "w"(__s1_1), "w"(__s2) : "v16", "v17");
    return __s0;
}

__CCC_NEON_FN int8x8_t
vqtbx2_s8(int8x8_t __s0, int8x16x2_t __s1, uint8x8_t __s2)
{
    int8x16_t __s1_0 = __s1.val[0];
    int8x16_t __s1_1 = __s1.val[1];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\ttbx %0.8b, { v16.16b, v17.16b }, %3.8b" : "+&w"(__s0) : "w"(__s1_0), "w"(__s1_1), "w"(__s2) : "v16", "v17");
    return __s0;
}

__CCC_NEON_FN uint8x8_t
vqtbx2_u8(uint8x8_t __s0, uint8x16x2_t __s1, uint8x8_t __s2)
{
    uint8x16_t __s1_0 = __s1.val[0];
    uint8x16_t __s1_1 = __s1.val[1];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\ttbx %0.8b, { v16.16b, v17.16b }, %3.8b" : "+&w"(__s0) : "w"(__s1_0), "w"(__s1_1), "w"(__s2) : "v16", "v17");
    return __s0;
}

__CCC_NEON_FN poly8x16_t
vqtbx2q_p8(poly8x16_t __s0, poly8x16x2_t __s1, uint8x16_t __s2)
{
    poly8x16_t __s1_0 = __s1.val[0];
    poly8x16_t __s1_1 = __s1.val[1];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\ttbx %0.16b, { v16.16b, v17.16b }, %3.16b" : "+&w"(__s0) : "w"(__s1_0), "w"(__s1_1), "w"(__s2) : "v16", "v17");
    return __s0;
}

__CCC_NEON_FN int8x16_t
vqtbx2q_s8(int8x16_t __s0, int8x16x2_t __s1, uint8x16_t __s2)
{
    int8x16_t __s1_0 = __s1.val[0];
    int8x16_t __s1_1 = __s1.val[1];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\ttbx %0.16b, { v16.16b, v17.16b }, %3.16b" : "+&w"(__s0) : "w"(__s1_0), "w"(__s1_1), "w"(__s2) : "v16", "v17");
    return __s0;
}

__CCC_NEON_FN poly8x8_t
vqtbx3_p8(poly8x8_t __s0, poly8x16x3_t __s1, uint8x8_t __s2)
{
    poly8x16_t __s1_0 = __s1.val[0];
    poly8x16_t __s1_1 = __s1.val[1];
    poly8x16_t __s1_2 = __s1.val[2];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\tmov v18.16b, %3.16b\n\ttbx %0.8b, { v16.16b, v17.16b, v18.16b }, %4.8b" : "+&w"(__s0) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s2) : "v16", "v17", "v18");
    return __s0;
}

__CCC_NEON_FN int8x8_t
vqtbx3_s8(int8x8_t __s0, int8x16x3_t __s1, uint8x8_t __s2)
{
    int8x16_t __s1_0 = __s1.val[0];
    int8x16_t __s1_1 = __s1.val[1];
    int8x16_t __s1_2 = __s1.val[2];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\tmov v18.16b, %3.16b\n\ttbx %0.8b, { v16.16b, v17.16b, v18.16b }, %4.8b" : "+&w"(__s0) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s2) : "v16", "v17", "v18");
    return __s0;
}

__CCC_NEON_FN uint8x8_t
vqtbx3_u8(uint8x8_t __s0, uint8x16x3_t __s1, uint8x8_t __s2)
{
    uint8x16_t __s1_0 = __s1.val[0];
    uint8x16_t __s1_1 = __s1.val[1];
    uint8x16_t __s1_2 = __s1.val[2];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\tmov v18.16b, %3.16b\n\ttbx %0.8b, { v16.16b, v17.16b, v18.16b }, %4.8b" : "+&w"(__s0) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s2) : "v16", "v17", "v18");
    return __s0;
}

__CCC_NEON_FN poly8x16_t
vqtbx3q_p8(poly8x16_t __s0, poly8x16x3_t __s1, uint8x16_t __s2)
{
    poly8x16_t __s1_0 = __s1.val[0];
    poly8x16_t __s1_1 = __s1.val[1];
    poly8x16_t __s1_2 = __s1.val[2];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\tmov v18.16b, %3.16b\n\ttbx %0.16b, { v16.16b, v17.16b, v18.16b }, %4.16b" : "+&w"(__s0) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s2) : "v16", "v17", "v18");
    return __s0;
}

__CCC_NEON_FN int8x16_t
vqtbx3q_s8(int8x16_t __s0, int8x16x3_t __s1, uint8x16_t __s2)
{
    int8x16_t __s1_0 = __s1.val[0];
    int8x16_t __s1_1 = __s1.val[1];
    int8x16_t __s1_2 = __s1.val[2];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\tmov v18.16b, %3.16b\n\ttbx %0.16b, { v16.16b, v17.16b, v18.16b }, %4.16b" : "+&w"(__s0) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s2) : "v16", "v17", "v18");
    return __s0;
}

__CCC_NEON_FN uint8x16_t
vqtbx3q_u8(uint8x16_t __s0, uint8x16x3_t __s1, uint8x16_t __s2)
{
    uint8x16_t __s1_0 = __s1.val[0];
    uint8x16_t __s1_1 = __s1.val[1];
    uint8x16_t __s1_2 = __s1.val[2];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\tmov v18.16b, %3.16b\n\ttbx %0.16b, { v16.16b, v17.16b, v18.16b }, %4.16b" : "+&w"(__s0) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s2) : "v16", "v17", "v18");
    return __s0;
}

__CCC_NEON_FN poly8x8_t
vqtbx4_p8(poly8x8_t __s0, poly8x16x4_t __s1, uint8x8_t __s2)
{
    poly8x16_t __s1_0 = __s1.val[0];
    poly8x16_t __s1_1 = __s1.val[1];
    poly8x16_t __s1_2 = __s1.val[2];
    poly8x16_t __s1_3 = __s1.val[3];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\tmov v18.16b, %3.16b\n\tmov v19.16b, %4.16b\n\ttbx %0.8b, { v16.16b, v17.16b, v18.16b, v19.16b }, %5.8b" : "+&w"(__s0) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "w"(__s2) : "v16", "v17", "v18", "v19");
    return __s0;
}

__CCC_NEON_FN int8x8_t
vqtbx4_s8(int8x8_t __s0, int8x16x4_t __s1, uint8x8_t __s2)
{
    int8x16_t __s1_0 = __s1.val[0];
    int8x16_t __s1_1 = __s1.val[1];
    int8x16_t __s1_2 = __s1.val[2];
    int8x16_t __s1_3 = __s1.val[3];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\tmov v18.16b, %3.16b\n\tmov v19.16b, %4.16b\n\ttbx %0.8b, { v16.16b, v17.16b, v18.16b, v19.16b }, %5.8b" : "+&w"(__s0) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "w"(__s2) : "v16", "v17", "v18", "v19");
    return __s0;
}

__CCC_NEON_FN uint8x8_t
vqtbx4_u8(uint8x8_t __s0, uint8x16x4_t __s1, uint8x8_t __s2)
{
    uint8x16_t __s1_0 = __s1.val[0];
    uint8x16_t __s1_1 = __s1.val[1];
    uint8x16_t __s1_2 = __s1.val[2];
    uint8x16_t __s1_3 = __s1.val[3];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\tmov v18.16b, %3.16b\n\tmov v19.16b, %4.16b\n\ttbx %0.8b, { v16.16b, v17.16b, v18.16b, v19.16b }, %5.8b" : "+&w"(__s0) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "w"(__s2) : "v16", "v17", "v18", "v19");
    return __s0;
}

__CCC_NEON_FN poly8x16_t
vqtbx4q_p8(poly8x16_t __s0, poly8x16x4_t __s1, uint8x16_t __s2)
{
    poly8x16_t __s1_0 = __s1.val[0];
    poly8x16_t __s1_1 = __s1.val[1];
    poly8x16_t __s1_2 = __s1.val[2];
    poly8x16_t __s1_3 = __s1.val[3];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\tmov v18.16b, %3.16b\n\tmov v19.16b, %4.16b\n\ttbx %0.16b, { v16.16b, v17.16b, v18.16b, v19.16b }, %5.16b" : "+&w"(__s0) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "w"(__s2) : "v16", "v17", "v18", "v19");
    return __s0;
}

__CCC_NEON_FN int8x16_t
vqtbx4q_s8(int8x16_t __s0, int8x16x4_t __s1, uint8x16_t __s2)
{
    int8x16_t __s1_0 = __s1.val[0];
    int8x16_t __s1_1 = __s1.val[1];
    int8x16_t __s1_2 = __s1.val[2];
    int8x16_t __s1_3 = __s1.val[3];
    __asm__("mov v16.16b, %1.16b\n\tmov v17.16b, %2.16b\n\tmov v18.16b, %3.16b\n\tmov v19.16b, %4.16b\n\ttbx %0.16b, { v16.16b, v17.16b, v18.16b, v19.16b }, %5.16b" : "+&w"(__s0) : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "w"(__s2) : "v16", "v17", "v18", "v19");
    return __s0;
}

__CCC_NEON_FN int8x16_t
vraddhn_high_s16(int8x8_t __s0, int16x8_t __s1, int16x8_t __s2)
{
    int8x16_t __ret;
    __asm__("fmov %d0, %d1\n\traddhn2 %0.16b, %2.8h, %3.8h" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vraddhn_high_s32(int16x4_t __s0, int32x4_t __s1, int32x4_t __s2)
{
    int16x8_t __ret;
    __asm__("fmov %d0, %d1\n\traddhn2 %0.8h, %2.4s, %3.4s" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vraddhn_high_s64(int32x2_t __s0, int64x2_t __s1, int64x2_t __s2)
{
    int32x4_t __ret;
    __asm__("fmov %d0, %d1\n\traddhn2 %0.4s, %2.2d, %3.2d" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vraddhn_high_u16(uint8x8_t __s0, uint16x8_t __s1, uint16x8_t __s2)
{
    uint8x16_t __ret;
    __asm__("fmov %d0, %d1\n\traddhn2 %0.16b, %2.8h, %3.8h" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vraddhn_high_u32(uint16x4_t __s0, uint32x4_t __s1, uint32x4_t __s2)
{
    uint16x8_t __ret;
    __asm__("fmov %d0, %d1\n\traddhn2 %0.8h, %2.4s, %3.4s" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vraddhn_high_u64(uint32x2_t __s0, uint64x2_t __s1, uint64x2_t __s2)
{
    uint32x4_t __ret;
    __asm__("fmov %d0, %d1\n\traddhn2 %0.4s, %2.2d, %3.2d" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vraddhn_s16(int16x8_t __s0, int16x8_t __s1)
{
    int8x8_t __ret;
    __asm__("raddhn %0.8b, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vraddhn_s32(int32x4_t __s0, int32x4_t __s1)
{
    int16x4_t __ret;
    __asm__("raddhn %0.4h, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vraddhn_s64(int64x2_t __s0, int64x2_t __s1)
{
    int32x2_t __ret;
    __asm__("raddhn %0.2s, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vraddhn_u16(uint16x8_t __s0, uint16x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("raddhn %0.8b, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vraddhn_u32(uint32x4_t __s0, uint32x4_t __s1)
{
    uint16x4_t __ret;
    __asm__("raddhn %0.4h, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vraddhn_u64(uint64x2_t __s0, uint64x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("raddhn %0.2s, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vrbit_p8(poly8x8_t __s0)
{
    poly8x8_t __ret;
    __asm__("rbit %0.8b, %1.8b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vrbit_s8(int8x8_t __s0)
{
    int8x8_t __ret;
    __asm__("rbit %0.8b, %1.8b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vrbit_u8(uint8x8_t __s0)
{
    uint8x8_t __ret;
    __asm__("rbit %0.8b, %1.8b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN poly8x16_t
vrbitq_p8(poly8x16_t __s0)
{
    poly8x16_t __ret;
    __asm__("rbit %0.16b, %1.16b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vrbitq_s8(int8x16_t __s0)
{
    int8x16_t __ret;
    __asm__("rbit %0.16b, %1.16b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x2_t
vrecpe_f32(float32x2_t __s0)
{
    float32x2_t __ret;
    __asm__("frecpe %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x1_t
vrecpe_f64(float64x1_t __s0)
{
    float64x1_t __ret;
    __asm__("frecpe %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vrecpe_u32(uint32x2_t __s0)
{
    uint32x2_t __ret;
    __asm__("urecpe %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64_t
vrecped_f64(float64_t __s0)
{
    float64_t __ret;
    __asm__("frecpe %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vrecpeq_f32(float32x4_t __s0)
{
    float32x4_t __ret;
    __asm__("frecpe %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vrecpeq_f64(float64x2_t __s0)
{
    float64x2_t __ret;
    __asm__("frecpe %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vrecpeq_u32(uint32x4_t __s0)
{
    uint32x4_t __ret;
    __asm__("urecpe %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32_t
vrecpes_f32(float32_t __s0)
{
    float32_t __ret;
    __asm__("frecpe %s0, %s1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x2_t
vrecps_f32(float32x2_t __s0, float32x2_t __s1)
{
    float32x2_t __ret;
    __asm__("frecps %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x1_t
vrecps_f64(float64x1_t __s0, float64x1_t __s1)
{
    float64x1_t __ret;
    __asm__("frecps %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64_t
vrecpsd_f64(float64_t __s0, float64_t __s1)
{
    float64_t __ret;
    __asm__("frecps %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vrecpsq_f32(float32x4_t __s0, float32x4_t __s1)
{
    float32x4_t __ret;
    __asm__("frecps %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vrecpsq_f64(float64x2_t __s0, float64x2_t __s1)
{
    float64x2_t __ret;
    __asm__("frecps %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32_t
vrecpss_f32(float32_t __s0, float32_t __s1)
{
    float32_t __ret;
    __asm__("frecps %s0, %s1, %s2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vrev16_p8(poly8x8_t __s0)
{
    poly8x8_t __ret;
    __asm__("rev16 %0.8b, %1.8b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN poly8x16_t
vrev16q_p8(poly8x16_t __s0)
{
    poly8x16_t __ret;
    __asm__("rev16 %0.16b, %1.16b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN poly16x4_t
vrev32_p16(poly16x4_t __s0)
{
    poly16x4_t __ret;
    __asm__("rev32 %0.4h, %1.4h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vrev32_p8(poly8x8_t __s0)
{
    poly8x8_t __ret;
    __asm__("rev32 %0.8b, %1.8b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vrev32_s8(int8x8_t __s0)
{
    int8x8_t __ret;
    __asm__("rev32 %0.8b, %1.8b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vrev32_u8(uint8x8_t __s0)
{
    uint8x8_t __ret;
    __asm__("rev32 %0.8b, %1.8b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN poly16x8_t
vrev32q_p16(poly16x8_t __s0)
{
    poly16x8_t __ret;
    __asm__("rev32 %0.8h, %1.8h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN poly8x16_t
vrev32q_p8(poly8x16_t __s0)
{
    poly8x16_t __ret;
    __asm__("rev32 %0.16b, %1.16b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vrev32q_s8(int8x16_t __s0)
{
    int8x16_t __ret;
    __asm__("rev32 %0.16b, %1.16b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vrev32q_u8(uint8x16_t __s0)
{
    uint8x16_t __ret;
    __asm__("rev32 %0.16b, %1.16b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x2_t
vrev64_f32(float32x2_t __s0)
{
    float32x2_t __ret;
    __asm__("rev64 %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN poly16x4_t
vrev64_p16(poly16x4_t __s0)
{
    poly16x4_t __ret;
    __asm__("rev64 %0.4h, %1.4h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vrev64_p8(poly8x8_t __s0)
{
    poly8x8_t __ret;
    __asm__("rev64 %0.8b, %1.8b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vrev64_s16(int16x4_t __s0)
{
    int16x4_t __ret;
    __asm__("rev64 %0.4h, %1.4h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vrev64_s8(int8x8_t __s0)
{
    int8x8_t __ret;
    __asm__("rev64 %0.8b, %1.8b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vrev64_u16(uint16x4_t __s0)
{
    uint16x4_t __ret;
    __asm__("rev64 %0.4h, %1.4h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vrev64_u8(uint8x8_t __s0)
{
    uint8x8_t __ret;
    __asm__("rev64 %0.8b, %1.8b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN poly16x8_t
vrev64q_p16(poly16x8_t __s0)
{
    poly16x8_t __ret;
    __asm__("rev64 %0.8h, %1.8h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN poly8x16_t
vrev64q_p8(poly8x16_t __s0)
{
    poly8x16_t __ret;
    __asm__("rev64 %0.16b, %1.16b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vrev64q_s16(int16x8_t __s0)
{
    int16x8_t __ret;
    __asm__("rev64 %0.8h, %1.8h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vrev64q_s8(int8x16_t __s0)
{
    int8x16_t __ret;
    __asm__("rev64 %0.16b, %1.16b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vrev64q_u16(uint16x8_t __s0)
{
    uint16x8_t __ret;
    __asm__("rev64 %0.8h, %1.8h" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vrev64q_u8(uint8x16_t __s0)
{
    uint8x16_t __ret;
    __asm__("rev64 %0.16b, %1.16b" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vrhadd_s16(int16x4_t __s0, int16x4_t __s1)
{
    int16x4_t __ret;
    __asm__("srhadd %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vrhadd_s32(int32x2_t __s0, int32x2_t __s1)
{
    int32x2_t __ret;
    __asm__("srhadd %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vrhadd_s8(int8x8_t __s0, int8x8_t __s1)
{
    int8x8_t __ret;
    __asm__("srhadd %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vrhadd_u16(uint16x4_t __s0, uint16x4_t __s1)
{
    uint16x4_t __ret;
    __asm__("urhadd %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vrhadd_u32(uint32x2_t __s0, uint32x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("urhadd %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vrhadd_u8(uint8x8_t __s0, uint8x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("urhadd %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vrhaddq_s16(int16x8_t __s0, int16x8_t __s1)
{
    int16x8_t __ret;
    __asm__("srhadd %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vrhaddq_s32(int32x4_t __s0, int32x4_t __s1)
{
    int32x4_t __ret;
    __asm__("srhadd %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vrhaddq_s8(int8x16_t __s0, int8x16_t __s1)
{
    int8x16_t __ret;
    __asm__("srhadd %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vrhaddq_u16(uint16x8_t __s0, uint16x8_t __s1)
{
    uint16x8_t __ret;
    __asm__("urhadd %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vrhaddq_u32(uint32x4_t __s0, uint32x4_t __s1)
{
    uint32x4_t __ret;
    __asm__("urhadd %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vrhaddq_u8(uint8x16_t __s0, uint8x16_t __s1)
{
    uint8x16_t __ret;
    __asm__("urhadd %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32x2_t
vrnd_f32(float32x2_t __s0)
{
    float32x2_t __ret;
    __asm__("frintz %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x1_t
vrnd_f64(float64x1_t __s0)
{
    float64x1_t __ret;
    __asm__("frintz %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x2_t
vrnda_f32(float32x2_t __s0)
{
    float32x2_t __ret;
    __asm__("frinta %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x1_t
vrnda_f64(float64x1_t __s0)
{
    float64x1_t __ret;
    __asm__("frinta %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vrndaq_f32(float32x4_t __s0)
{
    float32x4_t __ret;
    __asm__("frinta %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vrndaq_f64(float64x2_t __s0)
{
    float64x2_t __ret;
    __asm__("frinta %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x2_t
vrndi_f32(float32x2_t __s0)
{
    float32x2_t __ret;
    __asm__("frinti %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x1_t
vrndi_f64(float64x1_t __s0)
{
    float64x1_t __ret;
    __asm__("frinti %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vrndiq_f32(float32x4_t __s0)
{
    float32x4_t __ret;
    __asm__("frinti %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vrndiq_f64(float64x2_t __s0)
{
    float64x2_t __ret;
    __asm__("frinti %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x2_t
vrndm_f32(float32x2_t __s0)
{
    float32x2_t __ret;
    __asm__("frintm %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x1_t
vrndm_f64(float64x1_t __s0)
{
    float64x1_t __ret;
    __asm__("frintm %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vrndmq_f32(float32x4_t __s0)
{
    float32x4_t __ret;
    __asm__("frintm %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vrndmq_f64(float64x2_t __s0)
{
    float64x2_t __ret;
    __asm__("frintm %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x2_t
vrndn_f32(float32x2_t __s0)
{
    float32x2_t __ret;
    __asm__("frintn %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x1_t
vrndn_f64(float64x1_t __s0)
{
    float64x1_t __ret;
    __asm__("frintn %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vrndnq_f32(float32x4_t __s0)
{
    float32x4_t __ret;
    __asm__("frintn %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vrndnq_f64(float64x2_t __s0)
{
    float64x2_t __ret;
    __asm__("frintn %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x2_t
vrndp_f32(float32x2_t __s0)
{
    float32x2_t __ret;
    __asm__("frintp %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x1_t
vrndp_f64(float64x1_t __s0)
{
    float64x1_t __ret;
    __asm__("frintp %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vrndpq_f32(float32x4_t __s0)
{
    float32x4_t __ret;
    __asm__("frintp %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vrndpq_f64(float64x2_t __s0)
{
    float64x2_t __ret;
    __asm__("frintp %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vrndq_f32(float32x4_t __s0)
{
    float32x4_t __ret;
    __asm__("frintz %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vrndq_f64(float64x2_t __s0)
{
    float64x2_t __ret;
    __asm__("frintz %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x2_t
vrndx_f32(float32x2_t __s0)
{
    float32x2_t __ret;
    __asm__("frintx %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x1_t
vrndx_f64(float64x1_t __s0)
{
    float64x1_t __ret;
    __asm__("frintx %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vrndxq_f32(float32x4_t __s0)
{
    float32x4_t __ret;
    __asm__("frintx %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vrndxq_f64(float64x2_t __s0)
{
    float64x2_t __ret;
    __asm__("frintx %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vrshl_s16(int16x4_t __s0, int16x4_t __s1)
{
    int16x4_t __ret;
    __asm__("srshl %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vrshl_s32(int32x2_t __s0, int32x2_t __s1)
{
    int32x2_t __ret;
    __asm__("srshl %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x1_t
vrshl_s64(int64x1_t __s0, int64x1_t __s1)
{
    int64x1_t __ret;
    __asm__("srshl %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vrshl_s8(int8x8_t __s0, int8x8_t __s1)
{
    int8x8_t __ret;
    __asm__("srshl %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vrshl_u16(uint16x4_t __s0, int16x4_t __s1)
{
    uint16x4_t __ret;
    __asm__("urshl %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vrshl_u32(uint32x2_t __s0, int32x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("urshl %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vrshl_u64(uint64x1_t __s0, int64x1_t __s1)
{
    uint64x1_t __ret;
    __asm__("urshl %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vrshl_u8(uint8x8_t __s0, int8x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("urshl %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64_t
vrshld_s64(int64_t __s0, int64_t __s1)
{
    unsigned long long __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %d1, %3\n\tfmov %d2, %4\n\tsrshl %d1, %d1, %d2\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__s0), "r"(__s1));
    return (int64_t)__ret;
}

__CCC_NEON_FN uint64_t
vrshld_u64(uint64_t __s0, int64_t __s1)
{
    unsigned long long __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %d1, %3\n\tfmov %d2, %4\n\turshl %d1, %d1, %d2\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__s0), "r"(__s1));
    return (uint64_t)__ret;
}

__CCC_NEON_FN int16x8_t
vrshlq_s16(int16x8_t __s0, int16x8_t __s1)
{
    int16x8_t __ret;
    __asm__("srshl %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vrshlq_s32(int32x4_t __s0, int32x4_t __s1)
{
    int32x4_t __ret;
    __asm__("srshl %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vrshlq_s64(int64x2_t __s0, int64x2_t __s1)
{
    int64x2_t __ret;
    __asm__("srshl %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vrshlq_s8(int8x16_t __s0, int8x16_t __s1)
{
    int8x16_t __ret;
    __asm__("srshl %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vrshlq_u16(uint16x8_t __s0, int16x8_t __s1)
{
    uint16x8_t __ret;
    __asm__("urshl %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vrshlq_u32(uint32x4_t __s0, int32x4_t __s1)
{
    uint32x4_t __ret;
    __asm__("urshl %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vrshlq_u64(uint64x2_t __s0, int64x2_t __s1)
{
    uint64x2_t __ret;
    __asm__("urshl %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vrshlq_u8(uint8x16_t __s0, int8x16_t __s1)
{
    uint8x16_t __ret;
    __asm__("urshl %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

#define vrshr_n_s16(__p0, __p1) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int16x4_t __ret; \
    __asm__("srshr %0.4h, %1.4h, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vrshr_n_s32(__p0, __p1) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int32x2_t __ret; \
    __asm__("srshr %0.2s, %1.2s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vrshr_n_s64(__p0, __p1) __extension__ ({ \
    int64x1_t __s0 = (__p0); \
    int64x1_t __ret; \
    __asm__("srshr %d0, %d1, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vrshr_n_s8(__p0, __p1) __extension__ ({ \
    int8x8_t __s0 = (__p0); \
    int8x8_t __ret; \
    __asm__("srshr %0.8b, %1.8b, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vrshr_n_u16(__p0, __p1) __extension__ ({ \
    uint16x4_t __s0 = (__p0); \
    uint16x4_t __ret; \
    __asm__("urshr %0.4h, %1.4h, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vrshr_n_u32(__p0, __p1) __extension__ ({ \
    uint32x2_t __s0 = (__p0); \
    uint32x2_t __ret; \
    __asm__("urshr %0.2s, %1.2s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vrshr_n_u64(__p0, __p1) __extension__ ({ \
    uint64x1_t __s0 = (__p0); \
    uint64x1_t __ret; \
    __asm__("urshr %d0, %d1, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vrshr_n_u8(__p0, __p1) __extension__ ({ \
    uint8x8_t __s0 = (__p0); \
    uint8x8_t __ret; \
    __asm__("urshr %0.8b, %1.8b, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vrshrd_n_s64(__p0, __p1) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    unsigned long long __ret; \
    float64x2_t __t0; \
    __asm__("fmov %d1, %2\n\tsrshr %d1, %d1, #%c3\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (int64_t)__ret; \
})

#define vrshrd_n_u64(__p0, __p1) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    unsigned long long __ret; \
    float64x2_t __t0; \
    __asm__("fmov %d1, %2\n\turshr %d1, %d1, #%c3\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0) : "r"(__s0), "i"((__p1))); \
    (uint64_t)__ret; \
})

#define vrshrn_high_n_s16(__p0, __p1, __p2) __extension__ ({ \
    int8x8_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int8x16_t __ret; \
    __asm__("fmov %d0, %d1\n\trshrn2 %0.16b, %2.8h, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vrshrn_high_n_s32(__p0, __p1, __p2) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int16x8_t __ret; \
    __asm__("fmov %d0, %d1\n\trshrn2 %0.8h, %2.4s, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vrshrn_high_n_s64(__p0, __p1, __p2) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int64x2_t __s1 = (__p1); \
    int32x4_t __ret; \
    __asm__("fmov %d0, %d1\n\trshrn2 %0.4s, %2.2d, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vrshrn_high_n_u16(__p0, __p1, __p2) __extension__ ({ \
    uint8x8_t __s0 = (__p0); \
    uint16x8_t __s1 = (__p1); \
    uint8x16_t __ret; \
    __asm__("fmov %d0, %d1\n\trshrn2 %0.16b, %2.8h, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vrshrn_high_n_u32(__p0, __p1, __p2) __extension__ ({ \
    uint16x4_t __s0 = (__p0); \
    uint32x4_t __s1 = (__p1); \
    uint16x8_t __ret; \
    __asm__("fmov %d0, %d1\n\trshrn2 %0.8h, %2.4s, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vrshrn_high_n_u64(__p0, __p1, __p2) __extension__ ({ \
    uint32x2_t __s0 = (__p0); \
    uint64x2_t __s1 = (__p1); \
    uint32x4_t __ret; \
    __asm__("fmov %d0, %d1\n\trshrn2 %0.4s, %2.2d, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vrshrn_n_s16(__p0, __p1) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int8x8_t __ret; \
    __asm__("rshrn %0.8b, %1.8h, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vrshrn_n_s32(__p0, __p1) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int16x4_t __ret; \
    __asm__("rshrn %0.4h, %1.4s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vrshrn_n_s64(__p0, __p1) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int32x2_t __ret; \
    __asm__("rshrn %0.2s, %1.2d, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vrshrn_n_u16(__p0, __p1) __extension__ ({ \
    uint16x8_t __s0 = (__p0); \
    uint8x8_t __ret; \
    __asm__("rshrn %0.8b, %1.8h, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vrshrn_n_u32(__p0, __p1) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint16x4_t __ret; \
    __asm__("rshrn %0.4h, %1.4s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vrshrn_n_u64(__p0, __p1) __extension__ ({ \
    uint64x2_t __s0 = (__p0); \
    uint32x2_t __ret; \
    __asm__("rshrn %0.2s, %1.2d, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vrshrq_n_s16(__p0, __p1) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int16x8_t __ret; \
    __asm__("srshr %0.8h, %1.8h, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vrshrq_n_s32(__p0, __p1) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int32x4_t __ret; \
    __asm__("srshr %0.4s, %1.4s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vrshrq_n_s64(__p0, __p1) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int64x2_t __ret; \
    __asm__("srshr %0.2d, %1.2d, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vrshrq_n_s8(__p0, __p1) __extension__ ({ \
    int8x16_t __s0 = (__p0); \
    int8x16_t __ret; \
    __asm__("srshr %0.16b, %1.16b, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vrshrq_n_u16(__p0, __p1) __extension__ ({ \
    uint16x8_t __s0 = (__p0); \
    uint16x8_t __ret; \
    __asm__("urshr %0.8h, %1.8h, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vrshrq_n_u32(__p0, __p1) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint32x4_t __ret; \
    __asm__("urshr %0.4s, %1.4s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vrshrq_n_u64(__p0, __p1) __extension__ ({ \
    uint64x2_t __s0 = (__p0); \
    uint64x2_t __ret; \
    __asm__("urshr %0.2d, %1.2d, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vrshrq_n_u8(__p0, __p1) __extension__ ({ \
    uint8x16_t __s0 = (__p0); \
    uint8x16_t __ret; \
    __asm__("urshr %0.16b, %1.16b, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

__CCC_NEON_FN float32x2_t
vrsqrte_f32(float32x2_t __s0)
{
    float32x2_t __ret;
    __asm__("frsqrte %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x1_t
vrsqrte_f64(float64x1_t __s0)
{
    float64x1_t __ret;
    __asm__("frsqrte %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vrsqrte_u32(uint32x2_t __s0)
{
    uint32x2_t __ret;
    __asm__("ursqrte %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64_t
vrsqrted_f64(float64_t __s0)
{
    float64_t __ret;
    __asm__("frsqrte %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vrsqrteq_f32(float32x4_t __s0)
{
    float32x4_t __ret;
    __asm__("frsqrte %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vrsqrteq_f64(float64x2_t __s0)
{
    float64x2_t __ret;
    __asm__("frsqrte %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vrsqrteq_u32(uint32x4_t __s0)
{
    uint32x4_t __ret;
    __asm__("ursqrte %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32_t
vrsqrtes_f32(float32_t __s0)
{
    float32_t __ret;
    __asm__("frsqrte %s0, %s1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x2_t
vrsqrts_f32(float32x2_t __s0, float32x2_t __s1)
{
    float32x2_t __ret;
    __asm__("frsqrts %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x1_t
vrsqrts_f64(float64x1_t __s0, float64x1_t __s1)
{
    float64x1_t __ret;
    __asm__("frsqrts %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64_t
vrsqrtsd_f64(float64_t __s0, float64_t __s1)
{
    float64_t __ret;
    __asm__("frsqrts %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vrsqrtsq_f32(float32x4_t __s0, float32x4_t __s1)
{
    float32x4_t __ret;
    __asm__("frsqrts %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vrsqrtsq_f64(float64x2_t __s0, float64x2_t __s1)
{
    float64x2_t __ret;
    __asm__("frsqrts %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32_t
vrsqrtss_f32(float32_t __s0, float32_t __s1)
{
    float32_t __ret;
    __asm__("frsqrts %s0, %s1, %s2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

#define vrsra_n_s16(__p0, __p1, __p2) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    __asm__("srsra %0.4h, %1.4h, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vrsra_n_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    __asm__("srsra %0.2s, %1.2s, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vrsra_n_s64(__p0, __p1, __p2) __extension__ ({ \
    int64x1_t __s0 = (__p0); \
    int64x1_t __s1 = (__p1); \
    __asm__("srsra %d0, %d1, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vrsra_n_s8(__p0, __p1, __p2) __extension__ ({ \
    int8x8_t __s0 = (__p0); \
    int8x8_t __s1 = (__p1); \
    __asm__("srsra %0.8b, %1.8b, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vrsra_n_u16(__p0, __p1, __p2) __extension__ ({ \
    uint16x4_t __s0 = (__p0); \
    uint16x4_t __s1 = (__p1); \
    __asm__("ursra %0.4h, %1.4h, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vrsra_n_u32(__p0, __p1, __p2) __extension__ ({ \
    uint32x2_t __s0 = (__p0); \
    uint32x2_t __s1 = (__p1); \
    __asm__("ursra %0.2s, %1.2s, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vrsra_n_u64(__p0, __p1, __p2) __extension__ ({ \
    uint64x1_t __s0 = (__p0); \
    uint64x1_t __s1 = (__p1); \
    __asm__("ursra %d0, %d1, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vrsra_n_u8(__p0, __p1, __p2) __extension__ ({ \
    uint8x8_t __s0 = (__p0); \
    uint8x8_t __s1 = (__p1); \
    __asm__("ursra %0.8b, %1.8b, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vrsrad_n_s64(__p0, __p1, __p2) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    unsigned long long __s1 = (__p1); \
    unsigned long long __ret; \
    float64x2_t __t0; \
    unsigned long long __t1; \
    __asm__("fmov %d1, %4\n\tsrshr %d1, %d1, #%c5\n\tfmov %2, %d1\n\tadd %0, %2, %3" : "=&r"(__ret), "=&w"(__t0), "=&r"(__t1) : "r"(__s0), "r"(__s1), "i"((__p2))); \
    (int64_t)__ret; \
})

#define vrsrad_n_u64(__p0, __p1, __p2) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    unsigned long long __s1 = (__p1); \
    unsigned long long __ret; \
    float64x2_t __t0; \
    unsigned long long __t1; \
    __asm__("fmov %d1, %4\n\turshr %d1, %d1, #%c5\n\tfmov %2, %d1\n\tadd %0, %2, %3" : "=&r"(__ret), "=&w"(__t0), "=&r"(__t1) : "r"(__s0), "r"(__s1), "i"((__p2))); \
    (uint64_t)__ret; \
})

#define vrsraq_n_s16(__p0, __p1, __p2) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    __asm__("srsra %0.8h, %1.8h, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vrsraq_n_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    __asm__("srsra %0.4s, %1.4s, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vrsraq_n_s64(__p0, __p1, __p2) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int64x2_t __s1 = (__p1); \
    __asm__("srsra %0.2d, %1.2d, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vrsraq_n_s8(__p0, __p1, __p2) __extension__ ({ \
    int8x16_t __s0 = (__p0); \
    int8x16_t __s1 = (__p1); \
    __asm__("srsra %0.16b, %1.16b, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vrsraq_n_u16(__p0, __p1, __p2) __extension__ ({ \
    uint16x8_t __s0 = (__p0); \
    uint16x8_t __s1 = (__p1); \
    __asm__("ursra %0.8h, %1.8h, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vrsraq_n_u32(__p0, __p1, __p2) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint32x4_t __s1 = (__p1); \
    __asm__("ursra %0.4s, %1.4s, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vrsraq_n_u64(__p0, __p1, __p2) __extension__ ({ \
    uint64x2_t __s0 = (__p0); \
    uint64x2_t __s1 = (__p1); \
    __asm__("ursra %0.2d, %1.2d, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vrsraq_n_u8(__p0, __p1, __p2) __extension__ ({ \
    uint8x16_t __s0 = (__p0); \
    uint8x16_t __s1 = (__p1); \
    __asm__("ursra %0.16b, %1.16b, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

__CCC_NEON_FN int8x16_t
vrsubhn_high_s16(int8x8_t __s0, int16x8_t __s1, int16x8_t __s2)
{
    int8x16_t __ret;
    __asm__("fmov %d0, %d1\n\trsubhn2 %0.16b, %2.8h, %3.8h" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vrsubhn_high_s32(int16x4_t __s0, int32x4_t __s1, int32x4_t __s2)
{
    int16x8_t __ret;
    __asm__("fmov %d0, %d1\n\trsubhn2 %0.8h, %2.4s, %3.4s" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vrsubhn_high_s64(int32x2_t __s0, int64x2_t __s1, int64x2_t __s2)
{
    int32x4_t __ret;
    __asm__("fmov %d0, %d1\n\trsubhn2 %0.4s, %2.2d, %3.2d" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vrsubhn_high_u16(uint8x8_t __s0, uint16x8_t __s1, uint16x8_t __s2)
{
    uint8x16_t __ret;
    __asm__("fmov %d0, %d1\n\trsubhn2 %0.16b, %2.8h, %3.8h" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vrsubhn_high_u32(uint16x4_t __s0, uint32x4_t __s1, uint32x4_t __s2)
{
    uint16x8_t __ret;
    __asm__("fmov %d0, %d1\n\trsubhn2 %0.8h, %2.4s, %3.4s" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vrsubhn_high_u64(uint32x2_t __s0, uint64x2_t __s1, uint64x2_t __s2)
{
    uint32x4_t __ret;
    __asm__("fmov %d0, %d1\n\trsubhn2 %0.4s, %2.2d, %3.2d" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vrsubhn_s16(int16x8_t __s0, int16x8_t __s1)
{
    int8x8_t __ret;
    __asm__("rsubhn %0.8b, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vrsubhn_s32(int32x4_t __s0, int32x4_t __s1)
{
    int16x4_t __ret;
    __asm__("rsubhn %0.4h, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vrsubhn_s64(int64x2_t __s0, int64x2_t __s1)
{
    int32x2_t __ret;
    __asm__("rsubhn %0.2s, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vrsubhn_u16(uint16x8_t __s0, uint16x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("rsubhn %0.8b, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vrsubhn_u32(uint32x4_t __s0, uint32x4_t __s1)
{
    uint16x4_t __ret;
    __asm__("rsubhn %0.4h, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vrsubhn_u64(uint64x2_t __s0, uint64x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("rsubhn %0.2s, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vshl_s16(int16x4_t __s0, int16x4_t __s1)
{
    int16x4_t __ret;
    __asm__("sshl %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vshl_s32(int32x2_t __s0, int32x2_t __s1)
{
    int32x2_t __ret;
    __asm__("sshl %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x1_t
vshl_s64(int64x1_t __s0, int64x1_t __s1)
{
    int64x1_t __ret;
    __asm__("sshl %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vshl_s8(int8x8_t __s0, int8x8_t __s1)
{
    int8x8_t __ret;
    __asm__("sshl %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vshl_u16(uint16x4_t __s0, int16x4_t __s1)
{
    uint16x4_t __ret;
    __asm__("ushl %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vshl_u32(uint32x2_t __s0, int32x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("ushl %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x1_t
vshl_u64(uint64x1_t __s0, int64x1_t __s1)
{
    uint64x1_t __ret;
    __asm__("ushl %d0, %d1, %d2" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vshl_u8(uint8x8_t __s0, int8x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("ushl %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

#define vshld_n_s64(__p0, __p1) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    unsigned long long __ret; \
    __asm__("lsl %0, %1, #%c2" : "=r"(__ret) : "r"(__s0), "i"((__p1))); \
    (int64_t)__ret; \
})

#define vshld_n_u64(__p0, __p1) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    unsigned long long __ret; \
    __asm__("lsl %0, %1, #%c2" : "=r"(__ret) : "r"(__s0), "i"((__p1))); \
    (uint64_t)__ret; \
})

__CCC_NEON_FN int64_t
vshld_s64(int64_t __s0, int64_t __s1)
{
    unsigned long long __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %d1, %3\n\tfmov %d2, %4\n\tsshl %d1, %d1, %d2\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__s0), "r"(__s1));
    return (int64_t)__ret;
}

__CCC_NEON_FN uint64_t
vshld_u64(uint64_t __s0, int64_t __s1)
{
    unsigned long long __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %d1, %3\n\tfmov %d2, %4\n\tushl %d1, %d1, %d2\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__s0), "r"(__s1));
    return (uint64_t)__ret;
}

#define vshll_high_n_s16(__p0, __p1) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int32x4_t __ret; \
    if ((__p1) == 16) \
        __asm__("shll2 %0.4s, %1.8h, #16" : "=w"(__ret) : "w"(__s0)); \
    else \
        __asm__("sshll2 %0.4s, %1.8h, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1) == 16 ? 0 : (__p1))); \
    __ret; \
})

#define vshll_high_n_s32(__p0, __p1) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int64x2_t __ret; \
    if ((__p1) == 32) \
        __asm__("shll2 %0.2d, %1.4s, #32" : "=w"(__ret) : "w"(__s0)); \
    else \
        __asm__("sshll2 %0.2d, %1.4s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1) == 32 ? 0 : (__p1))); \
    __ret; \
})

#define vshll_high_n_s8(__p0, __p1) __extension__ ({ \
    int8x16_t __s0 = (__p0); \
    int16x8_t __ret; \
    if ((__p1) == 8) \
        __asm__("shll2 %0.8h, %1.16b, #8" : "=w"(__ret) : "w"(__s0)); \
    else \
        __asm__("sshll2 %0.8h, %1.16b, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1) == 8 ? 0 : (__p1))); \
    __ret; \
})

#define vshll_high_n_u16(__p0, __p1) __extension__ ({ \
    uint16x8_t __s0 = (__p0); \
    uint32x4_t __ret; \
    if ((__p1) == 16) \
        __asm__("shll2 %0.4s, %1.8h, #16" : "=w"(__ret) : "w"(__s0)); \
    else \
        __asm__("ushll2 %0.4s, %1.8h, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1) == 16 ? 0 : (__p1))); \
    __ret; \
})

#define vshll_high_n_u32(__p0, __p1) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint64x2_t __ret; \
    if ((__p1) == 32) \
        __asm__("shll2 %0.2d, %1.4s, #32" : "=w"(__ret) : "w"(__s0)); \
    else \
        __asm__("ushll2 %0.2d, %1.4s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1) == 32 ? 0 : (__p1))); \
    __ret; \
})

#define vshll_high_n_u8(__p0, __p1) __extension__ ({ \
    uint8x16_t __s0 = (__p0); \
    uint16x8_t __ret; \
    if ((__p1) == 8) \
        __asm__("shll2 %0.8h, %1.16b, #8" : "=w"(__ret) : "w"(__s0)); \
    else \
        __asm__("ushll2 %0.8h, %1.16b, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1) == 8 ? 0 : (__p1))); \
    __ret; \
})

#define vshll_n_s16(__p0, __p1) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int32x4_t __ret; \
    if ((__p1) == 16) \
        __asm__("shll %0.4s, %1.4h, #16" : "=w"(__ret) : "w"(__s0)); \
    else \
        __asm__("sshll %0.4s, %1.4h, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1) == 16 ? 0 : (__p1))); \
    __ret; \
})

#define vshll_n_s32(__p0, __p1) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int64x2_t __ret; \
    if ((__p1) == 32) \
        __asm__("shll %0.2d, %1.2s, #32" : "=w"(__ret) : "w"(__s0)); \
    else \
        __asm__("sshll %0.2d, %1.2s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1) == 32 ? 0 : (__p1))); \
    __ret; \
})

#define vshll_n_s8(__p0, __p1) __extension__ ({ \
    int8x8_t __s0 = (__p0); \
    int16x8_t __ret; \
    if ((__p1) == 8) \
        __asm__("shll %0.8h, %1.8b, #8" : "=w"(__ret) : "w"(__s0)); \
    else \
        __asm__("sshll %0.8h, %1.8b, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1) == 8 ? 0 : (__p1))); \
    __ret; \
})

#define vshll_n_u16(__p0, __p1) __extension__ ({ \
    uint16x4_t __s0 = (__p0); \
    uint32x4_t __ret; \
    if ((__p1) == 16) \
        __asm__("shll %0.4s, %1.4h, #16" : "=w"(__ret) : "w"(__s0)); \
    else \
        __asm__("ushll %0.4s, %1.4h, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1) == 16 ? 0 : (__p1))); \
    __ret; \
})

#define vshll_n_u32(__p0, __p1) __extension__ ({ \
    uint32x2_t __s0 = (__p0); \
    uint64x2_t __ret; \
    if ((__p1) == 32) \
        __asm__("shll %0.2d, %1.2s, #32" : "=w"(__ret) : "w"(__s0)); \
    else \
        __asm__("ushll %0.2d, %1.2s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1) == 32 ? 0 : (__p1))); \
    __ret; \
})

#define vshll_n_u8(__p0, __p1) __extension__ ({ \
    uint8x8_t __s0 = (__p0); \
    uint16x8_t __ret; \
    if ((__p1) == 8) \
        __asm__("shll %0.8h, %1.8b, #8" : "=w"(__ret) : "w"(__s0)); \
    else \
        __asm__("ushll %0.8h, %1.8b, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1) == 8 ? 0 : (__p1))); \
    __ret; \
})

__CCC_NEON_FN int16x8_t
vshlq_s16(int16x8_t __s0, int16x8_t __s1)
{
    int16x8_t __ret;
    __asm__("sshl %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vshlq_s32(int32x4_t __s0, int32x4_t __s1)
{
    int32x4_t __ret;
    __asm__("sshl %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vshlq_s64(int64x2_t __s0, int64x2_t __s1)
{
    int64x2_t __ret;
    __asm__("sshl %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vshlq_s8(int8x16_t __s0, int8x16_t __s1)
{
    int8x16_t __ret;
    __asm__("sshl %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vshlq_u16(uint16x8_t __s0, int16x8_t __s1)
{
    uint16x8_t __ret;
    __asm__("ushl %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vshlq_u32(uint32x4_t __s0, int32x4_t __s1)
{
    uint32x4_t __ret;
    __asm__("ushl %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vshlq_u64(uint64x2_t __s0, int64x2_t __s1)
{
    uint64x2_t __ret;
    __asm__("ushl %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vshlq_u8(uint8x16_t __s0, int8x16_t __s1)
{
    uint8x16_t __ret;
    __asm__("ushl %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

#define vshrd_n_s64(__p0, __p1) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    unsigned long long __ret; \
    __asm__("asr %0, %1, #%c2" : "=r"(__ret) : "r"(__s0), "i"((__p1) == 64 ? 63 : (__p1))); \
    (int64_t)__ret; \
})

#define vshrd_n_u64(__p0, __p1) __extension__ ({ \
    uint64_t __s0 = (__p0); \
    (uint64_t)((__p1) == 64 ? 0 : __s0 >> ((__p1) & 63)); \
})

#define vshrn_high_n_s16(__p0, __p1, __p2) __extension__ ({ \
    int8x8_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    int8x16_t __ret; \
    __asm__("fmov %d0, %d1\n\tshrn2 %0.16b, %2.8h, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vshrn_high_n_s32(__p0, __p1, __p2) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    int16x8_t __ret; \
    __asm__("fmov %d0, %d1\n\tshrn2 %0.8h, %2.4s, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vshrn_high_n_s64(__p0, __p1, __p2) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int64x2_t __s1 = (__p1); \
    int32x4_t __ret; \
    __asm__("fmov %d0, %d1\n\tshrn2 %0.4s, %2.2d, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vshrn_high_n_u16(__p0, __p1, __p2) __extension__ ({ \
    uint8x8_t __s0 = (__p0); \
    uint16x8_t __s1 = (__p1); \
    uint8x16_t __ret; \
    __asm__("fmov %d0, %d1\n\tshrn2 %0.16b, %2.8h, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vshrn_high_n_u32(__p0, __p1, __p2) __extension__ ({ \
    uint16x4_t __s0 = (__p0); \
    uint32x4_t __s1 = (__p1); \
    uint16x8_t __ret; \
    __asm__("fmov %d0, %d1\n\tshrn2 %0.8h, %2.4s, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vshrn_high_n_u64(__p0, __p1, __p2) __extension__ ({ \
    uint32x2_t __s0 = (__p0); \
    uint64x2_t __s1 = (__p1); \
    uint32x4_t __ret; \
    __asm__("fmov %d0, %d1\n\tshrn2 %0.4s, %2.2d, #%c3" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "i"((__p2))); \
    __ret; \
})

#define vshrn_n_s16(__p0, __p1) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int8x8_t __ret; \
    __asm__("shrn %0.8b, %1.8h, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vshrn_n_s32(__p0, __p1) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int16x4_t __ret; \
    __asm__("shrn %0.4h, %1.4s, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vshrn_n_s64(__p0, __p1) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int32x2_t __ret; \
    __asm__("shrn %0.2s, %1.2d, #%c2" : "=w"(__ret) : "w"(__s0), "i"((__p1))); \
    __ret; \
})

#define vsli_n_p16(__p0, __p1, __p2) __extension__ ({ \
    poly16x4_t __s0 = (__p0); \
    poly16x4_t __s1 = (__p1); \
    __asm__("sli %0.4h, %1.4h, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vsli_n_p8(__p0, __p1, __p2) __extension__ ({ \
    poly8x8_t __s0 = (__p0); \
    poly8x8_t __s1 = (__p1); \
    __asm__("sli %0.8b, %1.8b, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vslid_n_s64(__p0, __p1, __p2) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    unsigned long long __s1 = (__p1); \
    unsigned long long __ret; \
    float64x2_t __t0; \
    float64x2_t __t1; \
    __asm__("fmov %d1, %3\n\tfmov %d2, %4\n\tsli %d1, %d2, #%c5\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__s0), "r"(__s1), "i"((__p2))); \
    (int64_t)__ret; \
})

#define vslid_n_u64(__p0, __p1, __p2) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    unsigned long long __s1 = (__p1); \
    unsigned long long __ret; \
    float64x2_t __t0; \
    float64x2_t __t1; \
    __asm__("fmov %d1, %3\n\tfmov %d2, %4\n\tsli %d1, %d2, #%c5\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__s0), "r"(__s1), "i"((__p2))); \
    (uint64_t)__ret; \
})

#define vsliq_n_p16(__p0, __p1, __p2) __extension__ ({ \
    poly16x8_t __s0 = (__p0); \
    poly16x8_t __s1 = (__p1); \
    __asm__("sli %0.8h, %1.8h, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vsliq_n_p8(__p0, __p1, __p2) __extension__ ({ \
    poly8x16_t __s0 = (__p0); \
    poly8x16_t __s1 = (__p1); \
    __asm__("sli %0.16b, %1.16b, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

__CCC_NEON_FN uint16x4_t
vsqadd_u16(uint16x4_t __s0, int16x4_t __s1)
{
    __asm__("usqadd %0.4h, %1.4h" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN uint32x2_t
vsqadd_u32(uint32x2_t __s0, int32x2_t __s1)
{
    __asm__("usqadd %0.2s, %1.2s" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN uint64x1_t
vsqadd_u64(uint64x1_t __s0, int64x1_t __s1)
{
    __asm__("usqadd %d0, %d1" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN uint8x8_t
vsqadd_u8(uint8x8_t __s0, int8x8_t __s1)
{
    __asm__("usqadd %0.8b, %1.8b" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN uint8_t
vsqaddb_u8(uint8_t __s0, int8_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tusqadd %b1, %b2\n\tumov %w0, %1.b[0]" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (uint8_t)__ret;
}

__CCC_NEON_FN uint64_t
vsqaddd_u64(uint64_t __s0, int64_t __s1)
{
    unsigned long long __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %d1, %3\n\tfmov %d2, %4\n\tusqadd %d1, %d2\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__s0), "r"(__s1));
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint16_t
vsqaddh_u16(uint16_t __s0, int16_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tusqadd %h1, %h2\n\tumov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (uint16_t)__ret;
}

__CCC_NEON_FN uint16x8_t
vsqaddq_u16(uint16x8_t __s0, int16x8_t __s1)
{
    __asm__("usqadd %0.8h, %1.8h" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN uint32x4_t
vsqaddq_u32(uint32x4_t __s0, int32x4_t __s1)
{
    __asm__("usqadd %0.4s, %1.4s" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN uint64x2_t
vsqaddq_u64(uint64x2_t __s0, int64x2_t __s1)
{
    __asm__("usqadd %0.2d, %1.2d" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN uint8x16_t
vsqaddq_u8(uint8x16_t __s0, int8x16_t __s1)
{
    __asm__("usqadd %0.16b, %1.16b" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN uint32_t
vsqadds_u32(uint32_t __s0, int32_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tusqadd %s1, %s2\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (uint32_t)__ret;
}

__CCC_NEON_FN float32x2_t
vsqrt_f32(float32x2_t __s0)
{
    float32x2_t __ret;
    __asm__("fsqrt %0.2s, %1.2s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x1_t
vsqrt_f64(float64x1_t __s0)
{
    float64x1_t __ret;
    __asm__("fsqrt %d0, %d1" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vsqrtq_f32(float32x4_t __s0)
{
    float32x4_t __ret;
    __asm__("fsqrt %0.4s, %1.4s" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vsqrtq_f64(float64x2_t __s0)
{
    float64x2_t __ret;
    __asm__("fsqrt %0.2d, %1.2d" : "=w"(__ret) : "w"(__s0));
    return __ret;
}

#define vsra_n_s16(__p0, __p1, __p2) __extension__ ({ \
    int16x4_t __s0 = (__p0); \
    int16x4_t __s1 = (__p1); \
    __asm__("ssra %0.4h, %1.4h, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2) == 16 ? 15 : (__p2))); \
    __s0; \
})

#define vsra_n_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x2_t __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    __asm__("ssra %0.2s, %1.2s, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2) == 32 ? 31 : (__p2))); \
    __s0; \
})

#define vsra_n_s64(__p0, __p1, __p2) __extension__ ({ \
    int64x1_t __s0 = (__p0); \
    int64x1_t __s1 = (__p1); \
    __asm__("ssra %d0, %d1, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2) == 64 ? 63 : (__p2))); \
    __s0; \
})

#define vsra_n_s8(__p0, __p1, __p2) __extension__ ({ \
    int8x8_t __s0 = (__p0); \
    int8x8_t __s1 = (__p1); \
    __asm__("ssra %0.8b, %1.8b, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2) == 8 ? 7 : (__p2))); \
    __s0; \
})

#define vsra_n_u16(__p0, __p1, __p2) __extension__ ({ \
    uint16x4_t __s0 = (__p0); \
    uint16x4_t __s1 = (__p1); \
    __asm__("usra %0.4h, %1.4h, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vsra_n_u32(__p0, __p1, __p2) __extension__ ({ \
    uint32x2_t __s0 = (__p0); \
    uint32x2_t __s1 = (__p1); \
    __asm__("usra %0.2s, %1.2s, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vsra_n_u64(__p0, __p1, __p2) __extension__ ({ \
    uint64x1_t __s0 = (__p0); \
    uint64x1_t __s1 = (__p1); \
    __asm__("usra %d0, %d1, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vsra_n_u8(__p0, __p1, __p2) __extension__ ({ \
    uint8x8_t __s0 = (__p0); \
    uint8x8_t __s1 = (__p1); \
    __asm__("usra %0.8b, %1.8b, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vsrad_n_s64(__p0, __p1, __p2) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    unsigned long long __s1 = (__p1); \
    unsigned long long __ret; \
    __asm__("add %0, %1, %2, asr #%c3" : "=r"(__ret) : "r"(__s0), "r"(__s1), "i"((__p2) == 64 ? 63 : (__p2))); \
    (int64_t)__ret; \
})

#define vsrad_n_u64(__p0, __p1, __p2) __extension__ ({ \
    uint64_t __s0 = (__p0); \
    uint64_t __s1 = (__p1); \
    (uint64_t)(__s0 + ((__p2) == 64 ? 0 : __s1 >> ((__p2) & 63))); \
})

#define vsraq_n_s16(__p0, __p1, __p2) __extension__ ({ \
    int16x8_t __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    __asm__("ssra %0.8h, %1.8h, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2) == 16 ? 15 : (__p2))); \
    __s0; \
})

#define vsraq_n_s32(__p0, __p1, __p2) __extension__ ({ \
    int32x4_t __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    __asm__("ssra %0.4s, %1.4s, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2) == 32 ? 31 : (__p2))); \
    __s0; \
})

#define vsraq_n_s64(__p0, __p1, __p2) __extension__ ({ \
    int64x2_t __s0 = (__p0); \
    int64x2_t __s1 = (__p1); \
    __asm__("ssra %0.2d, %1.2d, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2) == 64 ? 63 : (__p2))); \
    __s0; \
})

#define vsraq_n_s8(__p0, __p1, __p2) __extension__ ({ \
    int8x16_t __s0 = (__p0); \
    int8x16_t __s1 = (__p1); \
    __asm__("ssra %0.16b, %1.16b, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2) == 8 ? 7 : (__p2))); \
    __s0; \
})

#define vsraq_n_u16(__p0, __p1, __p2) __extension__ ({ \
    uint16x8_t __s0 = (__p0); \
    uint16x8_t __s1 = (__p1); \
    __asm__("usra %0.8h, %1.8h, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vsraq_n_u32(__p0, __p1, __p2) __extension__ ({ \
    uint32x4_t __s0 = (__p0); \
    uint32x4_t __s1 = (__p1); \
    __asm__("usra %0.4s, %1.4s, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vsraq_n_u64(__p0, __p1, __p2) __extension__ ({ \
    uint64x2_t __s0 = (__p0); \
    uint64x2_t __s1 = (__p1); \
    __asm__("usra %0.2d, %1.2d, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vsraq_n_u8(__p0, __p1, __p2) __extension__ ({ \
    uint8x16_t __s0 = (__p0); \
    uint8x16_t __s1 = (__p1); \
    __asm__("usra %0.16b, %1.16b, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vsri_n_p16(__p0, __p1, __p2) __extension__ ({ \
    poly16x4_t __s0 = (__p0); \
    poly16x4_t __s1 = (__p1); \
    __asm__("sri %0.4h, %1.4h, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vsri_n_p8(__p0, __p1, __p2) __extension__ ({ \
    poly8x8_t __s0 = (__p0); \
    poly8x8_t __s1 = (__p1); \
    __asm__("sri %0.8b, %1.8b, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vsrid_n_s64(__p0, __p1, __p2) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    unsigned long long __s1 = (__p1); \
    unsigned long long __ret; \
    float64x2_t __t0; \
    float64x2_t __t1; \
    __asm__("fmov %d1, %3\n\tfmov %d2, %4\n\tsri %d1, %d2, #%c5\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__s0), "r"(__s1), "i"((__p2))); \
    (int64_t)__ret; \
})

#define vsrid_n_u64(__p0, __p1, __p2) __extension__ ({ \
    unsigned long long __s0 = (__p0); \
    unsigned long long __s1 = (__p1); \
    unsigned long long __ret; \
    float64x2_t __t0; \
    float64x2_t __t1; \
    __asm__("fmov %d1, %3\n\tfmov %d2, %4\n\tsri %d1, %d2, #%c5\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__s0), "r"(__s1), "i"((__p2))); \
    (uint64_t)__ret; \
})

#define vsriq_n_p16(__p0, __p1, __p2) __extension__ ({ \
    poly16x8_t __s0 = (__p0); \
    poly16x8_t __s1 = (__p1); \
    __asm__("sri %0.8h, %1.8h, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vsriq_n_p8(__p0, __p1, __p2) __extension__ ({ \
    poly8x16_t __s0 = (__p0); \
    poly8x16_t __s1 = (__p1); \
    __asm__("sri %0.16b, %1.16b, #%c2" : "+w"(__s0) : "w"(__s1), "i"((__p2))); \
    __s0; \
})

#define vst1_lane_f32(__p0, __p1, __p2) __extension__ ({ \
    float32_t * __s0 = (__p0); \
    float32x2_t __s1 = (__p1); \
    __asm__ __volatile__("st1 { %0.s }[%c2], [%1]" :  : "w"(__s1), "r"(__s0), "i"((__p2)) : "memory"); \
})

#define vst1_lane_f64(__p0, __p1, __p2) __extension__ ({ \
    float64_t * __s0 = (__p0); \
    float64x1_t __s1 = (__p1); \
    __asm__ __volatile__("str %d0, [%1]" :  : "w"(__s1), "r"(__s0) : "memory"); \
})

#define vst1_lane_p16(__p0, __p1, __p2) __extension__ ({ \
    poly16_t * __s0 = (__p0); \
    poly16x4_t __s1 = (__p1); \
    __asm__ __volatile__("st1 { %0.h }[%c2], [%1]" :  : "w"(__s1), "r"(__s0), "i"((__p2)) : "memory"); \
})

#define vst1_lane_p64(__p0, __p1, __p2) __extension__ ({ \
    poly64_t * __s0 = (__p0); \
    poly64x1_t __s1 = (__p1); \
    __asm__ __volatile__("str %d0, [%1]" :  : "w"(__s1), "r"(__s0) : "memory"); \
})

#define vst1_lane_p8(__p0, __p1, __p2) __extension__ ({ \
    poly8_t * __s0 = (__p0); \
    poly8x8_t __s1 = (__p1); \
    __asm__ __volatile__("st1 { %0.b }[%c2], [%1]" :  : "w"(__s1), "r"(__s0), "i"((__p2)) : "memory"); \
})

#define vst1_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    int32_t * __s0 = (__p0); \
    int32x2_t __s1 = (__p1); \
    __asm__ __volatile__("st1 { %0.s }[%c2], [%1]" :  : "w"(__s1), "r"(__s0), "i"((__p2)) : "memory"); \
})

#define vst1_lane_s64(__p0, __p1, __p2) __extension__ ({ \
    int64_t * __s0 = (__p0); \
    int64x1_t __s1 = (__p1); \
    __asm__ __volatile__("str %d0, [%1]" :  : "w"(__s1), "r"(__s0) : "memory"); \
})

#define vst1_lane_s8(__p0, __p1, __p2) __extension__ ({ \
    int8_t * __s0 = (__p0); \
    int8x8_t __s1 = (__p1); \
    __asm__ __volatile__("st1 { %0.b }[%c2], [%1]" :  : "w"(__s1), "r"(__s0), "i"((__p2)) : "memory"); \
})

#define vst1_lane_u16(__p0, __p1, __p2) __extension__ ({ \
    uint16_t * __s0 = (__p0); \
    uint16x4_t __s1 = (__p1); \
    __asm__ __volatile__("st1 { %0.h }[%c2], [%1]" :  : "w"(__s1), "r"(__s0), "i"((__p2)) : "memory"); \
})

#define vst1_lane_u64(__p0, __p1, __p2) __extension__ ({ \
    uint64_t * __s0 = (__p0); \
    uint64x1_t __s1 = (__p1); \
    __asm__ __volatile__("str %d0, [%1]" :  : "w"(__s1), "r"(__s0) : "memory"); \
})

#define vst1_lane_u8(__p0, __p1, __p2) __extension__ ({ \
    uint8_t * __s0 = (__p0); \
    uint8x8_t __s1 = (__p1); \
    __asm__ __volatile__("st1 { %0.b }[%c2], [%1]" :  : "w"(__s1), "r"(__s0), "i"((__p2)) : "memory"); \
})

#define vst1q_lane_f32(__p0, __p1, __p2) __extension__ ({ \
    float32_t * __s0 = (__p0); \
    float32x4_t __s1 = (__p1); \
    __asm__ __volatile__("st1 { %0.s }[%c2], [%1]" :  : "w"(__s1), "r"(__s0), "i"((__p2)) : "memory"); \
})

#define vst1q_lane_f64(__p0, __p1, __p2) __extension__ ({ \
    float64_t * __s0 = (__p0); \
    float64x2_t __s1 = (__p1); \
    __asm__ __volatile__("st1 { %0.d }[%c2], [%1]" :  : "w"(__s1), "r"(__s0), "i"((__p2)) : "memory"); \
})

#define vst1q_lane_p16(__p0, __p1, __p2) __extension__ ({ \
    poly16_t * __s0 = (__p0); \
    poly16x8_t __s1 = (__p1); \
    __asm__ __volatile__("st1 { %0.h }[%c2], [%1]" :  : "w"(__s1), "r"(__s0), "i"((__p2)) : "memory"); \
})

#define vst1q_lane_p64(__p0, __p1, __p2) __extension__ ({ \
    poly64_t * __s0 = (__p0); \
    poly64x2_t __s1 = (__p1); \
    __asm__ __volatile__("st1 { %0.d }[%c2], [%1]" :  : "w"(__s1), "r"(__s0), "i"((__p2)) : "memory"); \
})

#define vst1q_lane_p8(__p0, __p1, __p2) __extension__ ({ \
    poly8_t * __s0 = (__p0); \
    poly8x16_t __s1 = (__p1); \
    __asm__ __volatile__("st1 { %0.b }[%c2], [%1]" :  : "w"(__s1), "r"(__s0), "i"((__p2)) : "memory"); \
})

#define vst1q_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    int16_t * __s0 = (__p0); \
    int16x8_t __s1 = (__p1); \
    __asm__ __volatile__("st1 { %0.h }[%c2], [%1]" :  : "w"(__s1), "r"(__s0), "i"((__p2)) : "memory"); \
})

#define vst1q_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    int32_t * __s0 = (__p0); \
    int32x4_t __s1 = (__p1); \
    __asm__ __volatile__("st1 { %0.s }[%c2], [%1]" :  : "w"(__s1), "r"(__s0), "i"((__p2)) : "memory"); \
})

#define vst1q_lane_s64(__p0, __p1, __p2) __extension__ ({ \
    int64_t * __s0 = (__p0); \
    int64x2_t __s1 = (__p1); \
    __asm__ __volatile__("st1 { %0.d }[%c2], [%1]" :  : "w"(__s1), "r"(__s0), "i"((__p2)) : "memory"); \
})

#define vst1q_lane_s8(__p0, __p1, __p2) __extension__ ({ \
    int8_t * __s0 = (__p0); \
    int8x16_t __s1 = (__p1); \
    __asm__ __volatile__("st1 { %0.b }[%c2], [%1]" :  : "w"(__s1), "r"(__s0), "i"((__p2)) : "memory"); \
})

#define vst1q_lane_u16(__p0, __p1, __p2) __extension__ ({ \
    uint16_t * __s0 = (__p0); \
    uint16x8_t __s1 = (__p1); \
    __asm__ __volatile__("st1 { %0.h }[%c2], [%1]" :  : "w"(__s1), "r"(__s0), "i"((__p2)) : "memory"); \
})

#define vst1q_lane_u32(__p0, __p1, __p2) __extension__ ({ \
    uint32_t * __s0 = (__p0); \
    uint32x4_t __s1 = (__p1); \
    __asm__ __volatile__("st1 { %0.s }[%c2], [%1]" :  : "w"(__s1), "r"(__s0), "i"((__p2)) : "memory"); \
})

#define vst1q_lane_u64(__p0, __p1, __p2) __extension__ ({ \
    uint64_t * __s0 = (__p0); \
    uint64x2_t __s1 = (__p1); \
    __asm__ __volatile__("st1 { %0.d }[%c2], [%1]" :  : "w"(__s1), "r"(__s0), "i"((__p2)) : "memory"); \
})

#define vst1q_lane_u8(__p0, __p1, __p2) __extension__ ({ \
    uint8_t * __s0 = (__p0); \
    uint8x16_t __s1 = (__p1); \
    __asm__ __volatile__("st1 { %0.b }[%c2], [%1]" :  : "w"(__s1), "r"(__s0), "i"((__p2)) : "memory"); \
})

__CCC_NEON_FN void
vst2_f32(float32_t *__s0, float32x2x2_t __s1)
{
    float32x2_t __s1_0 = __s1.val[0];
    float32x2_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.2s, v17.2s }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

__CCC_NEON_FN void
vst2_f64(float64_t *__s0, float64x1x2_t __s1)
{
    float64x1_t __s1_0 = __s1.val[0];
    float64x1_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst1 { v16.1d, v17.1d }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

#define vst2_lane_f32(__p0, __p1, __p2) __extension__ ({ \
    float32_t * __s0 = (__p0); \
    float32x2x2_t __s1 = (__p1); \
    float32x2_t __s1_0 = __s1.val[0]; \
    float32x2_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.s, v17.s }[%c3], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
})

#define vst2_lane_f64(__p0, __p1, __p2) __extension__ ({ \
    float64_t * __s0 = (__p0); \
    float64x1x2_t __s1 = (__p1); \
    float64x1_t __s1_0 = __s1.val[0]; \
    float64x1_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.d, v17.d }[0], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory"); \
})

#define vst2_lane_p16(__p0, __p1, __p2) __extension__ ({ \
    poly16_t * __s0 = (__p0); \
    poly16x4x2_t __s1 = (__p1); \
    poly16x4_t __s1_0 = __s1.val[0]; \
    poly16x4_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.h, v17.h }[%c3], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
})

#define vst2_lane_p64(__p0, __p1, __p2) __extension__ ({ \
    poly64_t * __s0 = (__p0); \
    poly64x1x2_t __s1 = (__p1); \
    poly64x1_t __s1_0 = __s1.val[0]; \
    poly64x1_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.d, v17.d }[0], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory"); \
})

#define vst2_lane_p8(__p0, __p1, __p2) __extension__ ({ \
    poly8_t * __s0 = (__p0); \
    poly8x8x2_t __s1 = (__p1); \
    poly8x8_t __s1_0 = __s1.val[0]; \
    poly8x8_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.b, v17.b }[%c3], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
})

#define vst2_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    int16_t * __s0 = (__p0); \
    int16x4x2_t __s1 = (__p1); \
    int16x4_t __s1_0 = __s1.val[0]; \
    int16x4_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.h, v17.h }[%c3], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
})

#define vst2_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    int32_t * __s0 = (__p0); \
    int32x2x2_t __s1 = (__p1); \
    int32x2_t __s1_0 = __s1.val[0]; \
    int32x2_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.s, v17.s }[%c3], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
})

#define vst2_lane_s64(__p0, __p1, __p2) __extension__ ({ \
    int64_t * __s0 = (__p0); \
    int64x1x2_t __s1 = (__p1); \
    int64x1_t __s1_0 = __s1.val[0]; \
    int64x1_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.d, v17.d }[0], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory"); \
})

#define vst2_lane_s8(__p0, __p1, __p2) __extension__ ({ \
    int8_t * __s0 = (__p0); \
    int8x8x2_t __s1 = (__p1); \
    int8x8_t __s1_0 = __s1.val[0]; \
    int8x8_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.b, v17.b }[%c3], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
})

#define vst2_lane_u16(__p0, __p1, __p2) __extension__ ({ \
    uint16_t * __s0 = (__p0); \
    uint16x4x2_t __s1 = (__p1); \
    uint16x4_t __s1_0 = __s1.val[0]; \
    uint16x4_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.h, v17.h }[%c3], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
})

#define vst2_lane_u32(__p0, __p1, __p2) __extension__ ({ \
    uint32_t * __s0 = (__p0); \
    uint32x2x2_t __s1 = (__p1); \
    uint32x2_t __s1_0 = __s1.val[0]; \
    uint32x2_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.s, v17.s }[%c3], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
})

#define vst2_lane_u64(__p0, __p1, __p2) __extension__ ({ \
    uint64_t * __s0 = (__p0); \
    uint64x1x2_t __s1 = (__p1); \
    uint64x1_t __s1_0 = __s1.val[0]; \
    uint64x1_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.d, v17.d }[0], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory"); \
})

#define vst2_lane_u8(__p0, __p1, __p2) __extension__ ({ \
    uint8_t * __s0 = (__p0); \
    uint8x8x2_t __s1 = (__p1); \
    uint8x8_t __s1_0 = __s1.val[0]; \
    uint8x8_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.b, v17.b }[%c3], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
})

__CCC_NEON_FN void
vst2_p16(poly16_t *__s0, poly16x4x2_t __s1)
{
    poly16x4_t __s1_0 = __s1.val[0];
    poly16x4_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.4h, v17.4h }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

__CCC_NEON_FN void
vst2_p64(poly64_t *__s0, poly64x1x2_t __s1)
{
    poly64x1_t __s1_0 = __s1.val[0];
    poly64x1_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst1 { v16.1d, v17.1d }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

__CCC_NEON_FN void
vst2_p8(poly8_t *__s0, poly8x8x2_t __s1)
{
    poly8x8_t __s1_0 = __s1.val[0];
    poly8x8_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.8b, v17.8b }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

__CCC_NEON_FN void
vst2_s16(int16_t *__s0, int16x4x2_t __s1)
{
    int16x4_t __s1_0 = __s1.val[0];
    int16x4_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.4h, v17.4h }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

__CCC_NEON_FN void
vst2_s32(int32_t *__s0, int32x2x2_t __s1)
{
    int32x2_t __s1_0 = __s1.val[0];
    int32x2_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.2s, v17.2s }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

__CCC_NEON_FN void
vst2_s64(int64_t *__s0, int64x1x2_t __s1)
{
    int64x1_t __s1_0 = __s1.val[0];
    int64x1_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst1 { v16.1d, v17.1d }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

__CCC_NEON_FN void
vst2_s8(int8_t *__s0, int8x8x2_t __s1)
{
    int8x8_t __s1_0 = __s1.val[0];
    int8x8_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.8b, v17.8b }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

__CCC_NEON_FN void
vst2_u16(uint16_t *__s0, uint16x4x2_t __s1)
{
    uint16x4_t __s1_0 = __s1.val[0];
    uint16x4_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.4h, v17.4h }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

__CCC_NEON_FN void
vst2_u32(uint32_t *__s0, uint32x2x2_t __s1)
{
    uint32x2_t __s1_0 = __s1.val[0];
    uint32x2_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.2s, v17.2s }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

__CCC_NEON_FN void
vst2_u64(uint64_t *__s0, uint64x1x2_t __s1)
{
    uint64x1_t __s1_0 = __s1.val[0];
    uint64x1_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst1 { v16.1d, v17.1d }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

__CCC_NEON_FN void
vst2_u8(uint8_t *__s0, uint8x8x2_t __s1)
{
    uint8x8_t __s1_0 = __s1.val[0];
    uint8x8_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.8b, v17.8b }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

__CCC_NEON_FN void
vst2q_f32(float32_t *__s0, float32x4x2_t __s1)
{
    float32x4_t __s1_0 = __s1.val[0];
    float32x4_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.4s, v17.4s }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

__CCC_NEON_FN void
vst2q_f64(float64_t *__s0, float64x2x2_t __s1)
{
    float64x2_t __s1_0 = __s1.val[0];
    float64x2_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.2d, v17.2d }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

#define vst2q_lane_f32(__p0, __p1, __p2) __extension__ ({ \
    float32_t * __s0 = (__p0); \
    float32x4x2_t __s1 = (__p1); \
    float32x4_t __s1_0 = __s1.val[0]; \
    float32x4_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.s, v17.s }[%c3], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
})

#define vst2q_lane_f64(__p0, __p1, __p2) __extension__ ({ \
    float64_t * __s0 = (__p0); \
    float64x2x2_t __s1 = (__p1); \
    float64x2_t __s1_0 = __s1.val[0]; \
    float64x2_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.d, v17.d }[%c3], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
})

#define vst2q_lane_p16(__p0, __p1, __p2) __extension__ ({ \
    poly16_t * __s0 = (__p0); \
    poly16x8x2_t __s1 = (__p1); \
    poly16x8_t __s1_0 = __s1.val[0]; \
    poly16x8_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.h, v17.h }[%c3], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
})

#define vst2q_lane_p64(__p0, __p1, __p2) __extension__ ({ \
    poly64_t * __s0 = (__p0); \
    poly64x2x2_t __s1 = (__p1); \
    poly64x2_t __s1_0 = __s1.val[0]; \
    poly64x2_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.d, v17.d }[%c3], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
})

#define vst2q_lane_p8(__p0, __p1, __p2) __extension__ ({ \
    poly8_t * __s0 = (__p0); \
    poly8x16x2_t __s1 = (__p1); \
    poly8x16_t __s1_0 = __s1.val[0]; \
    poly8x16_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.b, v17.b }[%c3], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
})

#define vst2q_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    int16_t * __s0 = (__p0); \
    int16x8x2_t __s1 = (__p1); \
    int16x8_t __s1_0 = __s1.val[0]; \
    int16x8_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.h, v17.h }[%c3], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
})

#define vst2q_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    int32_t * __s0 = (__p0); \
    int32x4x2_t __s1 = (__p1); \
    int32x4_t __s1_0 = __s1.val[0]; \
    int32x4_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.s, v17.s }[%c3], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
})

#define vst2q_lane_s64(__p0, __p1, __p2) __extension__ ({ \
    int64_t * __s0 = (__p0); \
    int64x2x2_t __s1 = (__p1); \
    int64x2_t __s1_0 = __s1.val[0]; \
    int64x2_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.d, v17.d }[%c3], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
})

#define vst2q_lane_s8(__p0, __p1, __p2) __extension__ ({ \
    int8_t * __s0 = (__p0); \
    int8x16x2_t __s1 = (__p1); \
    int8x16_t __s1_0 = __s1.val[0]; \
    int8x16_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.b, v17.b }[%c3], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
})

#define vst2q_lane_u16(__p0, __p1, __p2) __extension__ ({ \
    uint16_t * __s0 = (__p0); \
    uint16x8x2_t __s1 = (__p1); \
    uint16x8_t __s1_0 = __s1.val[0]; \
    uint16x8_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.h, v17.h }[%c3], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
})

#define vst2q_lane_u32(__p0, __p1, __p2) __extension__ ({ \
    uint32_t * __s0 = (__p0); \
    uint32x4x2_t __s1 = (__p1); \
    uint32x4_t __s1_0 = __s1.val[0]; \
    uint32x4_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.s, v17.s }[%c3], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
})

#define vst2q_lane_u64(__p0, __p1, __p2) __extension__ ({ \
    uint64_t * __s0 = (__p0); \
    uint64x2x2_t __s1 = (__p1); \
    uint64x2_t __s1_0 = __s1.val[0]; \
    uint64x2_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.d, v17.d }[%c3], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
})

#define vst2q_lane_u8(__p0, __p1, __p2) __extension__ ({ \
    uint8_t * __s0 = (__p0); \
    uint8x16x2_t __s1 = (__p1); \
    uint8x16_t __s1_0 = __s1.val[0]; \
    uint8x16_t __s1_1 = __s1.val[1]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.b, v17.b }[%c3], [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0), "i"((__p2)) : "v16", "v17", "memory"); \
})

__CCC_NEON_FN void
vst2q_p16(poly16_t *__s0, poly16x8x2_t __s1)
{
    poly16x8_t __s1_0 = __s1.val[0];
    poly16x8_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.8h, v17.8h }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

__CCC_NEON_FN void
vst2q_p64(poly64_t *__s0, poly64x2x2_t __s1)
{
    poly64x2_t __s1_0 = __s1.val[0];
    poly64x2_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.2d, v17.2d }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

__CCC_NEON_FN void
vst2q_p8(poly8_t *__s0, poly8x16x2_t __s1)
{
    poly8x16_t __s1_0 = __s1.val[0];
    poly8x16_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.16b, v17.16b }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

__CCC_NEON_FN void
vst2q_s16(int16_t *__s0, int16x8x2_t __s1)
{
    int16x8_t __s1_0 = __s1.val[0];
    int16x8_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.8h, v17.8h }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

__CCC_NEON_FN void
vst2q_s32(int32_t *__s0, int32x4x2_t __s1)
{
    int32x4_t __s1_0 = __s1.val[0];
    int32x4_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.4s, v17.4s }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

__CCC_NEON_FN void
vst2q_s64(int64_t *__s0, int64x2x2_t __s1)
{
    int64x2_t __s1_0 = __s1.val[0];
    int64x2_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.2d, v17.2d }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

__CCC_NEON_FN void
vst2q_s8(int8_t *__s0, int8x16x2_t __s1)
{
    int8x16_t __s1_0 = __s1.val[0];
    int8x16_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.16b, v17.16b }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

__CCC_NEON_FN void
vst2q_u16(uint16_t *__s0, uint16x8x2_t __s1)
{
    uint16x8_t __s1_0 = __s1.val[0];
    uint16x8_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.8h, v17.8h }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

__CCC_NEON_FN void
vst2q_u32(uint32_t *__s0, uint32x4x2_t __s1)
{
    uint32x4_t __s1_0 = __s1.val[0];
    uint32x4_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.4s, v17.4s }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

__CCC_NEON_FN void
vst2q_u64(uint64_t *__s0, uint64x2x2_t __s1)
{
    uint64x2_t __s1_0 = __s1.val[0];
    uint64x2_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.2d, v17.2d }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

__CCC_NEON_FN void
vst2q_u8(uint8_t *__s0, uint8x16x2_t __s1)
{
    uint8x16_t __s1_0 = __s1.val[0];
    uint8x16_t __s1_1 = __s1.val[1];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tst2 { v16.16b, v17.16b }, [%2]" :  : "w"(__s1_0), "w"(__s1_1), "r"(__s0) : "v16", "v17", "memory");
}

__CCC_NEON_FN void
vst3_f32(float32_t *__s0, float32x2x3_t __s1)
{
    float32x2_t __s1_0 = __s1.val[0];
    float32x2_t __s1_1 = __s1.val[1];
    float32x2_t __s1_2 = __s1.val[2];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.2s, v17.2s, v18.2s }, [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory");
}

__CCC_NEON_FN void
vst3_f64(float64_t *__s0, float64x1x3_t __s1)
{
    float64x1_t __s1_0 = __s1.val[0];
    float64x1_t __s1_1 = __s1.val[1];
    float64x1_t __s1_2 = __s1.val[2];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst1 { v16.1d, v17.1d, v18.1d }, [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory");
}

#define vst3_lane_f32(__p0, __p1, __p2) __extension__ ({ \
    float32_t * __s0 = (__p0); \
    float32x2x3_t __s1 = (__p1); \
    float32x2_t __s1_0 = __s1.val[0]; \
    float32x2_t __s1_1 = __s1.val[1]; \
    float32x2_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.s, v17.s, v18.s }[%c4], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
})

#define vst3_lane_f64(__p0, __p1, __p2) __extension__ ({ \
    float64_t * __s0 = (__p0); \
    float64x1x3_t __s1 = (__p1); \
    float64x1_t __s1_0 = __s1.val[0]; \
    float64x1_t __s1_1 = __s1.val[1]; \
    float64x1_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.d, v17.d, v18.d }[0], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory"); \
})

#define vst3_lane_p16(__p0, __p1, __p2) __extension__ ({ \
    poly16_t * __s0 = (__p0); \
    poly16x4x3_t __s1 = (__p1); \
    poly16x4_t __s1_0 = __s1.val[0]; \
    poly16x4_t __s1_1 = __s1.val[1]; \
    poly16x4_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.h, v17.h, v18.h }[%c4], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
})

#define vst3_lane_p64(__p0, __p1, __p2) __extension__ ({ \
    poly64_t * __s0 = (__p0); \
    poly64x1x3_t __s1 = (__p1); \
    poly64x1_t __s1_0 = __s1.val[0]; \
    poly64x1_t __s1_1 = __s1.val[1]; \
    poly64x1_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.d, v17.d, v18.d }[0], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory"); \
})

#define vst3_lane_p8(__p0, __p1, __p2) __extension__ ({ \
    poly8_t * __s0 = (__p0); \
    poly8x8x3_t __s1 = (__p1); \
    poly8x8_t __s1_0 = __s1.val[0]; \
    poly8x8_t __s1_1 = __s1.val[1]; \
    poly8x8_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.b, v17.b, v18.b }[%c4], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
})

#define vst3_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    int16_t * __s0 = (__p0); \
    int16x4x3_t __s1 = (__p1); \
    int16x4_t __s1_0 = __s1.val[0]; \
    int16x4_t __s1_1 = __s1.val[1]; \
    int16x4_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.h, v17.h, v18.h }[%c4], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
})

#define vst3_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    int32_t * __s0 = (__p0); \
    int32x2x3_t __s1 = (__p1); \
    int32x2_t __s1_0 = __s1.val[0]; \
    int32x2_t __s1_1 = __s1.val[1]; \
    int32x2_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.s, v17.s, v18.s }[%c4], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
})

#define vst3_lane_s64(__p0, __p1, __p2) __extension__ ({ \
    int64_t * __s0 = (__p0); \
    int64x1x3_t __s1 = (__p1); \
    int64x1_t __s1_0 = __s1.val[0]; \
    int64x1_t __s1_1 = __s1.val[1]; \
    int64x1_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.d, v17.d, v18.d }[0], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory"); \
})

#define vst3_lane_s8(__p0, __p1, __p2) __extension__ ({ \
    int8_t * __s0 = (__p0); \
    int8x8x3_t __s1 = (__p1); \
    int8x8_t __s1_0 = __s1.val[0]; \
    int8x8_t __s1_1 = __s1.val[1]; \
    int8x8_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.b, v17.b, v18.b }[%c4], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
})

#define vst3_lane_u16(__p0, __p1, __p2) __extension__ ({ \
    uint16_t * __s0 = (__p0); \
    uint16x4x3_t __s1 = (__p1); \
    uint16x4_t __s1_0 = __s1.val[0]; \
    uint16x4_t __s1_1 = __s1.val[1]; \
    uint16x4_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.h, v17.h, v18.h }[%c4], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
})

#define vst3_lane_u32(__p0, __p1, __p2) __extension__ ({ \
    uint32_t * __s0 = (__p0); \
    uint32x2x3_t __s1 = (__p1); \
    uint32x2_t __s1_0 = __s1.val[0]; \
    uint32x2_t __s1_1 = __s1.val[1]; \
    uint32x2_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.s, v17.s, v18.s }[%c4], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
})

#define vst3_lane_u64(__p0, __p1, __p2) __extension__ ({ \
    uint64_t * __s0 = (__p0); \
    uint64x1x3_t __s1 = (__p1); \
    uint64x1_t __s1_0 = __s1.val[0]; \
    uint64x1_t __s1_1 = __s1.val[1]; \
    uint64x1_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.d, v17.d, v18.d }[0], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory"); \
})

#define vst3_lane_u8(__p0, __p1, __p2) __extension__ ({ \
    uint8_t * __s0 = (__p0); \
    uint8x8x3_t __s1 = (__p1); \
    uint8x8_t __s1_0 = __s1.val[0]; \
    uint8x8_t __s1_1 = __s1.val[1]; \
    uint8x8_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.b, v17.b, v18.b }[%c4], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
})

__CCC_NEON_FN void
vst3_p16(poly16_t *__s0, poly16x4x3_t __s1)
{
    poly16x4_t __s1_0 = __s1.val[0];
    poly16x4_t __s1_1 = __s1.val[1];
    poly16x4_t __s1_2 = __s1.val[2];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.4h, v17.4h, v18.4h }, [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory");
}

__CCC_NEON_FN void
vst3_p64(poly64_t *__s0, poly64x1x3_t __s1)
{
    poly64x1_t __s1_0 = __s1.val[0];
    poly64x1_t __s1_1 = __s1.val[1];
    poly64x1_t __s1_2 = __s1.val[2];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst1 { v16.1d, v17.1d, v18.1d }, [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory");
}

__CCC_NEON_FN void
vst3_p8(poly8_t *__s0, poly8x8x3_t __s1)
{
    poly8x8_t __s1_0 = __s1.val[0];
    poly8x8_t __s1_1 = __s1.val[1];
    poly8x8_t __s1_2 = __s1.val[2];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.8b, v17.8b, v18.8b }, [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory");
}

__CCC_NEON_FN void
vst3_s16(int16_t *__s0, int16x4x3_t __s1)
{
    int16x4_t __s1_0 = __s1.val[0];
    int16x4_t __s1_1 = __s1.val[1];
    int16x4_t __s1_2 = __s1.val[2];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.4h, v17.4h, v18.4h }, [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory");
}

__CCC_NEON_FN void
vst3_s32(int32_t *__s0, int32x2x3_t __s1)
{
    int32x2_t __s1_0 = __s1.val[0];
    int32x2_t __s1_1 = __s1.val[1];
    int32x2_t __s1_2 = __s1.val[2];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.2s, v17.2s, v18.2s }, [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory");
}

__CCC_NEON_FN void
vst3_s64(int64_t *__s0, int64x1x3_t __s1)
{
    int64x1_t __s1_0 = __s1.val[0];
    int64x1_t __s1_1 = __s1.val[1];
    int64x1_t __s1_2 = __s1.val[2];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst1 { v16.1d, v17.1d, v18.1d }, [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory");
}

__CCC_NEON_FN void
vst3_s8(int8_t *__s0, int8x8x3_t __s1)
{
    int8x8_t __s1_0 = __s1.val[0];
    int8x8_t __s1_1 = __s1.val[1];
    int8x8_t __s1_2 = __s1.val[2];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.8b, v17.8b, v18.8b }, [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory");
}

__CCC_NEON_FN void
vst3_u16(uint16_t *__s0, uint16x4x3_t __s1)
{
    uint16x4_t __s1_0 = __s1.val[0];
    uint16x4_t __s1_1 = __s1.val[1];
    uint16x4_t __s1_2 = __s1.val[2];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.4h, v17.4h, v18.4h }, [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory");
}

__CCC_NEON_FN void
vst3_u32(uint32_t *__s0, uint32x2x3_t __s1)
{
    uint32x2_t __s1_0 = __s1.val[0];
    uint32x2_t __s1_1 = __s1.val[1];
    uint32x2_t __s1_2 = __s1.val[2];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.2s, v17.2s, v18.2s }, [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory");
}

__CCC_NEON_FN void
vst3_u64(uint64_t *__s0, uint64x1x3_t __s1)
{
    uint64x1_t __s1_0 = __s1.val[0];
    uint64x1_t __s1_1 = __s1.val[1];
    uint64x1_t __s1_2 = __s1.val[2];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst1 { v16.1d, v17.1d, v18.1d }, [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory");
}

__CCC_NEON_FN void
vst3q_f32(float32_t *__s0, float32x4x3_t __s1)
{
    float32x4_t __s1_0 = __s1.val[0];
    float32x4_t __s1_1 = __s1.val[1];
    float32x4_t __s1_2 = __s1.val[2];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.4s, v17.4s, v18.4s }, [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory");
}

__CCC_NEON_FN void
vst3q_f64(float64_t *__s0, float64x2x3_t __s1)
{
    float64x2_t __s1_0 = __s1.val[0];
    float64x2_t __s1_1 = __s1.val[1];
    float64x2_t __s1_2 = __s1.val[2];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.2d, v17.2d, v18.2d }, [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory");
}

#define vst3q_lane_f32(__p0, __p1, __p2) __extension__ ({ \
    float32_t * __s0 = (__p0); \
    float32x4x3_t __s1 = (__p1); \
    float32x4_t __s1_0 = __s1.val[0]; \
    float32x4_t __s1_1 = __s1.val[1]; \
    float32x4_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.s, v17.s, v18.s }[%c4], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
})

#define vst3q_lane_f64(__p0, __p1, __p2) __extension__ ({ \
    float64_t * __s0 = (__p0); \
    float64x2x3_t __s1 = (__p1); \
    float64x2_t __s1_0 = __s1.val[0]; \
    float64x2_t __s1_1 = __s1.val[1]; \
    float64x2_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.d, v17.d, v18.d }[%c4], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
})

#define vst3q_lane_p16(__p0, __p1, __p2) __extension__ ({ \
    poly16_t * __s0 = (__p0); \
    poly16x8x3_t __s1 = (__p1); \
    poly16x8_t __s1_0 = __s1.val[0]; \
    poly16x8_t __s1_1 = __s1.val[1]; \
    poly16x8_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.h, v17.h, v18.h }[%c4], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
})

#define vst3q_lane_p64(__p0, __p1, __p2) __extension__ ({ \
    poly64_t * __s0 = (__p0); \
    poly64x2x3_t __s1 = (__p1); \
    poly64x2_t __s1_0 = __s1.val[0]; \
    poly64x2_t __s1_1 = __s1.val[1]; \
    poly64x2_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.d, v17.d, v18.d }[%c4], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
})

#define vst3q_lane_p8(__p0, __p1, __p2) __extension__ ({ \
    poly8_t * __s0 = (__p0); \
    poly8x16x3_t __s1 = (__p1); \
    poly8x16_t __s1_0 = __s1.val[0]; \
    poly8x16_t __s1_1 = __s1.val[1]; \
    poly8x16_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.b, v17.b, v18.b }[%c4], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
})

#define vst3q_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    int16_t * __s0 = (__p0); \
    int16x8x3_t __s1 = (__p1); \
    int16x8_t __s1_0 = __s1.val[0]; \
    int16x8_t __s1_1 = __s1.val[1]; \
    int16x8_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.h, v17.h, v18.h }[%c4], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
})

#define vst3q_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    int32_t * __s0 = (__p0); \
    int32x4x3_t __s1 = (__p1); \
    int32x4_t __s1_0 = __s1.val[0]; \
    int32x4_t __s1_1 = __s1.val[1]; \
    int32x4_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.s, v17.s, v18.s }[%c4], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
})

#define vst3q_lane_s64(__p0, __p1, __p2) __extension__ ({ \
    int64_t * __s0 = (__p0); \
    int64x2x3_t __s1 = (__p1); \
    int64x2_t __s1_0 = __s1.val[0]; \
    int64x2_t __s1_1 = __s1.val[1]; \
    int64x2_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.d, v17.d, v18.d }[%c4], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
})

#define vst3q_lane_s8(__p0, __p1, __p2) __extension__ ({ \
    int8_t * __s0 = (__p0); \
    int8x16x3_t __s1 = (__p1); \
    int8x16_t __s1_0 = __s1.val[0]; \
    int8x16_t __s1_1 = __s1.val[1]; \
    int8x16_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.b, v17.b, v18.b }[%c4], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
})

#define vst3q_lane_u16(__p0, __p1, __p2) __extension__ ({ \
    uint16_t * __s0 = (__p0); \
    uint16x8x3_t __s1 = (__p1); \
    uint16x8_t __s1_0 = __s1.val[0]; \
    uint16x8_t __s1_1 = __s1.val[1]; \
    uint16x8_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.h, v17.h, v18.h }[%c4], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
})

#define vst3q_lane_u32(__p0, __p1, __p2) __extension__ ({ \
    uint32_t * __s0 = (__p0); \
    uint32x4x3_t __s1 = (__p1); \
    uint32x4_t __s1_0 = __s1.val[0]; \
    uint32x4_t __s1_1 = __s1.val[1]; \
    uint32x4_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.s, v17.s, v18.s }[%c4], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
})

#define vst3q_lane_u64(__p0, __p1, __p2) __extension__ ({ \
    uint64_t * __s0 = (__p0); \
    uint64x2x3_t __s1 = (__p1); \
    uint64x2_t __s1_0 = __s1.val[0]; \
    uint64x2_t __s1_1 = __s1.val[1]; \
    uint64x2_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.d, v17.d, v18.d }[%c4], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
})

#define vst3q_lane_u8(__p0, __p1, __p2) __extension__ ({ \
    uint8_t * __s0 = (__p0); \
    uint8x16x3_t __s1 = (__p1); \
    uint8x16_t __s1_0 = __s1.val[0]; \
    uint8x16_t __s1_1 = __s1.val[1]; \
    uint8x16_t __s1_2 = __s1.val[2]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.b, v17.b, v18.b }[%c4], [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "memory"); \
})

__CCC_NEON_FN void
vst3q_p16(poly16_t *__s0, poly16x8x3_t __s1)
{
    poly16x8_t __s1_0 = __s1.val[0];
    poly16x8_t __s1_1 = __s1.val[1];
    poly16x8_t __s1_2 = __s1.val[2];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.8h, v17.8h, v18.8h }, [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory");
}

__CCC_NEON_FN void
vst3q_p64(poly64_t *__s0, poly64x2x3_t __s1)
{
    poly64x2_t __s1_0 = __s1.val[0];
    poly64x2_t __s1_1 = __s1.val[1];
    poly64x2_t __s1_2 = __s1.val[2];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.2d, v17.2d, v18.2d }, [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory");
}

__CCC_NEON_FN void
vst3q_p8(poly8_t *__s0, poly8x16x3_t __s1)
{
    poly8x16_t __s1_0 = __s1.val[0];
    poly8x16_t __s1_1 = __s1.val[1];
    poly8x16_t __s1_2 = __s1.val[2];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.16b, v17.16b, v18.16b }, [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory");
}

__CCC_NEON_FN void
vst3q_s16(int16_t *__s0, int16x8x3_t __s1)
{
    int16x8_t __s1_0 = __s1.val[0];
    int16x8_t __s1_1 = __s1.val[1];
    int16x8_t __s1_2 = __s1.val[2];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.8h, v17.8h, v18.8h }, [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory");
}

__CCC_NEON_FN void
vst3q_s32(int32_t *__s0, int32x4x3_t __s1)
{
    int32x4_t __s1_0 = __s1.val[0];
    int32x4_t __s1_1 = __s1.val[1];
    int32x4_t __s1_2 = __s1.val[2];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.4s, v17.4s, v18.4s }, [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory");
}

__CCC_NEON_FN void
vst3q_s64(int64_t *__s0, int64x2x3_t __s1)
{
    int64x2_t __s1_0 = __s1.val[0];
    int64x2_t __s1_1 = __s1.val[1];
    int64x2_t __s1_2 = __s1.val[2];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.2d, v17.2d, v18.2d }, [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory");
}

__CCC_NEON_FN void
vst3q_s8(int8_t *__s0, int8x16x3_t __s1)
{
    int8x16_t __s1_0 = __s1.val[0];
    int8x16_t __s1_1 = __s1.val[1];
    int8x16_t __s1_2 = __s1.val[2];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.16b, v17.16b, v18.16b }, [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory");
}

__CCC_NEON_FN void
vst3q_u16(uint16_t *__s0, uint16x8x3_t __s1)
{
    uint16x8_t __s1_0 = __s1.val[0];
    uint16x8_t __s1_1 = __s1.val[1];
    uint16x8_t __s1_2 = __s1.val[2];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.8h, v17.8h, v18.8h }, [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory");
}

__CCC_NEON_FN void
vst3q_u32(uint32_t *__s0, uint32x4x3_t __s1)
{
    uint32x4_t __s1_0 = __s1.val[0];
    uint32x4_t __s1_1 = __s1.val[1];
    uint32x4_t __s1_2 = __s1.val[2];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.4s, v17.4s, v18.4s }, [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory");
}

__CCC_NEON_FN void
vst3q_u64(uint64_t *__s0, uint64x2x3_t __s1)
{
    uint64x2_t __s1_0 = __s1.val[0];
    uint64x2_t __s1_1 = __s1.val[1];
    uint64x2_t __s1_2 = __s1.val[2];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.2d, v17.2d, v18.2d }, [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory");
}

__CCC_NEON_FN void
vst3q_u8(uint8_t *__s0, uint8x16x3_t __s1)
{
    uint8x16_t __s1_0 = __s1.val[0];
    uint8x16_t __s1_1 = __s1.val[1];
    uint8x16_t __s1_2 = __s1.val[2];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tst3 { v16.16b, v17.16b, v18.16b }, [%3]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "r"(__s0) : "v16", "v17", "v18", "memory");
}

__CCC_NEON_FN void
vst4_f32(float32_t *__s0, float32x2x4_t __s1)
{
    float32x2_t __s1_0 = __s1.val[0];
    float32x2_t __s1_1 = __s1.val[1];
    float32x2_t __s1_2 = __s1.val[2];
    float32x2_t __s1_3 = __s1.val[3];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.2s, v17.2s, v18.2s, v19.2s }, [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
}

__CCC_NEON_FN void
vst4_f64(float64_t *__s0, float64x1x4_t __s1)
{
    float64x1_t __s1_0 = __s1.val[0];
    float64x1_t __s1_1 = __s1.val[1];
    float64x1_t __s1_2 = __s1.val[2];
    float64x1_t __s1_3 = __s1.val[3];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst1 { v16.1d, v17.1d, v18.1d, v19.1d }, [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
}

#define vst4_lane_f32(__p0, __p1, __p2) __extension__ ({ \
    float32_t * __s0 = (__p0); \
    float32x2x4_t __s1 = (__p1); \
    float32x2_t __s1_0 = __s1.val[0]; \
    float32x2_t __s1_1 = __s1.val[1]; \
    float32x2_t __s1_2 = __s1.val[2]; \
    float32x2_t __s1_3 = __s1.val[3]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.s, v17.s, v18.s, v19.s }[%c5], [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
})

#define vst4_lane_f64(__p0, __p1, __p2) __extension__ ({ \
    float64_t * __s0 = (__p0); \
    float64x1x4_t __s1 = (__p1); \
    float64x1_t __s1_0 = __s1.val[0]; \
    float64x1_t __s1_1 = __s1.val[1]; \
    float64x1_t __s1_2 = __s1.val[2]; \
    float64x1_t __s1_3 = __s1.val[3]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.d, v17.d, v18.d, v19.d }[0], [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory"); \
})

#define vst4_lane_p16(__p0, __p1, __p2) __extension__ ({ \
    poly16_t * __s0 = (__p0); \
    poly16x4x4_t __s1 = (__p1); \
    poly16x4_t __s1_0 = __s1.val[0]; \
    poly16x4_t __s1_1 = __s1.val[1]; \
    poly16x4_t __s1_2 = __s1.val[2]; \
    poly16x4_t __s1_3 = __s1.val[3]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.h, v17.h, v18.h, v19.h }[%c5], [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
})

#define vst4_lane_p64(__p0, __p1, __p2) __extension__ ({ \
    poly64_t * __s0 = (__p0); \
    poly64x1x4_t __s1 = (__p1); \
    poly64x1_t __s1_0 = __s1.val[0]; \
    poly64x1_t __s1_1 = __s1.val[1]; \
    poly64x1_t __s1_2 = __s1.val[2]; \
    poly64x1_t __s1_3 = __s1.val[3]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.d, v17.d, v18.d, v19.d }[0], [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory"); \
})

#define vst4_lane_p8(__p0, __p1, __p2) __extension__ ({ \
    poly8_t * __s0 = (__p0); \
    poly8x8x4_t __s1 = (__p1); \
    poly8x8_t __s1_0 = __s1.val[0]; \
    poly8x8_t __s1_1 = __s1.val[1]; \
    poly8x8_t __s1_2 = __s1.val[2]; \
    poly8x8_t __s1_3 = __s1.val[3]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.b, v17.b, v18.b, v19.b }[%c5], [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
})

#define vst4_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    int16_t * __s0 = (__p0); \
    int16x4x4_t __s1 = (__p1); \
    int16x4_t __s1_0 = __s1.val[0]; \
    int16x4_t __s1_1 = __s1.val[1]; \
    int16x4_t __s1_2 = __s1.val[2]; \
    int16x4_t __s1_3 = __s1.val[3]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.h, v17.h, v18.h, v19.h }[%c5], [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
})

#define vst4_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    int32_t * __s0 = (__p0); \
    int32x2x4_t __s1 = (__p1); \
    int32x2_t __s1_0 = __s1.val[0]; \
    int32x2_t __s1_1 = __s1.val[1]; \
    int32x2_t __s1_2 = __s1.val[2]; \
    int32x2_t __s1_3 = __s1.val[3]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.s, v17.s, v18.s, v19.s }[%c5], [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
})

#define vst4_lane_s64(__p0, __p1, __p2) __extension__ ({ \
    int64_t * __s0 = (__p0); \
    int64x1x4_t __s1 = (__p1); \
    int64x1_t __s1_0 = __s1.val[0]; \
    int64x1_t __s1_1 = __s1.val[1]; \
    int64x1_t __s1_2 = __s1.val[2]; \
    int64x1_t __s1_3 = __s1.val[3]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.d, v17.d, v18.d, v19.d }[0], [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory"); \
})

#define vst4_lane_s8(__p0, __p1, __p2) __extension__ ({ \
    int8_t * __s0 = (__p0); \
    int8x8x4_t __s1 = (__p1); \
    int8x8_t __s1_0 = __s1.val[0]; \
    int8x8_t __s1_1 = __s1.val[1]; \
    int8x8_t __s1_2 = __s1.val[2]; \
    int8x8_t __s1_3 = __s1.val[3]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.b, v17.b, v18.b, v19.b }[%c5], [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
})

#define vst4_lane_u16(__p0, __p1, __p2) __extension__ ({ \
    uint16_t * __s0 = (__p0); \
    uint16x4x4_t __s1 = (__p1); \
    uint16x4_t __s1_0 = __s1.val[0]; \
    uint16x4_t __s1_1 = __s1.val[1]; \
    uint16x4_t __s1_2 = __s1.val[2]; \
    uint16x4_t __s1_3 = __s1.val[3]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.h, v17.h, v18.h, v19.h }[%c5], [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
})

#define vst4_lane_u64(__p0, __p1, __p2) __extension__ ({ \
    uint64_t * __s0 = (__p0); \
    uint64x1x4_t __s1 = (__p1); \
    uint64x1_t __s1_0 = __s1.val[0]; \
    uint64x1_t __s1_1 = __s1.val[1]; \
    uint64x1_t __s1_2 = __s1.val[2]; \
    uint64x1_t __s1_3 = __s1.val[3]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.d, v17.d, v18.d, v19.d }[0], [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory"); \
})

#define vst4_lane_u8(__p0, __p1, __p2) __extension__ ({ \
    uint8_t * __s0 = (__p0); \
    uint8x8x4_t __s1 = (__p1); \
    uint8x8_t __s1_0 = __s1.val[0]; \
    uint8x8_t __s1_1 = __s1.val[1]; \
    uint8x8_t __s1_2 = __s1.val[2]; \
    uint8x8_t __s1_3 = __s1.val[3]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.b, v17.b, v18.b, v19.b }[%c5], [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
})

__CCC_NEON_FN void
vst4_p16(poly16_t *__s0, poly16x4x4_t __s1)
{
    poly16x4_t __s1_0 = __s1.val[0];
    poly16x4_t __s1_1 = __s1.val[1];
    poly16x4_t __s1_2 = __s1.val[2];
    poly16x4_t __s1_3 = __s1.val[3];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.4h, v17.4h, v18.4h, v19.4h }, [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
}

__CCC_NEON_FN void
vst4_p64(poly64_t *__s0, poly64x1x4_t __s1)
{
    poly64x1_t __s1_0 = __s1.val[0];
    poly64x1_t __s1_1 = __s1.val[1];
    poly64x1_t __s1_2 = __s1.val[2];
    poly64x1_t __s1_3 = __s1.val[3];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst1 { v16.1d, v17.1d, v18.1d, v19.1d }, [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
}

__CCC_NEON_FN void
vst4_p8(poly8_t *__s0, poly8x8x4_t __s1)
{
    poly8x8_t __s1_0 = __s1.val[0];
    poly8x8_t __s1_1 = __s1.val[1];
    poly8x8_t __s1_2 = __s1.val[2];
    poly8x8_t __s1_3 = __s1.val[3];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.8b, v17.8b, v18.8b, v19.8b }, [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
}

__CCC_NEON_FN void
vst4_s16(int16_t *__s0, int16x4x4_t __s1)
{
    int16x4_t __s1_0 = __s1.val[0];
    int16x4_t __s1_1 = __s1.val[1];
    int16x4_t __s1_2 = __s1.val[2];
    int16x4_t __s1_3 = __s1.val[3];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.4h, v17.4h, v18.4h, v19.4h }, [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
}

__CCC_NEON_FN void
vst4_s32(int32_t *__s0, int32x2x4_t __s1)
{
    int32x2_t __s1_0 = __s1.val[0];
    int32x2_t __s1_1 = __s1.val[1];
    int32x2_t __s1_2 = __s1.val[2];
    int32x2_t __s1_3 = __s1.val[3];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.2s, v17.2s, v18.2s, v19.2s }, [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
}

__CCC_NEON_FN void
vst4_s64(int64_t *__s0, int64x1x4_t __s1)
{
    int64x1_t __s1_0 = __s1.val[0];
    int64x1_t __s1_1 = __s1.val[1];
    int64x1_t __s1_2 = __s1.val[2];
    int64x1_t __s1_3 = __s1.val[3];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst1 { v16.1d, v17.1d, v18.1d, v19.1d }, [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
}

__CCC_NEON_FN void
vst4_s8(int8_t *__s0, int8x8x4_t __s1)
{
    int8x8_t __s1_0 = __s1.val[0];
    int8x8_t __s1_1 = __s1.val[1];
    int8x8_t __s1_2 = __s1.val[2];
    int8x8_t __s1_3 = __s1.val[3];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.8b, v17.8b, v18.8b, v19.8b }, [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
}

__CCC_NEON_FN void
vst4_u16(uint16_t *__s0, uint16x4x4_t __s1)
{
    uint16x4_t __s1_0 = __s1.val[0];
    uint16x4_t __s1_1 = __s1.val[1];
    uint16x4_t __s1_2 = __s1.val[2];
    uint16x4_t __s1_3 = __s1.val[3];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.4h, v17.4h, v18.4h, v19.4h }, [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
}

__CCC_NEON_FN void
vst4_u32(uint32_t *__s0, uint32x2x4_t __s1)
{
    uint32x2_t __s1_0 = __s1.val[0];
    uint32x2_t __s1_1 = __s1.val[1];
    uint32x2_t __s1_2 = __s1.val[2];
    uint32x2_t __s1_3 = __s1.val[3];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.2s, v17.2s, v18.2s, v19.2s }, [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
}

__CCC_NEON_FN void
vst4_u64(uint64_t *__s0, uint64x1x4_t __s1)
{
    uint64x1_t __s1_0 = __s1.val[0];
    uint64x1_t __s1_1 = __s1.val[1];
    uint64x1_t __s1_2 = __s1.val[2];
    uint64x1_t __s1_3 = __s1.val[3];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst1 { v16.1d, v17.1d, v18.1d, v19.1d }, [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
}

__CCC_NEON_FN void
vst4_u8(uint8_t *__s0, uint8x8x4_t __s1)
{
    uint8x8_t __s1_0 = __s1.val[0];
    uint8x8_t __s1_1 = __s1.val[1];
    uint8x8_t __s1_2 = __s1.val[2];
    uint8x8_t __s1_3 = __s1.val[3];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.8b, v17.8b, v18.8b, v19.8b }, [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
}

__CCC_NEON_FN void
vst4q_f32(float32_t *__s0, float32x4x4_t __s1)
{
    float32x4_t __s1_0 = __s1.val[0];
    float32x4_t __s1_1 = __s1.val[1];
    float32x4_t __s1_2 = __s1.val[2];
    float32x4_t __s1_3 = __s1.val[3];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.4s, v17.4s, v18.4s, v19.4s }, [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
}

__CCC_NEON_FN void
vst4q_f64(float64_t *__s0, float64x2x4_t __s1)
{
    float64x2_t __s1_0 = __s1.val[0];
    float64x2_t __s1_1 = __s1.val[1];
    float64x2_t __s1_2 = __s1.val[2];
    float64x2_t __s1_3 = __s1.val[3];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.2d, v17.2d, v18.2d, v19.2d }, [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
}

#define vst4q_lane_f32(__p0, __p1, __p2) __extension__ ({ \
    float32_t * __s0 = (__p0); \
    float32x4x4_t __s1 = (__p1); \
    float32x4_t __s1_0 = __s1.val[0]; \
    float32x4_t __s1_1 = __s1.val[1]; \
    float32x4_t __s1_2 = __s1.val[2]; \
    float32x4_t __s1_3 = __s1.val[3]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.s, v17.s, v18.s, v19.s }[%c5], [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
})

#define vst4q_lane_f64(__p0, __p1, __p2) __extension__ ({ \
    float64_t * __s0 = (__p0); \
    float64x2x4_t __s1 = (__p1); \
    float64x2_t __s1_0 = __s1.val[0]; \
    float64x2_t __s1_1 = __s1.val[1]; \
    float64x2_t __s1_2 = __s1.val[2]; \
    float64x2_t __s1_3 = __s1.val[3]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.d, v17.d, v18.d, v19.d }[%c5], [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
})

#define vst4q_lane_p16(__p0, __p1, __p2) __extension__ ({ \
    poly16_t * __s0 = (__p0); \
    poly16x8x4_t __s1 = (__p1); \
    poly16x8_t __s1_0 = __s1.val[0]; \
    poly16x8_t __s1_1 = __s1.val[1]; \
    poly16x8_t __s1_2 = __s1.val[2]; \
    poly16x8_t __s1_3 = __s1.val[3]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.h, v17.h, v18.h, v19.h }[%c5], [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
})

#define vst4q_lane_p64(__p0, __p1, __p2) __extension__ ({ \
    poly64_t * __s0 = (__p0); \
    poly64x2x4_t __s1 = (__p1); \
    poly64x2_t __s1_0 = __s1.val[0]; \
    poly64x2_t __s1_1 = __s1.val[1]; \
    poly64x2_t __s1_2 = __s1.val[2]; \
    poly64x2_t __s1_3 = __s1.val[3]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.d, v17.d, v18.d, v19.d }[%c5], [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
})

#define vst4q_lane_p8(__p0, __p1, __p2) __extension__ ({ \
    poly8_t * __s0 = (__p0); \
    poly8x16x4_t __s1 = (__p1); \
    poly8x16_t __s1_0 = __s1.val[0]; \
    poly8x16_t __s1_1 = __s1.val[1]; \
    poly8x16_t __s1_2 = __s1.val[2]; \
    poly8x16_t __s1_3 = __s1.val[3]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.b, v17.b, v18.b, v19.b }[%c5], [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
})

#define vst4q_lane_s16(__p0, __p1, __p2) __extension__ ({ \
    int16_t * __s0 = (__p0); \
    int16x8x4_t __s1 = (__p1); \
    int16x8_t __s1_0 = __s1.val[0]; \
    int16x8_t __s1_1 = __s1.val[1]; \
    int16x8_t __s1_2 = __s1.val[2]; \
    int16x8_t __s1_3 = __s1.val[3]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.h, v17.h, v18.h, v19.h }[%c5], [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
})

#define vst4q_lane_s32(__p0, __p1, __p2) __extension__ ({ \
    int32_t * __s0 = (__p0); \
    int32x4x4_t __s1 = (__p1); \
    int32x4_t __s1_0 = __s1.val[0]; \
    int32x4_t __s1_1 = __s1.val[1]; \
    int32x4_t __s1_2 = __s1.val[2]; \
    int32x4_t __s1_3 = __s1.val[3]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.s, v17.s, v18.s, v19.s }[%c5], [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
})

#define vst4q_lane_s64(__p0, __p1, __p2) __extension__ ({ \
    int64_t * __s0 = (__p0); \
    int64x2x4_t __s1 = (__p1); \
    int64x2_t __s1_0 = __s1.val[0]; \
    int64x2_t __s1_1 = __s1.val[1]; \
    int64x2_t __s1_2 = __s1.val[2]; \
    int64x2_t __s1_3 = __s1.val[3]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.d, v17.d, v18.d, v19.d }[%c5], [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
})

#define vst4q_lane_s8(__p0, __p1, __p2) __extension__ ({ \
    int8_t * __s0 = (__p0); \
    int8x16x4_t __s1 = (__p1); \
    int8x16_t __s1_0 = __s1.val[0]; \
    int8x16_t __s1_1 = __s1.val[1]; \
    int8x16_t __s1_2 = __s1.val[2]; \
    int8x16_t __s1_3 = __s1.val[3]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.b, v17.b, v18.b, v19.b }[%c5], [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
})

#define vst4q_lane_u16(__p0, __p1, __p2) __extension__ ({ \
    uint16_t * __s0 = (__p0); \
    uint16x8x4_t __s1 = (__p1); \
    uint16x8_t __s1_0 = __s1.val[0]; \
    uint16x8_t __s1_1 = __s1.val[1]; \
    uint16x8_t __s1_2 = __s1.val[2]; \
    uint16x8_t __s1_3 = __s1.val[3]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.h, v17.h, v18.h, v19.h }[%c5], [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
})

#define vst4q_lane_u32(__p0, __p1, __p2) __extension__ ({ \
    uint32_t * __s0 = (__p0); \
    uint32x4x4_t __s1 = (__p1); \
    uint32x4_t __s1_0 = __s1.val[0]; \
    uint32x4_t __s1_1 = __s1.val[1]; \
    uint32x4_t __s1_2 = __s1.val[2]; \
    uint32x4_t __s1_3 = __s1.val[3]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.s, v17.s, v18.s, v19.s }[%c5], [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
})

#define vst4q_lane_u64(__p0, __p1, __p2) __extension__ ({ \
    uint64_t * __s0 = (__p0); \
    uint64x2x4_t __s1 = (__p1); \
    uint64x2_t __s1_0 = __s1.val[0]; \
    uint64x2_t __s1_1 = __s1.val[1]; \
    uint64x2_t __s1_2 = __s1.val[2]; \
    uint64x2_t __s1_3 = __s1.val[3]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.d, v17.d, v18.d, v19.d }[%c5], [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
})

#define vst4q_lane_u8(__p0, __p1, __p2) __extension__ ({ \
    uint8_t * __s0 = (__p0); \
    uint8x16x4_t __s1 = (__p1); \
    uint8x16_t __s1_0 = __s1.val[0]; \
    uint8x16_t __s1_1 = __s1.val[1]; \
    uint8x16_t __s1_2 = __s1.val[2]; \
    uint8x16_t __s1_3 = __s1.val[3]; \
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.b, v17.b, v18.b, v19.b }[%c5], [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0), "i"((__p2)) : "v16", "v17", "v18", "v19", "memory"); \
})

__CCC_NEON_FN void
vst4q_p16(poly16_t *__s0, poly16x8x4_t __s1)
{
    poly16x8_t __s1_0 = __s1.val[0];
    poly16x8_t __s1_1 = __s1.val[1];
    poly16x8_t __s1_2 = __s1.val[2];
    poly16x8_t __s1_3 = __s1.val[3];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.8h, v17.8h, v18.8h, v19.8h }, [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
}

__CCC_NEON_FN void
vst4q_p64(poly64_t *__s0, poly64x2x4_t __s1)
{
    poly64x2_t __s1_0 = __s1.val[0];
    poly64x2_t __s1_1 = __s1.val[1];
    poly64x2_t __s1_2 = __s1.val[2];
    poly64x2_t __s1_3 = __s1.val[3];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.2d, v17.2d, v18.2d, v19.2d }, [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
}

__CCC_NEON_FN void
vst4q_p8(poly8_t *__s0, poly8x16x4_t __s1)
{
    poly8x16_t __s1_0 = __s1.val[0];
    poly8x16_t __s1_1 = __s1.val[1];
    poly8x16_t __s1_2 = __s1.val[2];
    poly8x16_t __s1_3 = __s1.val[3];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.16b, v17.16b, v18.16b, v19.16b }, [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
}

__CCC_NEON_FN void
vst4q_s16(int16_t *__s0, int16x8x4_t __s1)
{
    int16x8_t __s1_0 = __s1.val[0];
    int16x8_t __s1_1 = __s1.val[1];
    int16x8_t __s1_2 = __s1.val[2];
    int16x8_t __s1_3 = __s1.val[3];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.8h, v17.8h, v18.8h, v19.8h }, [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
}

__CCC_NEON_FN void
vst4q_s32(int32_t *__s0, int32x4x4_t __s1)
{
    int32x4_t __s1_0 = __s1.val[0];
    int32x4_t __s1_1 = __s1.val[1];
    int32x4_t __s1_2 = __s1.val[2];
    int32x4_t __s1_3 = __s1.val[3];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.4s, v17.4s, v18.4s, v19.4s }, [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
}

__CCC_NEON_FN void
vst4q_s64(int64_t *__s0, int64x2x4_t __s1)
{
    int64x2_t __s1_0 = __s1.val[0];
    int64x2_t __s1_1 = __s1.val[1];
    int64x2_t __s1_2 = __s1.val[2];
    int64x2_t __s1_3 = __s1.val[3];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.2d, v17.2d, v18.2d, v19.2d }, [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
}

__CCC_NEON_FN void
vst4q_s8(int8_t *__s0, int8x16x4_t __s1)
{
    int8x16_t __s1_0 = __s1.val[0];
    int8x16_t __s1_1 = __s1.val[1];
    int8x16_t __s1_2 = __s1.val[2];
    int8x16_t __s1_3 = __s1.val[3];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.16b, v17.16b, v18.16b, v19.16b }, [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
}

__CCC_NEON_FN void
vst4q_u16(uint16_t *__s0, uint16x8x4_t __s1)
{
    uint16x8_t __s1_0 = __s1.val[0];
    uint16x8_t __s1_1 = __s1.val[1];
    uint16x8_t __s1_2 = __s1.val[2];
    uint16x8_t __s1_3 = __s1.val[3];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.8h, v17.8h, v18.8h, v19.8h }, [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
}

__CCC_NEON_FN void
vst4q_u32(uint32_t *__s0, uint32x4x4_t __s1)
{
    uint32x4_t __s1_0 = __s1.val[0];
    uint32x4_t __s1_1 = __s1.val[1];
    uint32x4_t __s1_2 = __s1.val[2];
    uint32x4_t __s1_3 = __s1.val[3];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.4s, v17.4s, v18.4s, v19.4s }, [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
}

__CCC_NEON_FN void
vst4q_u64(uint64_t *__s0, uint64x2x4_t __s1)
{
    uint64x2_t __s1_0 = __s1.val[0];
    uint64x2_t __s1_1 = __s1.val[1];
    uint64x2_t __s1_2 = __s1.val[2];
    uint64x2_t __s1_3 = __s1.val[3];
    __asm__ __volatile__("mov v16.16b, %0.16b\n\tmov v17.16b, %1.16b\n\tmov v18.16b, %2.16b\n\tmov v19.16b, %3.16b\n\tst4 { v16.2d, v17.2d, v18.2d, v19.2d }, [%4]" :  : "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "r"(__s0) : "v16", "v17", "v18", "v19", "memory");
}

__CCC_NEON_FN int64_t
vsubd_s64(int64_t __s0, int64_t __s1)
{
    unsigned long long __ret;
    __asm__("sub %0, %1, %2" : "=r"(__ret) : "r"(__s0), "r"(__s1));
    return (int64_t)__ret;
}

__CCC_NEON_FN uint64_t
vsubd_u64(uint64_t __s0, uint64_t __s1)
{
    unsigned long long __ret;
    __asm__("sub %0, %1, %2" : "=r"(__ret) : "r"(__s0), "r"(__s1));
    return (uint64_t)__ret;
}

__CCC_NEON_FN int8x16_t
vsubhn_high_s16(int8x8_t __s0, int16x8_t __s1, int16x8_t __s2)
{
    int8x16_t __ret;
    __asm__("fmov %d0, %d1\n\tsubhn2 %0.16b, %2.8h, %3.8h" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vsubhn_high_s32(int16x4_t __s0, int32x4_t __s1, int32x4_t __s2)
{
    int16x8_t __ret;
    __asm__("fmov %d0, %d1\n\tsubhn2 %0.8h, %2.4s, %3.4s" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vsubhn_high_s64(int32x2_t __s0, int64x2_t __s1, int64x2_t __s2)
{
    int32x4_t __ret;
    __asm__("fmov %d0, %d1\n\tsubhn2 %0.4s, %2.2d, %3.2d" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vsubhn_high_u16(uint8x8_t __s0, uint16x8_t __s1, uint16x8_t __s2)
{
    uint8x16_t __ret;
    __asm__("fmov %d0, %d1\n\tsubhn2 %0.16b, %2.8h, %3.8h" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vsubhn_high_u32(uint16x4_t __s0, uint32x4_t __s1, uint32x4_t __s2)
{
    uint16x8_t __ret;
    __asm__("fmov %d0, %d1\n\tsubhn2 %0.8h, %2.4s, %3.4s" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vsubhn_high_u64(uint32x2_t __s0, uint64x2_t __s1, uint64x2_t __s2)
{
    uint32x4_t __ret;
    __asm__("fmov %d0, %d1\n\tsubhn2 %0.4s, %2.2d, %3.2d" : "=&w"(__ret) : "w"(__s0), "w"(__s1), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vsubhn_s16(int16x8_t __s0, int16x8_t __s1)
{
    int8x8_t __ret;
    __asm__("subhn %0.8b, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vsubhn_s32(int32x4_t __s0, int32x4_t __s1)
{
    int16x4_t __ret;
    __asm__("subhn %0.4h, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vsubhn_s64(int64x2_t __s0, int64x2_t __s1)
{
    int32x2_t __ret;
    __asm__("subhn %0.2s, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vsubhn_u16(uint16x8_t __s0, uint16x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("subhn %0.8b, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vsubhn_u32(uint32x4_t __s0, uint32x4_t __s1)
{
    uint16x4_t __ret;
    __asm__("subhn %0.4h, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vsubhn_u64(uint64x2_t __s0, uint64x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("subhn %0.2s, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vsubl_high_s16(int16x8_t __s0, int16x8_t __s1)
{
    int32x4_t __ret;
    __asm__("ssubl2 %0.4s, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vsubl_high_s32(int32x4_t __s0, int32x4_t __s1)
{
    int64x2_t __ret;
    __asm__("ssubl2 %0.2d, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vsubl_high_s8(int8x16_t __s0, int8x16_t __s1)
{
    int16x8_t __ret;
    __asm__("ssubl2 %0.8h, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vsubl_high_u16(uint16x8_t __s0, uint16x8_t __s1)
{
    uint32x4_t __ret;
    __asm__("usubl2 %0.4s, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vsubl_high_u32(uint32x4_t __s0, uint32x4_t __s1)
{
    uint64x2_t __ret;
    __asm__("usubl2 %0.2d, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vsubl_high_u8(uint8x16_t __s0, uint8x16_t __s1)
{
    uint16x8_t __ret;
    __asm__("usubl2 %0.8h, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vsubl_s16(int16x4_t __s0, int16x4_t __s1)
{
    int32x4_t __ret;
    __asm__("ssubl %0.4s, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vsubl_s32(int32x2_t __s0, int32x2_t __s1)
{
    int64x2_t __ret;
    __asm__("ssubl %0.2d, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vsubl_s8(int8x8_t __s0, int8x8_t __s1)
{
    int16x8_t __ret;
    __asm__("ssubl %0.8h, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vsubl_u16(uint16x4_t __s0, uint16x4_t __s1)
{
    uint32x4_t __ret;
    __asm__("usubl %0.4s, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vsubl_u32(uint32x2_t __s0, uint32x2_t __s1)
{
    uint64x2_t __ret;
    __asm__("usubl %0.2d, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vsubl_u8(uint8x8_t __s0, uint8x8_t __s1)
{
    uint16x8_t __ret;
    __asm__("usubl %0.8h, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vsubw_high_s16(int32x4_t __s0, int16x8_t __s1)
{
    int32x4_t __ret;
    __asm__("ssubw2 %0.4s, %1.4s, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vsubw_high_s32(int64x2_t __s0, int32x4_t __s1)
{
    int64x2_t __ret;
    __asm__("ssubw2 %0.2d, %1.2d, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vsubw_high_s8(int16x8_t __s0, int8x16_t __s1)
{
    int16x8_t __ret;
    __asm__("ssubw2 %0.8h, %1.8h, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vsubw_high_u16(uint32x4_t __s0, uint16x8_t __s1)
{
    uint32x4_t __ret;
    __asm__("usubw2 %0.4s, %1.4s, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vsubw_high_u32(uint64x2_t __s0, uint32x4_t __s1)
{
    uint64x2_t __ret;
    __asm__("usubw2 %0.2d, %1.2d, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vsubw_high_u8(uint16x8_t __s0, uint8x16_t __s1)
{
    uint16x8_t __ret;
    __asm__("usubw2 %0.8h, %1.8h, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vsubw_s16(int32x4_t __s0, int16x4_t __s1)
{
    int32x4_t __ret;
    __asm__("ssubw %0.4s, %1.4s, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vsubw_s32(int64x2_t __s0, int32x2_t __s1)
{
    int64x2_t __ret;
    __asm__("ssubw %0.2d, %1.2d, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vsubw_s8(int16x8_t __s0, int8x8_t __s1)
{
    int16x8_t __ret;
    __asm__("ssubw %0.8h, %1.8h, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x4_t
vsubw_u16(uint32x4_t __s0, uint16x4_t __s1)
{
    uint32x4_t __ret;
    __asm__("usubw %0.4s, %1.4s, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vsubw_u32(uint64x2_t __s0, uint32x2_t __s1)
{
    uint64x2_t __ret;
    __asm__("usubw %0.2d, %1.2d, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x8_t
vsubw_u8(uint16x8_t __s0, uint8x8_t __s1)
{
    uint16x8_t __ret;
    __asm__("usubw %0.8h, %1.8h, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vtbl1_p8(poly8x8_t __s0, uint8x8_t __s1)
{
    poly8x8_t __ret;
    __asm__("movi %0.2d, #0\n\tmov %1.d[1], %0.d[0]\n\ttbl %0.8b, { %1.16b }, %2.8b" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vtbl1_s8(int8x8_t __s0, int8x8_t __s1)
{
    int8x8_t __ret;
    __asm__("movi %0.2d, #0\n\tmov %1.d[1], %0.d[0]\n\ttbl %0.8b, { %1.16b }, %2.8b" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vtbl1_u8(uint8x8_t __s0, uint8x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("movi %0.2d, #0\n\tmov %1.d[1], %0.d[0]\n\ttbl %0.8b, { %1.16b }, %2.8b" : "=&w"(__ret), "+&w"(__s0) : "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vtbl2_p8(poly8x8x2_t __s0, uint8x8_t __s1)
{
    poly8x8_t __ret;
    poly8x8_t __s0_0 = __s0.val[0];
    poly8x8_t __s0_1 = __s0.val[1];
    __asm__("mov %1.d[1], %2.d[0]\n\ttbl %0.8b, { %1.16b }, %3.8b" : "=&w"(__ret), "+&w"(__s0_0) : "w"(__s0_1), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vtbl2_s8(int8x8x2_t __s0, int8x8_t __s1)
{
    int8x8_t __ret;
    int8x8_t __s0_0 = __s0.val[0];
    int8x8_t __s0_1 = __s0.val[1];
    __asm__("mov %1.d[1], %2.d[0]\n\ttbl %0.8b, { %1.16b }, %3.8b" : "=&w"(__ret), "+&w"(__s0_0) : "w"(__s0_1), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vtbl3_p8(poly8x8x3_t __s0, uint8x8_t __s1)
{
    poly8x8_t __ret;
    poly8x8_t __s0_0 = __s0.val[0];
    poly8x8_t __s0_1 = __s0.val[1];
    poly8x8_t __s0_2 = __s0.val[2];
    __asm__("fmov d17, %d3\n\tfmov d16, %d1\n\tmov v16.d[1], %2.d[0]\n\tmovi %0.2d, #0\n\tmov v17.d[1], %0.d[0]\n\ttbl %0.8b, { v16.16b, v17.16b }, %4.8b" : "=&w"(__ret) : "w"(__s0_0), "w"(__s0_1), "w"(__s0_2), "w"(__s1) : "v16", "v17");
    return __ret;
}

__CCC_NEON_FN int8x8_t
vtbl3_s8(int8x8x3_t __s0, int8x8_t __s1)
{
    int8x8_t __ret;
    int8x8_t __s0_0 = __s0.val[0];
    int8x8_t __s0_1 = __s0.val[1];
    int8x8_t __s0_2 = __s0.val[2];
    __asm__("fmov d17, %d3\n\tfmov d16, %d1\n\tmov v16.d[1], %2.d[0]\n\tmovi %0.2d, #0\n\tmov v17.d[1], %0.d[0]\n\ttbl %0.8b, { v16.16b, v17.16b }, %4.8b" : "=&w"(__ret) : "w"(__s0_0), "w"(__s0_1), "w"(__s0_2), "w"(__s1) : "v16", "v17");
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vtbl3_u8(uint8x8x3_t __s0, uint8x8_t __s1)
{
    uint8x8_t __ret;
    uint8x8_t __s0_0 = __s0.val[0];
    uint8x8_t __s0_1 = __s0.val[1];
    uint8x8_t __s0_2 = __s0.val[2];
    __asm__("fmov d17, %d3\n\tfmov d16, %d1\n\tmov v16.d[1], %2.d[0]\n\tmovi %0.2d, #0\n\tmov v17.d[1], %0.d[0]\n\ttbl %0.8b, { v16.16b, v17.16b }, %4.8b" : "=&w"(__ret) : "w"(__s0_0), "w"(__s0_1), "w"(__s0_2), "w"(__s1) : "v16", "v17");
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vtbl4_p8(poly8x8x4_t __s0, uint8x8_t __s1)
{
    poly8x8_t __ret;
    poly8x8_t __s0_0 = __s0.val[0];
    poly8x8_t __s0_1 = __s0.val[1];
    poly8x8_t __s0_2 = __s0.val[2];
    poly8x8_t __s0_3 = __s0.val[3];
    __asm__("fmov d17, %d3\n\tfmov d16, %d1\n\tmov v16.d[1], %2.d[0]\n\tmov v17.d[1], %4.d[0]\n\ttbl %0.8b, { v16.16b, v17.16b }, %5.8b" : "=&w"(__ret) : "w"(__s0_0), "w"(__s0_1), "w"(__s0_2), "w"(__s0_3), "w"(__s1) : "v16", "v17");
    return __ret;
}

__CCC_NEON_FN int8x8_t
vtbl4_s8(int8x8x4_t __s0, int8x8_t __s1)
{
    int8x8_t __ret;
    int8x8_t __s0_0 = __s0.val[0];
    int8x8_t __s0_1 = __s0.val[1];
    int8x8_t __s0_2 = __s0.val[2];
    int8x8_t __s0_3 = __s0.val[3];
    __asm__("fmov d17, %d3\n\tfmov d16, %d1\n\tmov v16.d[1], %2.d[0]\n\tmov v17.d[1], %4.d[0]\n\ttbl %0.8b, { v16.16b, v17.16b }, %5.8b" : "=&w"(__ret) : "w"(__s0_0), "w"(__s0_1), "w"(__s0_2), "w"(__s0_3), "w"(__s1) : "v16", "v17");
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vtbl4_u8(uint8x8x4_t __s0, uint8x8_t __s1)
{
    uint8x8_t __ret;
    uint8x8_t __s0_0 = __s0.val[0];
    uint8x8_t __s0_1 = __s0.val[1];
    uint8x8_t __s0_2 = __s0.val[2];
    uint8x8_t __s0_3 = __s0.val[3];
    __asm__("fmov d17, %d3\n\tfmov d16, %d1\n\tmov v16.d[1], %2.d[0]\n\tmov v17.d[1], %4.d[0]\n\ttbl %0.8b, { v16.16b, v17.16b }, %5.8b" : "=&w"(__ret) : "w"(__s0_0), "w"(__s0_1), "w"(__s0_2), "w"(__s0_3), "w"(__s1) : "v16", "v17");
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vtbx1_p8(poly8x8_t __s0, poly8x8_t __s1, uint8x8_t __s2)
{
    poly8x8_t __ret;
    __asm__("movi %0.2d, #0\n\tmov %1.d[1], %0.d[0]\n\ttbl %0.8b, { %1.16b }, %3.8b\n\tmovi %1.8b, #7\n\tcmhi %1.8b, %3.8b, %1.8b\n\tbit %0.8b, %2.8b, %1.8b" : "=&w"(__ret), "+&w"(__s1) : "w"(__s0), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vtbx1_s8(int8x8_t __s0, int8x8_t __s1, int8x8_t __s2)
{
    int8x8_t __ret;
    __asm__("movi %0.2d, #0\n\tmov %1.d[1], %0.d[0]\n\ttbl %0.8b, { %1.16b }, %3.8b\n\tmovi %1.8b, #7\n\tcmhi %1.8b, %3.8b, %1.8b\n\tbit %0.8b, %2.8b, %1.8b" : "=&w"(__ret), "+&w"(__s1) : "w"(__s0), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vtbx1_u8(uint8x8_t __s0, uint8x8_t __s1, uint8x8_t __s2)
{
    uint8x8_t __ret;
    __asm__("movi %0.2d, #0\n\tmov %1.d[1], %0.d[0]\n\ttbl %0.8b, { %1.16b }, %3.8b\n\tmovi %1.8b, #7\n\tcmhi %1.8b, %3.8b, %1.8b\n\tbit %0.8b, %2.8b, %1.8b" : "=&w"(__ret), "+&w"(__s1) : "w"(__s0), "w"(__s2));
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vtbx2_p8(poly8x8_t __s0, poly8x8x2_t __s1, uint8x8_t __s2)
{
    poly8x8_t __s1_0 = __s1.val[0];
    poly8x8_t __s1_1 = __s1.val[1];
    __asm__("mov %1.d[1], %2.d[0]\n\ttbx %0.8b, { %1.16b }, %3.8b" : "+&w"(__s0), "+&w"(__s1_0) : "w"(__s1_1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN int8x8_t
vtbx2_s8(int8x8_t __s0, int8x8x2_t __s1, int8x8_t __s2)
{
    int8x8_t __s1_0 = __s1.val[0];
    int8x8_t __s1_1 = __s1.val[1];
    __asm__("mov %1.d[1], %2.d[0]\n\ttbx %0.8b, { %1.16b }, %3.8b" : "+&w"(__s0), "+&w"(__s1_0) : "w"(__s1_1), "w"(__s2));
    return __s0;
}

__CCC_NEON_FN poly8x8_t
vtbx3_p8(poly8x8_t __s0, poly8x8x3_t __s1, uint8x8_t __s2)
{
    poly8x8_t __ret;
    poly8x8_t __s1_0 = __s1.val[0];
    poly8x8_t __s1_1 = __s1.val[1];
    poly8x8_t __s1_2 = __s1.val[2];
    __asm__("fmov d17, %d4\n\tfmov d16, %d1\n\tmovi %0.2d, #0\n\tmov v16.d[1], %3.d[0]\n\tmov v17.d[1], %0.d[0]\n\ttbl %0.8b, { v16.16b, v17.16b }, %5.8b\n\tmovi %1.8b, #23\n\tcmhi %1.8b, %5.8b, %1.8b\n\tbit %0.8b, %2.8b, %1.8b" : "=&w"(__ret), "+&w"(__s1_0) : "w"(__s0), "w"(__s1_1), "w"(__s1_2), "w"(__s2) : "v16", "v17");
    return __ret;
}

__CCC_NEON_FN int8x8_t
vtbx3_s8(int8x8_t __s0, int8x8x3_t __s1, int8x8_t __s2)
{
    int8x8_t __ret;
    int8x8_t __s1_0 = __s1.val[0];
    int8x8_t __s1_1 = __s1.val[1];
    int8x8_t __s1_2 = __s1.val[2];
    __asm__("fmov d17, %d4\n\tfmov d16, %d1\n\tmovi %0.2d, #0\n\tmov v16.d[1], %3.d[0]\n\tmov v17.d[1], %0.d[0]\n\ttbl %0.8b, { v16.16b, v17.16b }, %5.8b\n\tmovi %1.8b, #23\n\tcmhi %1.8b, %5.8b, %1.8b\n\tbit %0.8b, %2.8b, %1.8b" : "=&w"(__ret), "+&w"(__s1_0) : "w"(__s0), "w"(__s1_1), "w"(__s1_2), "w"(__s2) : "v16", "v17");
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vtbx3_u8(uint8x8_t __s0, uint8x8x3_t __s1, uint8x8_t __s2)
{
    uint8x8_t __ret;
    uint8x8_t __s1_0 = __s1.val[0];
    uint8x8_t __s1_1 = __s1.val[1];
    uint8x8_t __s1_2 = __s1.val[2];
    __asm__("fmov d17, %d4\n\tfmov d16, %d1\n\tmovi %0.2d, #0\n\tmov v16.d[1], %3.d[0]\n\tmov v17.d[1], %0.d[0]\n\ttbl %0.8b, { v16.16b, v17.16b }, %5.8b\n\tmovi %1.8b, #23\n\tcmhi %1.8b, %5.8b, %1.8b\n\tbit %0.8b, %2.8b, %1.8b" : "=&w"(__ret), "+&w"(__s1_0) : "w"(__s0), "w"(__s1_1), "w"(__s1_2), "w"(__s2) : "v16", "v17");
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vtbx4_p8(poly8x8_t __s0, poly8x8x4_t __s1, uint8x8_t __s2)
{
    poly8x8_t __ret;
    poly8x8_t __s1_0 = __s1.val[0];
    poly8x8_t __s1_1 = __s1.val[1];
    poly8x8_t __s1_2 = __s1.val[2];
    poly8x8_t __s1_3 = __s1.val[3];
    __asm__("fmov d17, %d4\n\tfmov d16, %d2\n\tfmov %d0, %d1\n\tmov v16.d[1], %3.d[0]\n\tmov v17.d[1], %5.d[0]\n\ttbx %0.8b, { v16.16b, v17.16b }, %6.8b" : "=&w"(__ret) : "w"(__s0), "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "w"(__s2) : "v16", "v17");
    return __ret;
}

__CCC_NEON_FN int8x8_t
vtbx4_s8(int8x8_t __s0, int8x8x4_t __s1, int8x8_t __s2)
{
    int8x8_t __ret;
    int8x8_t __s1_0 = __s1.val[0];
    int8x8_t __s1_1 = __s1.val[1];
    int8x8_t __s1_2 = __s1.val[2];
    int8x8_t __s1_3 = __s1.val[3];
    __asm__("fmov d17, %d4\n\tfmov d16, %d2\n\tfmov %d0, %d1\n\tmov v16.d[1], %3.d[0]\n\tmov v17.d[1], %5.d[0]\n\ttbx %0.8b, { v16.16b, v17.16b }, %6.8b" : "=&w"(__ret) : "w"(__s0), "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "w"(__s2) : "v16", "v17");
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vtbx4_u8(uint8x8_t __s0, uint8x8x4_t __s1, uint8x8_t __s2)
{
    uint8x8_t __ret;
    uint8x8_t __s1_0 = __s1.val[0];
    uint8x8_t __s1_1 = __s1.val[1];
    uint8x8_t __s1_2 = __s1.val[2];
    uint8x8_t __s1_3 = __s1.val[3];
    __asm__("fmov d17, %d4\n\tfmov d16, %d2\n\tfmov %d0, %d1\n\tmov v16.d[1], %3.d[0]\n\tmov v17.d[1], %5.d[0]\n\ttbx %0.8b, { v16.16b, v17.16b }, %6.8b" : "=&w"(__ret) : "w"(__s0), "w"(__s1_0), "w"(__s1_1), "w"(__s1_2), "w"(__s1_3), "w"(__s2) : "v16", "v17");
    return __ret;
}

__CCC_NEON_FN poly16x4_t
vtrn1_p16(poly16x4_t __s0, poly16x4_t __s1)
{
    poly16x4_t __ret;
    __asm__("trn1 %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vtrn1_p8(poly8x8_t __s0, poly8x8_t __s1)
{
    poly8x8_t __ret;
    __asm__("trn1 %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vtrn1q_f64(float64x2_t __s0, float64x2_t __s1)
{
    float64x2_t __ret;
    __asm__("zip1 %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly16x8_t
vtrn1q_p16(poly16x8_t __s0, poly16x8_t __s1)
{
    poly16x8_t __ret;
    __asm__("trn1 %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly8x16_t
vtrn1q_p8(poly8x16_t __s0, poly8x16_t __s1)
{
    poly8x16_t __ret;
    __asm__("trn1 %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vtrn1q_s64(int64x2_t __s0, int64x2_t __s1)
{
    int64x2_t __ret;
    __asm__("zip1 %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vtrn1q_u64(uint64x2_t __s0, uint64x2_t __s1)
{
    uint64x2_t __ret;
    __asm__("zip1 %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly16x4_t
vtrn2_p16(poly16x4_t __s0, poly16x4_t __s1)
{
    poly16x4_t __ret;
    __asm__("trn2 %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vtrn2_p8(poly8x8_t __s0, poly8x8_t __s1)
{
    poly8x8_t __ret;
    __asm__("trn2 %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vtrn2q_f64(float64x2_t __s0, float64x2_t __s1)
{
    float64x2_t __ret;
    __asm__("zip2 %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly16x8_t
vtrn2q_p16(poly16x8_t __s0, poly16x8_t __s1)
{
    poly16x8_t __ret;
    __asm__("trn2 %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly8x16_t
vtrn2q_p8(poly8x16_t __s0, poly8x16_t __s1)
{
    poly8x16_t __ret;
    __asm__("trn2 %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vtrn2q_s64(int64x2_t __s0, int64x2_t __s1)
{
    int64x2_t __ret;
    __asm__("zip2 %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vtrn2q_u64(uint64x2_t __s0, uint64x2_t __s1)
{
    uint64x2_t __ret;
    __asm__("zip2 %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly16x4x2_t
vtrn_p16(poly16x4_t __s0, poly16x4_t __s1)
{
    poly16x4x2_t __ret;
    poly16x4_t __ret_0;
    poly16x4_t __ret_1;
    __asm__("trn1 %0.4h, %2.4h, %3.4h\n\ttrn2 %1.4h, %2.4h, %3.4h" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN poly8x8x2_t
vtrn_p8(poly8x8_t __s0, poly8x8_t __s1)
{
    poly8x8x2_t __ret;
    poly8x8_t __ret_0;
    poly8x8_t __ret_1;
    __asm__("trn1 %0.8b, %2.8b, %3.8b\n\ttrn2 %1.8b, %2.8b, %3.8b" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN poly16x8x2_t
vtrnq_p16(poly16x8_t __s0, poly16x8_t __s1)
{
    poly16x8x2_t __ret;
    poly16x8_t __ret_0;
    poly16x8_t __ret_1;
    __asm__("trn1 %0.8h, %2.8h, %3.8h\n\ttrn2 %1.8h, %2.8h, %3.8h" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN poly8x16x2_t
vtrnq_p8(poly8x16_t __s0, poly8x16_t __s1)
{
    poly8x16x2_t __ret;
    poly8x16_t __ret_0;
    poly8x16_t __ret_1;
    __asm__("trn1 %0.16b, %2.16b, %3.16b\n\ttrn2 %1.16b, %2.16b, %3.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vtst_p16(poly16x4_t __s0, poly16x4_t __s1)
{
    uint16x4_t __ret;
    __asm__("cmtst %0.4h, %2.4h, %1.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vtst_p8(poly8x8_t __s0, poly8x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("cmtst %0.8b, %2.8b, %1.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64_t
vtstd_s64(int64_t __s0, int64_t __s1)
{
    unsigned long long __ret;
    __asm__("tst %1, %2\n\tcsetm %0, ne" : "=&r"(__ret), "+&r"(__s1) : "r"(__s0) : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint64_t
vtstd_u64(uint64_t __s0, uint64_t __s1)
{
    unsigned long long __ret;
    __asm__("tst %1, %2\n\tcsetm %0, ne" : "=&r"(__ret), "+&r"(__s1) : "r"(__s0) : "cc");
    return (uint64_t)__ret;
}

__CCC_NEON_FN uint16x8_t
vtstq_p16(poly16x8_t __s0, poly16x8_t __s1)
{
    uint16x8_t __ret;
    __asm__("cmtst %0.8h, %2.8h, %1.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vtstq_p8(poly8x16_t __s0, poly8x16_t __s1)
{
    uint8x16_t __ret;
    __asm__("cmtst %0.16b, %2.16b, %1.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vuqadd_s16(int16x4_t __s0, uint16x4_t __s1)
{
    __asm__("suqadd %0.4h, %1.4h" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN int32x2_t
vuqadd_s32(int32x2_t __s0, uint32x2_t __s1)
{
    __asm__("suqadd %0.2s, %1.2s" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN int64x1_t
vuqadd_s64(int64x1_t __s0, uint64x1_t __s1)
{
    __asm__("suqadd %d0, %d1" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN int8x8_t
vuqadd_s8(int8x8_t __s0, uint8x8_t __s1)
{
    __asm__("suqadd %0.8b, %1.8b" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN int8_t
vuqaddb_s8(int8_t __s0, uint8_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tsuqadd %b1, %b2\n\tsmov %w0, %1.b[0]" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (int8_t)__ret;
}

__CCC_NEON_FN int64_t
vuqaddd_s64(int64_t __s0, uint64_t __s1)
{
    unsigned long long __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %d1, %3\n\tfmov %d2, %4\n\tsuqadd %d1, %d2\n\tfmov %0, %d1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__s0), "r"(__s1));
    return (int64_t)__ret;
}

__CCC_NEON_FN int16_t
vuqaddh_s16(int16_t __s0, uint16_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tsuqadd %h1, %h2\n\tsmov %w0, %1.h[0]" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (int16_t)__ret;
}

__CCC_NEON_FN int16x8_t
vuqaddq_s16(int16x8_t __s0, uint16x8_t __s1)
{
    __asm__("suqadd %0.8h, %1.8h" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN int32x4_t
vuqaddq_s32(int32x4_t __s0, uint32x4_t __s1)
{
    __asm__("suqadd %0.4s, %1.4s" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN int64x2_t
vuqaddq_s64(int64x2_t __s0, uint64x2_t __s1)
{
    __asm__("suqadd %0.2d, %1.2d" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN int8x16_t
vuqaddq_s8(int8x16_t __s0, uint8x16_t __s1)
{
    __asm__("suqadd %0.16b, %1.16b" : "+w"(__s0) : "w"(__s1));
    return __s0;
}

__CCC_NEON_FN int32_t
vuqadds_s32(int32_t __s0, uint32_t __s1)
{
    int __w0 = __s0;
    int __w1 = __s1;
    int __ret;
    float64x2_t __t0;
    float64x2_t __t1;
    __asm__("fmov %s1, %w3\n\tfmov %s2, %w4\n\tsuqadd %s1, %s2\n\tfmov %w0, %s1" : "=&r"(__ret), "=&w"(__t0), "=&w"(__t1) : "r"(__w0), "r"(__w1));
    return (int32_t)__ret;
}

__CCC_NEON_FN float32x2_t
vuzp1_f32(float32x2_t __s0, float32x2_t __s1)
{
    float32x2_t __ret;
    __asm__("zip1 %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly16x4_t
vuzp1_p16(poly16x4_t __s0, poly16x4_t __s1)
{
    poly16x4_t __ret;
    __asm__("uzp1 %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vuzp1_p8(poly8x8_t __s0, poly8x8_t __s1)
{
    poly8x8_t __ret;
    __asm__("uzp1 %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vuzp1_s16(int16x4_t __s0, int16x4_t __s1)
{
    int16x4_t __ret;
    __asm__("uzp1 %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vuzp1_s32(int32x2_t __s0, int32x2_t __s1)
{
    int32x2_t __ret;
    __asm__("zip1 %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vuzp1_s8(int8x8_t __s0, int8x8_t __s1)
{
    int8x8_t __ret;
    __asm__("uzp1 %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vuzp1_u16(uint16x4_t __s0, uint16x4_t __s1)
{
    uint16x4_t __ret;
    __asm__("uzp1 %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vuzp1_u32(uint32x2_t __s0, uint32x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("zip1 %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vuzp1_u8(uint8x8_t __s0, uint8x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("uzp1 %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vuzp1q_f32(float32x4_t __s0, float32x4_t __s1)
{
    float32x4_t __ret;
    __asm__("uzp1 %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vuzp1q_f64(float64x2_t __s0, float64x2_t __s1)
{
    float64x2_t __ret;
    __asm__("zip1 %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly16x8_t
vuzp1q_p16(poly16x8_t __s0, poly16x8_t __s1)
{
    poly16x8_t __ret;
    __asm__("uzp1 %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly8x16_t
vuzp1q_p8(poly8x16_t __s0, poly8x16_t __s1)
{
    poly8x16_t __ret;
    __asm__("uzp1 %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vuzp1q_s16(int16x8_t __s0, int16x8_t __s1)
{
    int16x8_t __ret;
    __asm__("uzp1 %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vuzp1q_s32(int32x4_t __s0, int32x4_t __s1)
{
    int32x4_t __ret;
    __asm__("uzp1 %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vuzp1q_s64(int64x2_t __s0, int64x2_t __s1)
{
    int64x2_t __ret;
    __asm__("zip1 %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vuzp1q_s8(int8x16_t __s0, int8x16_t __s1)
{
    int8x16_t __ret;
    __asm__("uzp1 %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vuzp1q_u64(uint64x2_t __s0, uint64x2_t __s1)
{
    uint64x2_t __ret;
    __asm__("zip1 %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32x2_t
vuzp2_f32(float32x2_t __s0, float32x2_t __s1)
{
    float32x2_t __ret;
    __asm__("zip2 %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly16x4_t
vuzp2_p16(poly16x4_t __s0, poly16x4_t __s1)
{
    poly16x4_t __ret;
    __asm__("uzp2 %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vuzp2_p8(poly8x8_t __s0, poly8x8_t __s1)
{
    poly8x8_t __ret;
    __asm__("uzp2 %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vuzp2_s16(int16x4_t __s0, int16x4_t __s1)
{
    int16x4_t __ret;
    __asm__("uzp2 %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vuzp2_s32(int32x2_t __s0, int32x2_t __s1)
{
    int32x2_t __ret;
    __asm__("zip2 %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vuzp2_s8(int8x8_t __s0, int8x8_t __s1)
{
    int8x8_t __ret;
    __asm__("uzp2 %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vuzp2_u16(uint16x4_t __s0, uint16x4_t __s1)
{
    uint16x4_t __ret;
    __asm__("uzp2 %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vuzp2_u32(uint32x2_t __s0, uint32x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("zip2 %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vuzp2_u8(uint8x8_t __s0, uint8x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("uzp2 %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vuzp2q_f32(float32x4_t __s0, float32x4_t __s1)
{
    float32x4_t __ret;
    __asm__("uzp2 %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vuzp2q_f64(float64x2_t __s0, float64x2_t __s1)
{
    float64x2_t __ret;
    __asm__("zip2 %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly16x8_t
vuzp2q_p16(poly16x8_t __s0, poly16x8_t __s1)
{
    poly16x8_t __ret;
    __asm__("uzp2 %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly8x16_t
vuzp2q_p8(poly8x16_t __s0, poly8x16_t __s1)
{
    poly8x16_t __ret;
    __asm__("uzp2 %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vuzp2q_s16(int16x8_t __s0, int16x8_t __s1)
{
    int16x8_t __ret;
    __asm__("uzp2 %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vuzp2q_s32(int32x4_t __s0, int32x4_t __s1)
{
    int32x4_t __ret;
    __asm__("uzp2 %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vuzp2q_s64(int64x2_t __s0, int64x2_t __s1)
{
    int64x2_t __ret;
    __asm__("zip2 %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vuzp2q_s8(int8x16_t __s0, int8x16_t __s1)
{
    int8x16_t __ret;
    __asm__("uzp2 %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vuzp2q_u64(uint64x2_t __s0, uint64x2_t __s1)
{
    uint64x2_t __ret;
    __asm__("zip2 %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32x2x2_t
vuzp_f32(float32x2_t __s0, float32x2_t __s1)
{
    float32x2x2_t __ret;
    float32x2_t __ret_0;
    float32x2_t __ret_1;
    __asm__("zip1 %0.2s, %2.2s, %3.2s\n\tzip2 %1.2s, %2.2s, %3.2s" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN poly16x4x2_t
vuzp_p16(poly16x4_t __s0, poly16x4_t __s1)
{
    poly16x4x2_t __ret;
    poly16x4_t __ret_0;
    poly16x4_t __ret_1;
    __asm__("uzp1 %0.4h, %2.4h, %3.4h\n\tuzp2 %1.4h, %2.4h, %3.4h" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN poly8x8x2_t
vuzp_p8(poly8x8_t __s0, poly8x8_t __s1)
{
    poly8x8x2_t __ret;
    poly8x8_t __ret_0;
    poly8x8_t __ret_1;
    __asm__("uzp1 %0.8b, %2.8b, %3.8b\n\tuzp2 %1.8b, %2.8b, %3.8b" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN int16x4x2_t
vuzp_s16(int16x4_t __s0, int16x4_t __s1)
{
    int16x4x2_t __ret;
    int16x4_t __ret_0;
    int16x4_t __ret_1;
    __asm__("uzp1 %0.4h, %2.4h, %3.4h\n\tuzp2 %1.4h, %2.4h, %3.4h" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN int32x2x2_t
vuzp_s32(int32x2_t __s0, int32x2_t __s1)
{
    int32x2x2_t __ret;
    int32x2_t __ret_0;
    int32x2_t __ret_1;
    __asm__("zip1 %0.2s, %2.2s, %3.2s\n\tzip2 %1.2s, %2.2s, %3.2s" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN int8x8x2_t
vuzp_s8(int8x8_t __s0, int8x8_t __s1)
{
    int8x8x2_t __ret;
    int8x8_t __ret_0;
    int8x8_t __ret_1;
    __asm__("uzp1 %0.8b, %2.8b, %3.8b\n\tuzp2 %1.8b, %2.8b, %3.8b" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN uint16x4x2_t
vuzp_u16(uint16x4_t __s0, uint16x4_t __s1)
{
    uint16x4x2_t __ret;
    uint16x4_t __ret_0;
    uint16x4_t __ret_1;
    __asm__("uzp1 %0.4h, %2.4h, %3.4h\n\tuzp2 %1.4h, %2.4h, %3.4h" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN uint32x2x2_t
vuzp_u32(uint32x2_t __s0, uint32x2_t __s1)
{
    uint32x2x2_t __ret;
    uint32x2_t __ret_0;
    uint32x2_t __ret_1;
    __asm__("zip1 %0.2s, %2.2s, %3.2s\n\tzip2 %1.2s, %2.2s, %3.2s" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN uint8x8x2_t
vuzp_u8(uint8x8_t __s0, uint8x8_t __s1)
{
    uint8x8x2_t __ret;
    uint8x8_t __ret_0;
    uint8x8_t __ret_1;
    __asm__("uzp1 %0.8b, %2.8b, %3.8b\n\tuzp2 %1.8b, %2.8b, %3.8b" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN float32x4x2_t
vuzpq_f32(float32x4_t __s0, float32x4_t __s1)
{
    float32x4x2_t __ret;
    float32x4_t __ret_0;
    float32x4_t __ret_1;
    __asm__("uzp1 %0.4s, %2.4s, %3.4s\n\tuzp2 %1.4s, %2.4s, %3.4s" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN poly16x8x2_t
vuzpq_p16(poly16x8_t __s0, poly16x8_t __s1)
{
    poly16x8x2_t __ret;
    poly16x8_t __ret_0;
    poly16x8_t __ret_1;
    __asm__("uzp1 %0.8h, %2.8h, %3.8h\n\tuzp2 %1.8h, %2.8h, %3.8h" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN poly8x16x2_t
vuzpq_p8(poly8x16_t __s0, poly8x16_t __s1)
{
    poly8x16x2_t __ret;
    poly8x16_t __ret_0;
    poly8x16_t __ret_1;
    __asm__("uzp1 %0.16b, %2.16b, %3.16b\n\tuzp2 %1.16b, %2.16b, %3.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN float32x2_t
vzip1_f32(float32x2_t __s0, float32x2_t __s1)
{
    float32x2_t __ret;
    __asm__("zip1 %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly16x4_t
vzip1_p16(poly16x4_t __s0, poly16x4_t __s1)
{
    poly16x4_t __ret;
    __asm__("zip1 %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vzip1_p8(poly8x8_t __s0, poly8x8_t __s1)
{
    poly8x8_t __ret;
    __asm__("zip1 %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vzip1_s16(int16x4_t __s0, int16x4_t __s1)
{
    int16x4_t __ret;
    __asm__("zip1 %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vzip1_s32(int32x2_t __s0, int32x2_t __s1)
{
    int32x2_t __ret;
    __asm__("zip1 %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vzip1_s8(int8x8_t __s0, int8x8_t __s1)
{
    int8x8_t __ret;
    __asm__("zip1 %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vzip1_u16(uint16x4_t __s0, uint16x4_t __s1)
{
    uint16x4_t __ret;
    __asm__("zip1 %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vzip1_u32(uint32x2_t __s0, uint32x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("zip1 %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vzip1_u8(uint8x8_t __s0, uint8x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("zip1 %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vzip1q_f32(float32x4_t __s0, float32x4_t __s1)
{
    float32x4_t __ret;
    __asm__("zip1 %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vzip1q_f64(float64x2_t __s0, float64x2_t __s1)
{
    float64x2_t __ret;
    __asm__("zip1 %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly16x8_t
vzip1q_p16(poly16x8_t __s0, poly16x8_t __s1)
{
    poly16x8_t __ret;
    __asm__("zip1 %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly8x16_t
vzip1q_p8(poly8x16_t __s0, poly8x16_t __s1)
{
    poly8x16_t __ret;
    __asm__("zip1 %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vzip1q_s16(int16x8_t __s0, int16x8_t __s1)
{
    int16x8_t __ret;
    __asm__("zip1 %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vzip1q_s32(int32x4_t __s0, int32x4_t __s1)
{
    int32x4_t __ret;
    __asm__("zip1 %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vzip1q_s64(int64x2_t __s0, int64x2_t __s1)
{
    int64x2_t __ret;
    __asm__("zip1 %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vzip1q_s8(int8x16_t __s0, int8x16_t __s1)
{
    int8x16_t __ret;
    __asm__("zip1 %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vzip1q_u64(uint64x2_t __s0, uint64x2_t __s1)
{
    uint64x2_t __ret;
    __asm__("zip1 %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vzip1q_u8(uint8x16_t __s0, uint8x16_t __s1)
{
    uint8x16_t __ret;
    __asm__("zip1 %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32x2_t
vzip2_f32(float32x2_t __s0, float32x2_t __s1)
{
    float32x2_t __ret;
    __asm__("zip2 %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly16x4_t
vzip2_p16(poly16x4_t __s0, poly16x4_t __s1)
{
    poly16x4_t __ret;
    __asm__("zip2 %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly8x8_t
vzip2_p8(poly8x8_t __s0, poly8x8_t __s1)
{
    poly8x8_t __ret;
    __asm__("zip2 %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x4_t
vzip2_s16(int16x4_t __s0, int16x4_t __s1)
{
    int16x4_t __ret;
    __asm__("zip2 %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x2_t
vzip2_s32(int32x2_t __s0, int32x2_t __s1)
{
    int32x2_t __ret;
    __asm__("zip2 %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x8_t
vzip2_s8(int8x8_t __s0, int8x8_t __s1)
{
    int8x8_t __ret;
    __asm__("zip2 %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint16x4_t
vzip2_u16(uint16x4_t __s0, uint16x4_t __s1)
{
    uint16x4_t __ret;
    __asm__("zip2 %0.4h, %1.4h, %2.4h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint32x2_t
vzip2_u32(uint32x2_t __s0, uint32x2_t __s1)
{
    uint32x2_t __ret;
    __asm__("zip2 %0.2s, %1.2s, %2.2s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x8_t
vzip2_u8(uint8x8_t __s0, uint8x8_t __s1)
{
    uint8x8_t __ret;
    __asm__("zip2 %0.8b, %1.8b, %2.8b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32x4_t
vzip2q_f32(float32x4_t __s0, float32x4_t __s1)
{
    float32x4_t __ret;
    __asm__("zip2 %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float64x2_t
vzip2q_f64(float64x2_t __s0, float64x2_t __s1)
{
    float64x2_t __ret;
    __asm__("zip2 %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly16x8_t
vzip2q_p16(poly16x8_t __s0, poly16x8_t __s1)
{
    poly16x8_t __ret;
    __asm__("zip2 %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN poly8x16_t
vzip2q_p8(poly8x16_t __s0, poly8x16_t __s1)
{
    poly8x16_t __ret;
    __asm__("zip2 %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int16x8_t
vzip2q_s16(int16x8_t __s0, int16x8_t __s1)
{
    int16x8_t __ret;
    __asm__("zip2 %0.8h, %1.8h, %2.8h" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int32x4_t
vzip2q_s32(int32x4_t __s0, int32x4_t __s1)
{
    int32x4_t __ret;
    __asm__("zip2 %0.4s, %1.4s, %2.4s" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int64x2_t
vzip2q_s64(int64x2_t __s0, int64x2_t __s1)
{
    int64x2_t __ret;
    __asm__("zip2 %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN int8x16_t
vzip2q_s8(int8x16_t __s0, int8x16_t __s1)
{
    int8x16_t __ret;
    __asm__("zip2 %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint64x2_t
vzip2q_u64(uint64x2_t __s0, uint64x2_t __s1)
{
    uint64x2_t __ret;
    __asm__("zip2 %0.2d, %1.2d, %2.2d" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN uint8x16_t
vzip2q_u8(uint8x16_t __s0, uint8x16_t __s1)
{
    uint8x16_t __ret;
    __asm__("zip2 %0.16b, %1.16b, %2.16b" : "=w"(__ret) : "w"(__s0), "w"(__s1));
    return __ret;
}

__CCC_NEON_FN float32x2x2_t
vzip_f32(float32x2_t __s0, float32x2_t __s1)
{
    float32x2x2_t __ret;
    float32x2_t __ret_0;
    float32x2_t __ret_1;
    __asm__("zip1 %0.2s, %2.2s, %3.2s\n\tzip2 %1.2s, %2.2s, %3.2s" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN poly16x4x2_t
vzip_p16(poly16x4_t __s0, poly16x4_t __s1)
{
    poly16x4x2_t __ret;
    poly16x4_t __ret_0;
    poly16x4_t __ret_1;
    __asm__("zip1 %0.4h, %2.4h, %3.4h\n\tzip2 %1.4h, %2.4h, %3.4h" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN poly8x8x2_t
vzip_p8(poly8x8_t __s0, poly8x8_t __s1)
{
    poly8x8x2_t __ret;
    poly8x8_t __ret_0;
    poly8x8_t __ret_1;
    __asm__("zip1 %0.8b, %2.8b, %3.8b\n\tzip2 %1.8b, %2.8b, %3.8b" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN int16x4x2_t
vzip_s16(int16x4_t __s0, int16x4_t __s1)
{
    int16x4x2_t __ret;
    int16x4_t __ret_0;
    int16x4_t __ret_1;
    __asm__("zip1 %0.4h, %2.4h, %3.4h\n\tzip2 %1.4h, %2.4h, %3.4h" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN int32x2x2_t
vzip_s32(int32x2_t __s0, int32x2_t __s1)
{
    int32x2x2_t __ret;
    int32x2_t __ret_0;
    int32x2_t __ret_1;
    __asm__("zip1 %0.2s, %2.2s, %3.2s\n\tzip2 %1.2s, %2.2s, %3.2s" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN int8x8x2_t
vzip_s8(int8x8_t __s0, int8x8_t __s1)
{
    int8x8x2_t __ret;
    int8x8_t __ret_0;
    int8x8_t __ret_1;
    __asm__("zip1 %0.8b, %2.8b, %3.8b\n\tzip2 %1.8b, %2.8b, %3.8b" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN uint16x4x2_t
vzip_u16(uint16x4_t __s0, uint16x4_t __s1)
{
    uint16x4x2_t __ret;
    uint16x4_t __ret_0;
    uint16x4_t __ret_1;
    __asm__("zip1 %0.4h, %2.4h, %3.4h\n\tzip2 %1.4h, %2.4h, %3.4h" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN uint32x2x2_t
vzip_u32(uint32x2_t __s0, uint32x2_t __s1)
{
    uint32x2x2_t __ret;
    uint32x2_t __ret_0;
    uint32x2_t __ret_1;
    __asm__("zip1 %0.2s, %2.2s, %3.2s\n\tzip2 %1.2s, %2.2s, %3.2s" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN uint8x8x2_t
vzip_u8(uint8x8_t __s0, uint8x8_t __s1)
{
    uint8x8x2_t __ret;
    uint8x8_t __ret_0;
    uint8x8_t __ret_1;
    __asm__("zip1 %0.8b, %2.8b, %3.8b\n\tzip2 %1.8b, %2.8b, %3.8b" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN float32x4x2_t
vzipq_f32(float32x4_t __s0, float32x4_t __s1)
{
    float32x4x2_t __ret;
    float32x4_t __ret_0;
    float32x4_t __ret_1;
    __asm__("zip1 %0.4s, %2.4s, %3.4s\n\tzip2 %1.4s, %2.4s, %3.4s" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN poly16x8x2_t
vzipq_p16(poly16x8_t __s0, poly16x8_t __s1)
{
    poly16x8x2_t __ret;
    poly16x8_t __ret_0;
    poly16x8_t __ret_1;
    __asm__("zip1 %0.8h, %2.8h, %3.8h\n\tzip2 %1.8h, %2.8h, %3.8h" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

__CCC_NEON_FN poly8x16x2_t
vzipq_p8(poly8x16_t __s0, poly8x16_t __s1)
{
    poly8x16x2_t __ret;
    poly8x16_t __ret_0;
    poly8x16_t __ret_1;
    __asm__("zip1 %0.16b, %2.16b, %3.16b\n\tzip2 %1.16b, %2.16b, %3.16b" : "=&w"(__ret_0), "=&w"(__ret_1) : "w"(__s0), "w"(__s1));
    __ret.val[0] = __ret_0;
    __ret.val[1] = __ret_1;
    return __ret;
}

#undef __CCC_NEON_FN

#endif /* _ARM_NEON_H_INCLUDED */
