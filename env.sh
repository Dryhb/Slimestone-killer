# source this: puts the local Rust on the PATH (nothing outside this folder is touched)
_d="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export RUSTUP_HOME="$_d/.toolchain/rustup" CARGO_HOME="$_d/.toolchain/cargo" PATH="$_d/.toolchain/cargo/bin:$PATH"
