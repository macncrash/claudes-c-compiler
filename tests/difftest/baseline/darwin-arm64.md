# difftest baseline: darwin-arm64

- date: 2026-12-17
- ccc: `3707f1e7` flags `-O2 -w`
- reference: `Apple clang version 16.0.0 (clang-1600.0.26.6)` flags `-arch arm64 -O0 -w`

| suite | pass | compile_error | asm_error | link_error | crash | timeout | wrong_exit | wrong_output | ref_fail | pass % |
|---|---|---|---|---|---|---|---|---|---|---|
| c-testsuite | 220 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 100.0 |
| cases | 295 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 100.0 |
| gcc-torture | 1351 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 138 | 99.9 |
| gcc-torture-ieee | 64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 100.0 |
| llvm-tests | 181 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 33 | 99.5 |
| tinycc-tests2 | 118 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 25 | 99.2 |

## Failures

### compile_error (1)

- `llvm-tests/UnitTests/Vector/AArch64/aarch64_neon_intrinsics`: aarch64_neon_intrinsics.c:72276:15: error: expected ';' after expression before 'arg1'

### wrong_output (2)

- `gcc-torture/return-addr`: line 1: expected '0x16f2970c1 0x16f2970c1 0x16f2970c1 0x16f2970c1', got '0x16f70f04f 0x16f70f04f 0x16f70f04f 0x16f70f04f'
- `tinycc-tests2/95_bitfields_ms`: line 76: expected 'bits in use : 000000700000000000FFFFFFFFFFFFFF', got 'bits in use : 000000000000007000FFFFFFFFFFFFFF'
