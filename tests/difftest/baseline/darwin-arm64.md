# difftest baseline: darwin-arm64

- date: 2026-12-05
- ccc: `0d5c4ac6` flags `-O2 -w`
- reference: `Apple clang version 16.0.0 (clang-1600.0.26.6)` flags `-arch arm64 -O0 -w`

| suite | pass | compile_error | asm_error | link_error | crash | timeout | wrong_exit | wrong_output | ref_fail | pass % |
|---|---|---|---|---|---|---|---|---|---|---|
| c-testsuite | 220 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 100.0 |
| cases | 292 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 100.0 |
| gcc-torture | 1351 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 138 | 99.9 |
| gcc-torture-ieee | 61 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 4 | 95.3 |
| llvm-tests | 181 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 33 | 99.5 |

## Failures

### compile_error (1)

- `llvm-tests/UnitTests/Vector/AArch64/aarch64_neon_intrinsics`: aarch64_neon_intrinsics.c:72276:15: error: expected ';' after expression before 'arg1'

### link_error (3)

- `gcc-torture-ieee/compare-fp-3`: ccc: error: linker failed (clang): Undefined symbols for architecture arm64:
- `gcc-torture-ieee/fp-cmp-6`: ccc: error: linker failed (clang): Undefined symbols for architecture arm64:
- `gcc-torture-ieee/fp-cmp-9`: ccc: error: linker failed (clang): Undefined symbols for architecture arm64:

### wrong_output (1)

- `gcc-torture/return-addr`: line 1: expected '0x16f2970c1 0x16f2970c1 0x16f2970c1 0x16f2970c1', got '0x16fbef09f 0x16fbef09f 0x16fbef09f 0x16fbef09f'
