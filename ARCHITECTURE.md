# Architecture

VODKA loads an Xbox Series x64 PE and runs it in the same process. Console imports are satisfied by high-level implementations. The GPU path retargets the title's D3D12-style work onto the host's D3D12. Counts below are Rust source lines in this tree at `8c65543` plus the edits on this branch (`find … -name '*.rs' | wc`).

## Process

`apps/larp` (about 13k lines) is the `vodka` binary. `main.rs` parses `inspect`, `census`, `translate`, `prepare-shaders`, `run`, `config`, and `nvprofile`. `run --execute` maps the title and calls it. The global allocator is mimalloc, or a counting wrapper when the `diagnostics` feature is on. `build.rs` stamps `VODKA_BUILD_ID`.

`launcher/` is a separate Tauri 2 app (`larp-launcher` 0.5.5). It writes `LARP_*` into the child environment (`launcher/src-tauri/src/process.rs`), checks runtimes, and applies updates that must match `SHA256SUMS.txt` (`updater.rs`). It is not a Cargo workspace member.

## Crates

| Crate | Role | Rust lines / files |
| --- | --- | ---: |
| `larp-core` | Paths, logging, the rule that game-derived data stays outside the repo, input-switch words | 644 / 6 |
| `larp-pe` | Read-only PE32+ and COFF import libraries (`object`) | 601 / 4 |
| `larp-loader` | Map the title image, relocations, TLS, detours. Windows-only | 6.2k / 19 |
| `larp-hle` | Console API modules: kernel, files and virtual drives, DirectStorage, XAudio/Opus, GameInput, display, XStore, saves | 36k / 53 |
| `larp-gpu` | Host D3D12: queues, heaps, descriptors, pipeline blobs, warm manifest, upscalers, frame generation, ray tracing | 143k / 129 |
| `larp-shader` | Shader containers and GFX10 to DXIL, plus the optimizer in `emit/bitcode/opt.rs` | 65k / 59 |
| `larp-formats` | Textures, BCPack, XMA, GFX movies. No Windows dependency | 8.3k / 8 |
| `larp-pipeline` | Offline content-addressed cache helper | 109 / 2 |
| `larp-game` | Title-specific patches, prompts, settings keys | 8.7k / 11 |
| `larp-deflate` | libdeflate 1.27 zlib inflate, built from `third-party/libdeflate-1.27` | 124 / 1 |
| `larp-opus` | libopus 1.5.2 float decoder from `third-party/opus-1.5.2` | 84 / 1 |
| `larp-ultrawide` | In-process resolution and HUD patches | 2.4k / 6 |
| `larp-tracy` | Optional Tracy client. Off unless `--features tracy` | 516 / 1 |

`larp-gpu/build.rs` compiles `d3d12ma/` (C++) on Windows targets only.

## GPU path

Title pipelines are described in `crates/larp-gpu/src/pipeline/`. The on-disk blob name is `pipeline/blobs.rs` `name`: a blake3 of kind, root signature, shader bytes, and state text. The warm manifest (`pipeline/manifest.rs`) remembers title-key to blob-name so a later start can skip translation when that blob is still on disk. The identity of a manifest file is the executable hash, translation settings (`larp_shader::SWITCHES`, float mode, wave size), diagnostics, shader-replacement identity, sampler identity, the loaded `d3d12.dll` / `D3D12Core.dll`, and the `LARP_` / `VKD3D_` variables that are not in `RUNTIME_ONLY`.

Screen-effect strips are applied in `larp-gpu/src/shader_cache.rs` from `LARP_DEPTH_OF_FIELD`, `LARP_VIGNETTE`, `LARP_DARK_EDGES`, and `LARP_HEAT_HAZE`. They change shader bytes, so they stay in the manifest identity. `LARP_MIP_BIAS` changes sampler identity (`sampler.rs`, `mip_bias.rs`).

Upscale and frame generation (`dlss.rs`, `fsr.rs`, `xess.rs`, `dlssfg.rs`, `fsrfg.rs`, `xefg.rs`, `streamline.rs`, `reflex.rs`) run at present time. They are not inputs to `blobs::name`.

## DirectStorage

`crates/larp-hle/src/modules/dstorage.rs` reads a file with `FileExt::seek_read` at the request's `u64` offset, inflates zlib with a thread-local libdeflate decompressor (`LARP_INFLATE=zlib` selects zlib-rs), and optionally BCPack-decodes with tables from `larp-formats`. A failure is `0x8007000D` (`INVALID_DATA`) and is logged by `fail`.

## Shaders and third party

`shaders/replace/` holds hand-written HLSL replacements and the DXIL the release ships. `shaders/disabled/` is documented separately. `third-party/` is libdeflate and libopus source, built by the crate build scripts, not a game SDK.

## CI

`.github/workflows/` has issue-log checks and an anti-malware comment workflow. There is no build or test workflow in this tree.
