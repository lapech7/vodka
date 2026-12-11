# Project state

Recorded on this fork before the edits in this branch, then updated with what those edits did. Times are Europe/Berlin (UTC+1).

## Baseline (no code changes yet)

| Item | Value |
| --- | --- |
| Fork | `https://github.com/lapech7/vodka` branch `main` |
| Upstream | `https://github.com/skuza-oss/vodka` `main` |
| Commit | `8c65543e1b02bdb7c3c84e28a6f285f5685c7121` |
| Subject | `v0.5.5: warm pipeline manifest, red smoke fix, RR moire fix, XeSS ini fix, 16:10, languages & launcher polish` |
| Upstream check | `git ls-remote https://github.com/skuza-oss/vodka refs/heads/main` returned the same hash |
| Workspace version | `0.1.0` in `Cargo.toml`. Launcher package version `0.5.5`. Product changelog version `0.5.5` |
| Rust | `rustc 1.98.1 (48a229cea 2026-09-01)`, `cargo 1.98.1`, from `rust-toolchain.toml` |
| C/C++ | `gcc 13.3.0`, `clang 18.1.3`, `cmake 3.28.3` |
| Other | `Python 3.12.3`, Node `v22.24.0`, pnpm `10.33.4` |
| Missing on this machine | Windows, MSVC (`ml64.exe`, `cl.exe`), `dxc`, a GPU (`/dev/dri` absent, `nvidia-smi` absent), game files |
| OS | Ubuntu 24.04.5, kernel `6.12.115+`, KVM guest |
| CPU | Intel Xeon (family 6 model 207), 4 vCPU, AVX2 and AVX-512 flags visible. Not a desktop SKU string |
| RAM | 15 GiB, no swap |
| Release flags | `scripts/build-release.ps1` is the Windows release path (`target-cpu=x86-64-v3`). Not run here |

### Clean build

Command, 22:44–22:45 Berlin, 11 Dec 2026:

```text
CARGO_BUILD_JOBS=2 cargo check --target x86_64-pc-windows-msvc --workspace --locked --message-format=short
```

**FAIL** (exit 101). `blake3` 1.8.7's build script reported `The C compiler "cc" does not support /arch:AVX512` and then `cc-rs: failed to find tool "ml64.exe"`. No crate of this repo was typechecked by that command. This is the baseline. It is an environment failure, not a result from a Windows PC with Visual Studio.

## This branch

The default Windows build is still the MSVC path above. It was not turned into a passing build on this machine.

What changed:

- Warm pipeline manifest: one file per identity, presentation settings excluded, legacy file renamed rather than discarded. `crates/larp-gpu/src/pipeline/manifest.rs`.
- `larp-game` depends on `tracing` on every target so `cargo test -p larp-game` compiles on Linux.
- `larp-deflate` tests that one decompressor can be reused.
- `crates/larp-gpu/build.rs` supplies three D3D12 heap-flag constants for the MinGW cross compile only.
- `.cargo/config.toml` points the `x86_64-pc-windows-gnu` linker at `scripts/mingw-link.sh`, which appends `-luuid -lmingw32`. The MSVC release build does not use that target.

Host tests that do not need Windows are in `TEST_REPORT.md`. `cargo check --offline --locked --target x86_64-pc-windows-gnu -p larp-gpu --tests` **PASS** (typecheck, 23:08 Europe/Berlin). The eleven `pipeline::manifest` tests then **PASS** under Wine 9.0 (about 23:24 Europe/Berlin, 0.28s, 290 other `larp-gpu` tests filtered out). That is not a title launch.

## Not claimed

The title was not launched. No frame rate was measured. No GPU, PIX, Nsight, or game file was available. Do not read upstream README tables as results from this machine.
