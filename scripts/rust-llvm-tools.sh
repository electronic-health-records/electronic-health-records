# Sourced by the coverage gates. cargo-llvm-cov needs llvm-cov and llvm-profdata, which rustup installs with the pinned
# toolchain (rust-toolchain.toml) and Homebrew's Rust does not have. When the rustc in use has none, and nobody named
# them, use those of the pinned toolchain if rustup has it. Otherwise change nothing: cargo-llvm-cov says what is missing.
if [ -z "${LLVM_PROFDATA:-}" ] && ! ls "$(rustc --print sysroot)"/lib/rustlib/*/bin/llvm-profdata >/dev/null 2>&1 &&
  command -v rustup >/dev/null 2>&1; then
  for tool in "$(rustup run "$(rustup show active-toolchain 2>/dev/null | cut -d' ' -f1)" rustc --print sysroot 2>/dev/null)"/lib/rustlib/*/bin/llvm-profdata; do
    if [ -x "$tool" ] && [ -x "${tool%-profdata}-cov" ]; then
      LLVM_PROFDATA="$tool"
      LLVM_COV="${tool%-profdata}-cov"
      export LLVM_PROFDATA LLVM_COV
    fi
  done
fi
