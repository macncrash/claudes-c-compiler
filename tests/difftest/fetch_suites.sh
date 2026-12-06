#!/bin/sh
# Download the external C test suites used by difftest.py into suites/.
# Revisions are pinned so baselines stay comparable over time.
set -eu
cd "$(dirname "$0")"
mkdir -p suites

C_TESTSUITE_REV=5c7275656d751de0e68b2d340a95b5681858ed07
GCC_TAG=releases/gcc-14.2.0
LLVM_TESTSUITE_REV=682520a73902f576534532f64525479596cf6ecf
TINYCC_REV=79ba990875c3c316f8cd06672896063e38f40887

if [ ! -d suites/c-testsuite ]; then
    git clone --quiet https://github.com/c-testsuite/c-testsuite suites/c-testsuite
    git -C suites/c-testsuite checkout --quiet "$C_TESTSUITE_REV"
fi

if [ ! -d suites/gcc-torture ]; then
    tmp=suites/.gcc-sparse
    rm -rf "$tmp"
    git clone --quiet --depth 1 --branch "$GCC_TAG" --filter=blob:none --sparse \
        https://github.com/gcc-mirror/gcc "$tmp"
    git -C "$tmp" sparse-checkout set gcc/testsuite/gcc.c-torture/execute
    mv "$tmp/gcc/testsuite/gcc.c-torture/execute" suites/gcc-torture
    rm -rf "$tmp"
fi

if [ ! -d suites/llvm-tests ]; then
    tmp=suites/.llvm-sparse
    rm -rf "$tmp"
    git clone --quiet --filter=blob:none --no-checkout --sparse \
        https://github.com/llvm/llvm-test-suite "$tmp"
    git -C "$tmp" sparse-checkout set SingleSource/UnitTests SingleSource/Regression/C
    git -C "$tmp" checkout --quiet "$LLVM_TESTSUITE_REV"
    mkdir -p suites/llvm-tests/UnitTests suites/llvm-tests/Regression/C
    for f in "$tmp"/SingleSource/UnitTests/*.c "$tmp"/SingleSource/UnitTests/*.h; do
        [ -f "$f" ] && cp "$f" suites/llvm-tests/UnitTests/
    done
    for sub in Integer SignlessTypes HashRecognize Float Threads AArch64 Vector SetjmpLongjmp; do
        if [ -d "$tmp/SingleSource/UnitTests/$sub" ]; then
            cp -R "$tmp/SingleSource/UnitTests/$sub" suites/llvm-tests/UnitTests/
        fi
    done
    rm -rf \
        suites/llvm-tests/UnitTests/Vector/AVX512* \
        suites/llvm-tests/UnitTests/Vector/SSE \
        suites/llvm-tests/UnitTests/Vector/Altivec \
        suites/llvm-tests/UnitTests/Vector/LSX \
        suites/llvm-tests/UnitTests/Vector/LASX \
        suites/llvm-tests/UnitTests/Vector/HVX \
        suites/llvm-tests/UnitTests/SetjmpLongjmp/C++
    for f in "$tmp"/SingleSource/Regression/C/*.c "$tmp"/SingleSource/Regression/C/*.h; do
        [ -f "$f" ] && cp "$f" suites/llvm-tests/Regression/C/
    done
    find suites/llvm-tests -name "*.reference_output*" -delete
    find suites/llvm-tests -name "CMakeLists.txt" -delete
    find suites/llvm-tests -name "Makefile" -delete
    rm -rf "$tmp"
fi

if [ ! -d suites/tinycc-tests2 ]; then
    tmp=suites/.tinycc-sparse
    rm -rf "$tmp"
    git clone --quiet --filter=blob:none --no-checkout --sparse \
        https://github.com/TinyCC/tinycc "$tmp"
    git -C "$tmp" sparse-checkout set tests/tests2
    git -C "$tmp" checkout --quiet "$TINYCC_REV"
    mkdir -p suites/tinycc-tests2
    for f in "$tmp"/tests/tests2/*.c "$tmp"/tests/tests2/*.h; do
        [ -f "$f" ] || continue
        case "$(basename "$f")" in
            *+*|*btdll*) continue ;;
        esac
        cp "$f" suites/tinycc-tests2/
    done
    rm -rf "$tmp"
fi

echo "suites ready: $(ls suites)"
