# Performance

No frame time in this file was measured on this machine. Upstream `README.md` tables (RTX 3070, Ryzen 5 7600, VODKA 0.4.0 and earlier) are that project's claims. They are **NOT TESTED** here. Do not quote them as results of this branch.

## This machine

| Item | Value |
| --- | --- |
| OS | Ubuntu 24.04.5, kernel 6.12.115+, KVM |
| CPU | 4 vCPU Intel Xeon (family 6 model 207), AVX2 flags present |
| RAM | 15 GiB, no swap |
| GPU | none (`lspci` not installed, `/dev/dri` absent, `nvidia-smi` absent) |
| When | 11 Dec 2026, Europe/Berlin |

## Commands

| Command | Result |
| --- | --- |
| `CARGO_BUILD_JOBS=2 cargo check --target x86_64-pc-windows-msvc --workspace --locked` | **FAIL** in about 50 seconds. Missing `ml64.exe`. No binary, no frame time |
| `cargo test --locked -p larp-core -p larp-formats -p larp-game -p larp-deflate` (see `TEST_REPORT.md`) | **PASS** as unit tests. Not a frame-time benchmark. `larp-formats` ignored `bcpack_throughput_compare` and `texture_detile_tile_throughput` (`#[ignore]`, reason `benchmark`). They were not run |
| Title, `prepare-shaders`, city or prologue captures | **BLOCKED**. No Windows, no GPU, no game files |

## Not landed

No scheduler, shader, or upscaler change was committed as a speedup. Frame generation is unchanged. The warm-manifest edit avoids repeating CPU pipeline description when a presentation setting changes and the blobs are already on disk. That cost was not timed here. Confirm it on Windows with `LARP_WARM_MANIFEST=verify` and a cold versus warm launch log. Until then its effect on startup time is **NOT TESTED**.
