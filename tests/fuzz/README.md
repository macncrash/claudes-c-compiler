# Differential fuzzers

Each script here generates random C programs in one area of the language,
builds them with ccc and with a reference compiler (clang), runs both, and
reports any program whose output differs. They found the silent
miscompiles fixed on this branch; the hand-reduced regression cases for
those live in `tests/difftest/cases/`. Running the fuzzers themselves at a
fixed seed checks everything they cover, not just the reduced cases.

## Running

```sh
python3 tests/fuzz/run.py --ccc target/release/ccc            # 3 programs per fuzzer
python3 tests/fuzz/run.py --ccc target/release/ccc --count 20 --seed 7 -j 8
python3 tests/fuzz/run.py --ccc target/release/ccc --only sfz,vafz
```

`run.py` exits 1 if any fuzzer found a difference, and keeps the work
directory (generated sources, a `.diff` or `diff.txt` per failing program,
and each fuzzer's `log.txt`). Each fuzzer can also be run alone:

```sh
python3 tests/fuzz/sfz.py CCC CLANG WORKDIR SEED COUNT
```

Requirements: python3 and clang. On Apple silicon `run.py` passes a clang
wrapper that builds for arm64 (a Python running under Rosetta would
otherwise get x86_64 objects). `gcc-15` (`GCC=` to override, Homebrew path
by default) is optional: some fuzzers use it as a second opinion to drop
lines where clang itself is the odd one out.

Programs with undefined behaviour are kept out by construction or by
skipping files that clang's `-fsanitize=undefined` flags; implementation-
defined output (e.g. spacing in stringified macro expansions) is compared
the way each script's docstring describes.

The ABI fuzzers (`abifuzz`, `sfz`, `vafz`, `vafz2`) write the caller and
the callee to separate files and link every pairing of ccc and clang
objects; a ccc-only build cannot show a calling-convention mismatch.

## The fuzzers

| script | area |
|---|---|
| `rtfuzz` | integer arithmetic on runtime values (narrowing, div/rem, shifts) |
| `rngfz` | values with a known range (masks, unsigned shifts, remainders, compares, small casts, bitfields) through cast chains of every width, then switched on, compared, tested and indexed; UBSan-vetted with RNGFZ_UBSAN=1 |
| `escfz` | locals whose address a callee keeps (global, out-parameter, struct), read and written directly and through the alias, and changed by calls through it, in straight lines, loops and branches; UBSan/ASan-vetted with ESCFZ_UBSAN=1 |
| `idfz` | instruction-selection idioms nested in each other over edge values of every width: rotates, mask-and-shift bit-field extract and insert, selects of a value and its increment, complement and negation, compare chains, min/max/abs, multiply-add and high-half multiplies, and-not, shifted and extended operands, division and multiply by constants; UBSan-vetted with IDFZ_UBSAN=1 |
| `cstfz` | functions with branches, loops, switches and early returns over idfz expressions, called with constant arguments (folded after inlining) and with the same values at run time; the two results must agree with each other and with clang; UBSan-vetted with CSTFZ_UBSAN=1 |
| `cfuzz` | constant folding against run-time evaluation (ccc only) |
| `ffuzz` | constant folding of floating-point expressions against run time |
| `fpfuzz` | floating point on runtime values, NaN/inf/-0/subnormals |
| `cvfz` | integer <-> floating conversions, all widths incl. `__int128` |
| `i128fz` | `__int128` arithmetic |
| `cxfz` | `_Complex` arithmetic |
| `cffuzz` | control flow: nested if/switch, GNU case ranges, bounded loops |
| `swfz` | switches on every integer type: jump tables with holes, extreme and sparse values, case ranges, fallthrough; computed goto |
| `cufz` | cleanup attribute: handler order and values on return, break, continue, goto out of and back within scopes; generated programs capped at 1 MB of output |
| `ibfz` | integer builtins: add/sub/mul overflow over every mix of integer types to 128 bits, typed forms, clz/ctz/clrsb/popcount/parity/ffs/bswap, constant and run-time |
| `cpfz` | struct copies: odd-sized, packed and over-aligned structs copied by assignment, chained, conditional, compound literal, return, member and wrapper copies, constant-size memcpy/memmove/memset at offsets; members hashed, never padding |
| `lvfz` | compound assignment and ++/-- on every kind of lvalue (_Bool, narrow and wide integers, enum, float, bit-fields) with right-hand sides of every type; assignment values used |
| `binfz` | mixed-type binary expressions: / % >> << comparisons and ?: over every pair of integer types to 128 bits, folded, run time, in calls and conditions; undefined cases guarded in the source |
| `wrapfz` | loops whose counter wraps: unsigned of every width and signed char/short near their limits, != ends, mixed-type bounds, i-- past 0; simulated first, guarded only when unbounded |
| `aifz` | local aggregate initializers from runtime values: designators reordered and repeated, braced re-init of a member, brace elision, strings in char arrays, unions by any member, GNU ranges, loops re-zeroing |
| `anfz` | nested anonymous structs/unions (with bit-fields and arrays), union-arm switching, static/automatic designated initializers, `offsetof`/`sizeof`, and flexible array members; UBSan+ASan vetted |
| `mixfz` | high-register-pressure mixed-state stress (mini-Csmith): multi-function 10-arg calls with 14+ live int/float/pointer locals across loops, branches, switches, and array/struct mutations; UBSan+ASan vetted |
| `vecfz` | vector extensions, 8 to 64 bytes: / % shifts ~ compares, broadcasts, runtime element access, shufflevector, convertvector, reinterpreting casts, calls, struct members, unaligned loads |
| `lkfz` | linkage across two files built in all four ccc/clang mixes: weak overrides, constructor/destructor priorities, pure/const around writes, C99 inline with extern inline, section/used statics |
| `alfz` | over-aligned objects: locals and statics aligned to 4096, over-aligned structs by value, VLAs, alloca, stack and variadic arguments, recursion through realigned frames |
| `abx` | call boundary in all four ccc/clang mixes: runtime narrow arguments and returns, callees that modify struct parameters (caller objects rechecked), FP aggregates on the stack, many mixed arguments, callbacks |
| `loopfuzz` | loop nests over arrays and maybe-overlapping pointers |
| `rdfuzz` | float-sum loops (vectorized reductions and near misses) |
| `memfz` | memory access and aliasing: union punning of every width, char and memcpy access, overlapping copies, aliasing pointers |
| `inlfz` | inlining: always_inline, static inline and noinline functions with static locals, recursion, early returns, function-pointer calls |
| `mathfz` | math library and builtins with exactly specified results, constant and run-time arguments, edge values |
| `bffuzz` | bit-field layout, static initializers and access |
| `bfrt` | bit-field runtime operations |
| `pkfz` | bit-field layout under `#pragma pack` and attributes |
| `ifuzz` | aggregate initializers, static and automatic |
| `pfuzz` | address constants in static initializers |
| `adfz` | static address constants into arrays, members, strings, functions |
| `clfz` | compound literals and `_Generic` |
| `stfz` | struct returns and copies |
| `sfz` | struct passing and returns across compilers (ABI) |
| `abifuzz` | calling convention: random signatures across compilers |
| `vafz` | variadic functions: every argument kind, across compilers |
| `vafz2` | shapes of variadic code: `va_list` passing, `va_copy`, returns, `snprintf` |
| `vmfz` | variadic macros: `__VA_ARGS__`, `#`, `##`, `__VA_OPT__`, GNU `args...` |
| `gnufz` | GNU extensions: builtins, overflow builtins, statement expressions, vectors |
| `gnfz` | `_Generic`, `sizeof` and `typeof` of random expressions |
| `cqfz` | `_Generic`/`typeof` with const through calls and compound literals |
| `vlafz` | alloca and VLAs: scopes, loops, goto, over-aligned types |
| `vlfz` | `sizeof`/`typeof` of VLA expressions, casts to pointer-to-VLA |
| `vlfz2` | VLA typedefs, `typeof` of VLA type names, VLA parameters |
| `strfz` | string and character literals |
| `wsfz` | wide and UTF string literals in every kind of initializer |
| `atfz` | atomics, single-threaded |
| `tlsfz` | thread-local storage, also from several threads |
| `sjfz` | setjmp/longjmp with locals live across the jump |
| `asmfz` | arm64 inline asm operands and constraints |
