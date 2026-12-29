#!/bin/sh
# Builds web/import.wasm: the unchanged importer (tools/src/bin/import.rs and the C engine) for the browser.
# Needs in .toolchain/ (not in git): Rust with the target wasm32-wasip1, and wasi-sdk (https://github.com/WebAssembly/wasi-sdk/releases).
set -e
cd "$(dirname "$0")/.."
export RUSTUP_HOME="$PWD/.toolchain/rustup" CARGO_HOME="$PWD/.toolchain/cargo"
export PATH="$CARGO_HOME/bin:$PATH"
sdk=$(ls -d "$PWD"/.toolchain/wasi-sdk-* | tail -1)
# jsim/build.rs calls "gcc" and "ar": here these names are the WebAssembly compiler, without the flag for this computer's processor.
shim="$PWD/.toolchain/wasm-shim"
mkdir -p "$shim"
cat > "$shim/gcc" <<END
#!/bin/sh
for a; do shift; [ "\$a" = "-march=native" ] || set -- "\$@" "\$a"; done
exec "$sdk/bin/clang" --target=wasm32-wasip1 -mllvm -wasm-enable-sjlj "\$@"
END
printf '#!/bin/sh\nexec "%s/bin/llvm-ar" "$@"\n' "$sdk" > "$shim/ar"
chmod +x "$shim/gcc" "$shim/ar"
lib="$sdk/share/wasi-sysroot/lib/wasm32-wasip1"
PATH="$shim:$PATH" CARGO_TARGET_WASM32_WASIP1_RUSTFLAGS="-L native=$lib -l static=setjmp --remap-path-prefix=$PWD=. --remap-path-prefix=$CARGO_HOME=cargo -C strip=symbols" \
    taskset -c 0-5 cargo build --release -j6 --target wasm32-wasip1 --manifest-path tools/Cargo.toml --target-dir target/wasm --bin import
cp target/wasm/wasm32-wasip1/release/import.wasm web/import.wasm
ls -l web/import.wasm
