# difftest baseline: darwin-arm64

- date: 2026-12-06
- ccc: `b4339436` flags `-O2 -w`
- reference: `Apple clang version 16.0.0 (clang-1600.0.26.6)` flags `-arch arm64 -O0 -w`

| suite | pass | compile_error | asm_error | link_error | crash | timeout | wrong_exit | wrong_output | ref_fail | pass % |
|---|---|---|---|---|---|---|---|---|---|---|
| c-testsuite | 220 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 100.0 |
| cases | 294 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 100.0 |
| gcc-torture | 1351 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 138 | 99.9 |
| gcc-torture-ieee | 64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 100.0 |
| llvm-tests | 181 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 33 | 99.5 |
| tinycc-tests2 | 113 | 1 | 0 | 2 | 0 | 0 | 0 | 3 | 25 | 95.0 |

## Failures

### compile_error (2)

- `llvm-tests/UnitTests/Vector/AArch64/aarch64_neon_intrinsics`: aarch64_neon_intrinsics.c:72276:15: error: expected ';' after expression before 'arg1'
- `tinycc-tests2/83_utf8_in_identifiers`: 83_utf8_in_identifiers.c:4:10: error: expected ';' after declaration before 'vre'

### link_error (2)

- `tinycc-tests2/117_builtins`: ccc: error: linker failed (clang): Undefined symbols for architecture arm64:
- `tinycc-tests2/129_scopes`: ccc: error: linker failed (clang): Undefined symbols for architecture arm64:

### wrong_output (4)

- `gcc-torture/return-addr`: line 1: expected '0x16f2970c1 0x16f2970c1 0x16f2970c1 0x16f2970c1', got '0x16dd7708f 0x16dd7708f 0x16dd7708f 0x16dd7708f'
- `tinycc-tests2/151_atomic_header`: line 1: expected '1 1 1 42 8', got '1 1 0 42 8'
- `tinycc-tests2/152_designator_chain`: line 1: expected 'g 2: 0,0 0,0 0,0 0,5 6,7 0,0', got 'g 2: 0,0 0,0 0,0 6,7 0,0 0,0'
- `tinycc-tests2/95_bitfields_ms`: line 58: expected 'bits in use : 00001F1F0000001F000003FF', got 'bits in use : 001F1F0000001F000003FF'
