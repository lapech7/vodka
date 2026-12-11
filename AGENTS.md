# Working on VODKA

VODKA is a GPL-3.0-or-later Windows x64 compatibility layer. It translates an Xbox Series title the user supplies onto the host's own D3D12, audio, input, and file APIs. The repository must not contain game files, console SDKs, or copyrighted game assets.

## Build

The supported build is Windows, MSVC, and the Rust toolchain in `rust-toolchain.toml` (1.98.1, target `x86_64-pc-windows-msvc`):

```powershell
.\scripts\build-release.ps1
```

That script is the release path (`-C target-cpu=x86-64-v3` via the script, not via `.cargo/config.toml`). A host without `ml64.exe` cannot finish `cargo check --target x86_64-pc-windows-msvc`: `blake3` assembles with the MSVC assembler. A MinGW cross check is not the release build. `.cargo/config.toml` points that gnu target at `scripts/mingw-link.sh` so the cross link can see `libuuid` and the win32 thread helper. See `PROJECT_STATE.md`.

## Tests that run without a GPU

On any host, after the toolchain in `rust-toolchain.toml` is installed:

```text
cargo test --locked -p larp-core -p larp-formats -p larp-pe -p larp-pipeline -p larp-game -p larp-deflate
```

`larp-gpu`, `larp-hle`, `larp-shader`, and `larp-loader` call Windows APIs. Typecheck them with a Windows target. Do not treat a typecheck as a gameplay result.

## Rules for changes

- One logical change per commit. Do not rewrite a component that already works without a measured reason.
- Do not stub a feature, disable a renderer path to look faster, or report a frame rate this machine did not record.
- Do not extend `crates/larp-hle/src/modules/xstore.rs` or the launcher's `LARP_OWNED` toggles. That code answers the console store offline. Leave it alone.
- Game-derived output stays outside the checkout (`larp-core` `ensure_outside_repo`). Do not write saves, caches, or dumps into the tree.
- Replacement shaders in `shaders/replace/` are project source. Rebuilding a `.dxil` needs `dxc`, which this tree's Linux check does not have.
- Third-party code keeps its upstream licence (`third-party/libdeflate-1.27`, `third-party/opus-1.5.2`).

## Docs to update when behavior changes

`PROJECT_STATE.md`, `KNOWN_ISSUES.md`, `TEST_REPORT.md`, `CHANGELOG.md`. Performance numbers belong in `PERFORMANCE.md` only with the command, the machine, and PASS, FAIL, BLOCKED, or NOT TESTED.
