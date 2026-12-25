# Source from the project root. Keep the native and Java minimum SDK in sync.
source scripts/sdk.sh
export ANDROID_HOME="$sdk"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$(latest "$sdk/ndk")}"
llvm=$(latest "$ANDROID_NDK_HOME/toolchains/llvm/prebuilt")/bin
if [[ ! -x "$llvm/aarch64-linux-android26-clang" || ! -x "$llvm/llvm-strip" ]]; then
    echo "Install the Android NDK or point ANDROID_NDK_HOME at it" >&2
    exit 1
fi
export RUST_FONTCONFIG_DLOPEN=on
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$llvm/aarch64-linux-android26-clang"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-Clink-arg=-Wl,-z,max-page-size=16384"
export CC_aarch64_linux_android="$CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER"
export CXX_aarch64_linux_android="$llvm/aarch64-linux-android26-clang++"
export AR_aarch64_linux_android="$llvm/llvm-ar"
export RANLIB_aarch64_linux_android="$llvm/llvm-ranlib"
