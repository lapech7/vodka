# Test report

Machine: Ubuntu 24.04.5, kernel 6.12.115+, 4 vCPU, 15 GiB RAM, no GPU, no Windows SDK, no `dxc`. Rust `1.98.1`. Date 11 Dec 2026, Europe/Berlin (UTC+1). Checkout started at `8c65543e1b02bdb7c3c84e28a6f285f5685c7121`.

## Baseline, before edits

```text
CARGO_BUILD_JOBS=2 cargo check --target x86_64-pc-windows-msvc --workspace --locked --message-format=short
```

**FAIL** exit 101, 22:44–22:45 Berlin. `blake3` build script: no `ml64.exe`.

```text
CARGO_BUILD_JOBS=2 cargo test --offline --locked -p larp-core -p larp-pe -p larp-formats -p larp-pipeline -- --test-threads=4
```

**PASS** for the suites that compiled.

| Crate | Result |
| --- | --- |
| `larp-core` | **PASS** 12 passed |
| `larp-formats` | **PASS** 41 passed, 2 ignored (benchmarks, not run) |
| `larp-pe` | **PASS** 0 tests |
| `larp-pipeline` | **PASS** 0 tests |
| `larp-game` | **FAIL** to compile: `tracing` unresolved in `prompts/playstation.rs` (Windows-only dependency). Fixed on this branch before the next run |

## After the `tracing` dependency move

```text
CARGO_BUILD_JOBS=2 cargo test --offline --locked -p larp-deflate -p larp-game -p larp-core -p larp-formats -- --test-threads=4
```

**PASS** exit 0.

| Crate | Result |
| --- | --- |
| `larp-core` | **PASS** 12 passed |
| `larp-deflate` | **PASS** 1 passed (`one_decompressor_reuses_across_streams`) |
| `larp-formats` | **PASS** 41 passed, 2 ignored |
| `larp-game` | **PASS** 57 passed |

`larp-game`'s 57 tests include prompt, settings, and hook logic that does not call GDI. They do not launch a title.

## Windows-gnu typecheck of `larp-gpu` (manifest tests included)

Attempt 1, MinGW GCC 13:

```text
cargo check --offline --locked --target x86_64-pc-windows-gnu -p larp-gpu --tests
```

**FAIL**. `d3d12ma/D3D12MemAlloc.cpp` uses `D3D12_HEAP_FLAG_HARDWARE_PROTECTED`, `D3D12_HEAP_FLAG_ALLOW_WRITE_WATCH`, and `D3D12_HEAP_FLAG_ALLOW_SHADER_ATOMICS`, which this MinGW `d3d12.h` does not declare.

Attempt 2 added those macros. **FAIL**: `flags &= …` does not convert `int` to `D3D12_HEAP_FLAGS` under g++.

Attempt 3 adds `-fpermissive` for the gnu target only, plus the three heap-flag macros cast to `D3D12_HEAP_FLAGS`.

```text
CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 cargo check --offline --locked --target x86_64-pc-windows-gnu -p larp-gpu --tests
```

**PASS** as a typecheck. `cargo` exit 0 at 23:00 Europe/Berlin (22:00 UTC). The same `rustc` command, run directly with `--emit=dep-info,metadata --test`, exited 0 in 13 seconds (23:08:24–23:08:37 Europe/Berlin, 11 Dec 2026). Stderr was only the two artifact notices. No warning and no error.

A temporary `let _probe: i32 = "probe"` in `pipeline/manifest.rs` `tests` was then typechecked with the same command: **FAIL** exit 1, `mismatched types`, 23:06:35–23:06:48 Europe/Berlin. That probe was removed before any commit. It is how this report knows the 13 second check actually typechecked the new module.

The `.rmeta` rustc created for that `--test` check was 0 bytes. Nothing else was built from it. Success here is the exit code and the probe, not the metadata size.

## Linking and running the manifest tests

First link, MinGW GCC 13 win32 thread model, no extra libraries:

```text
CARGO_BUILD_JOBS=1 cargo test --offline --locked --target x86_64-pc-windows-gnu -p larp-gpu --lib --no-run
```

**FAIL** exit 101 at 23:13 Europe/Berlin. `ld` reported undefined `__mingwthr_key_dtor` (libgcc's win32 thread helper, scanned after `-lmingw32`) and `IID_IUnknown` (libuuid).

After `scripts/mingw-link.sh` (appends `-luuid -lmingw32`) was set as the gnu linker in `.cargo/config.toml`, the same command **PASS** exit 0 at 23:21 Europe/Berlin, 1m 03s. It wrote `target/x86_64-pc-windows-gnu/debug/deps/larp_gpu-15bf4d6dffede51d.exe` (PE32+ x86-64, 266277542 bytes). That file is a build product and is not committed.

Wine 9.0 (`wine-9.0 Ubuntu 9.0~repack-4build3`), prefix `$HOME/.wine-vodka`. The MinGW DLLs `libstdc++-6.dll`, `libgcc_s_seh-1.dll` (GCC 13 win32) and `libwinpthread-1.dll` were copied next to the exe from the MinGW sysroot. They are not committed.

```text
WINEPREFIX=$HOME/.wine-vodka wine target/x86_64-pc-windows-gnu/debug/deps/larp_gpu-15bf4d6dffede51d.exe pipeline::manifest:: --test-threads=1
```

**PASS** exit 0, about 23:24 Europe/Berlin, 11 Dec 2026. 11 passed, 0 failed, 0 ignored, 290 filtered out, finished in 0.28s. The 11 are the `pipeline::manifest` tests, including `presentation_knobs_stay_out_and_description_inputs_stay_in` and `each_identity_has_its_own_file_and_the_legacy_file_is_kept`. Wine printed that `VK_KHR_surface` is missing and vkd3d could not create a Vulkan instance. The filtered tests were not run. This is not a GPU run and not a title launch.

## Not run

| Command | Status |
| --- | --- |
| `cargo test --target x86_64-pc-windows-msvc` | **BLOCKED** (no `ml64.exe`, no MSVC linker) |
| `.\scripts\build-release.ps1` | **BLOCKED** (PowerShell release script, Windows, `dxc`) |
| `cargo test` for `larp-hle`, `larp-loader`, `larp-shader` on the Linux host | **NOT TESTED**. Those crates depend on Windows bindings |
| `larp-gpu` tests other than `pipeline::manifest::` | **NOT TESTED** (filtered out of the Wine run above) |
| Launcher `cargo test` in `launcher/src-tauri` | **NOT TESTED** (Tauri/WebView not exercised) |
| Title `run --execute`, `prepare-shaders` | **BLOCKED** (no game files, no Windows, no GPU) |
