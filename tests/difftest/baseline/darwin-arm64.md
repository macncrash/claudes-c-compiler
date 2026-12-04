# difftest baseline: darwin-arm64

- date: 2026-12-04
- ccc: `d64b28c4` flags `-O2 -w`
- reference: `Apple clang version 16.0.0 (clang-1600.0.26.6)` flags `-arch arm64 -O0 -w`

| suite | pass | compile_error | asm_error | link_error | crash | timeout | wrong_exit | wrong_output | ref_fail | pass % |
|---|---|---|---|---|---|---|---|---|---|---|
| c-testsuite | 220 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 100.0 |
| cases | 290 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 100.0 |
| gcc-torture | 1351 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 138 | 99.9 |
| gcc-torture-ieee | 61 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 4 | 95.3 |
| llvm-tests | 174 | 3 | 0 | 2 | 3 | 0 | 0 | 0 | 33 | 95.6 |

## Failures

### compile_error (3)

- `llvm-tests/UnitTests/Integer/struct1`: struct1.c:21:1: error: storage size of 'A' isn't known
- `llvm-tests/UnitTests/Vector/AArch64/aarch64_neon_intrinsics`: aarch64_neon_intrinsics.c:72276:15: error: expected ';' after expression before 'arg1'
- `llvm-tests/UnitTests/ms_struct-bitfield-init-1`: ms_struct-bitfield-init-1.c:22:33: error: size of array is negative

### link_error (5)

- `gcc-torture-ieee/compare-fp-3`: ccc: error: linker failed (clang): Undefined symbols for architecture arm64:
- `gcc-torture-ieee/fp-cmp-6`: ccc: error: linker failed (clang): Undefined symbols for architecture arm64:
- `gcc-torture-ieee/fp-cmp-9`: ccc: error: linker failed (clang): Undefined symbols for architecture arm64:
- `llvm-tests/UnitTests/2009-04-16-BitfieldInitialization`: ccc: error: linker failed (clang): ld: pointer not aligned in '_t10'+0x4 (<tmp>/ccc.o)
- `llvm-tests/UnitTests/Vector/NEON/simple`: ccc: error: linker failed (clang): Undefined symbols for architecture arm64:

### crash (3)

- `llvm-tests/UnitTests/ms_struct-bitfield`: signal 6
- `llvm-tests/UnitTests/ms_struct-bitfield-init`: signal 6
- `llvm-tests/UnitTests/ms_struct_pack_layout`: signal 6

### wrong_output (1)

- `gcc-torture/return-addr`: line 1: expected '0x16f2970c1 0x16f2970c1 0x16f2970c1 0x16f2970c1', got '0x16fd3b0bf 0x16fd3b0bf 0x16fd3b0bf 0x16fd3b0bf'
