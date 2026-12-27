# difftest baseline: darwin-arm64

- date: 2026-12-27
- ccc: `19329025` flags `-O2 -w`
- reference: `Apple clang version 16.0.0 (clang-1600.0.26.6)` flags `-arch arm64 -O0 -w`

| suite | pass | compile_error | asm_error | link_error | crash | timeout | wrong_exit | wrong_output | ref_fail | pass % |
|---|---|---|---|---|---|---|---|---|---|---|
| c-testsuite | 220 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 100.0 |
| cases | 299 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 100.0 |
| gcc-torture | 1351 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 138 | 99.9 |
| gcc-torture-ieee | 64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 100.0 |
| llvm-tests | 181 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 33 | 99.5 |
| tinycc-tests2 | 118 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 25 | 99.2 |

## Failures

### wrong_output (3)

- `gcc-torture/return-addr`: line 1: expected '0x16f2970c1 0x16f2970c1 0x16f2970c1 0x16f2970c1', got '0x16b876daf 0x16b876daf 0x16b876daf 0x16b876daf'
- `llvm-tests/UnitTests/Vector/AArch64/aarch64_neon_intrinsics`: line 2: expected 'ReproInfo2 {semantics = "saturating_add", fnname = "vqaddb_s8", rettype = "int8_t", argtypes = "[int', got 'Test result: PASSED'
- `tinycc-tests2/95_bitfields_ms`: line 76: expected 'bits in use : 000000700000000000FFFFFFFFFFFFFF', got 'bits in use : 000000000000007000FFFFFFFFFFFFFF'
