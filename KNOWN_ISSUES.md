# Known issues

Status is what this machine could do. Upstream issue numbers are `skuza-oss/vodka`. They were open against `8c65543` on 11 Dec 2026. They were not reproduced here. The fork `lapech7/vodka` had no open issues and no open pull requests at the same time.

## P0

### DirectStorage zlib failure then a title breakpoint

- **Status:** BLOCKED. Not reproduced. No game files, no Windows.
- **Reports:** issues 551 and 559. Same `hr=0x8007000D`, offset `30868783120`, source 319064 bytes, destination 458752 bytes, `options=0x1` (`ZLIB`). The reporters say the same slice inflates with Python zlib and with libdeflate 1.27 outside the process.
- **Code:** `crates/larp-hle/src/modules/dstorage.rs` `inflate_libdeflate`, `read_from`. The decompressor is thread-local and reused. `crates/larp-deflate` `one_decompressor_reuses_across_streams` **PASS** on Linux for two small valid streams and for a truncated stream followed by a valid one. That does not clear the title failure. The unread question is whether `seek_read` returned the file bytes.
- **Need:** Windows, the legally obtained file that contains that offset, and a log of the first 16 bytes plus the libdeflate result code for that request.

### Runaway compile of replacement shader `191ecaed66eea3b1`

- **Status:** BLOCKED. Not reproduced. No `dxc`, no NVIDIA compiler.
- **Report:** issue 576. The shipped DXIL (`shader-replace/191ecaed66eea3b1.compute.dxil`, 173416 bytes in the report) stays in `CreatePipeline` until commit is exhausted, then `0x887A0005`. Moving that file aside avoids it.
- **Code:** `shaders/replace/191ecaed66eea3b1.compute.hlsl`. Listed in `crates/larp-shader/src/emit/by_hash.rs`.
- **Need:** `dxc`, Windows, an NVIDIA driver that shows the hang (the report used 616.92). Do not replace the DXIL without compiling and running it.

### Other device-removed and access-violation reports

- **Status:** BLOCKED. Issues 165, 506, 534, 273, 567, 570. No GPU and no crash dump from this machine. Do not patch barriers or heaps against an unread dump.

## P1

### Warm manifest discarded when presentation settings change

- **Status:** code changed on this branch. The eleven `pipeline::manifest` tests **PASS** under Wine 9.0 (see `TEST_REPORT.md`). That checks the file split and the exclusion list. It does not check that a real title's blobs stay valid. A GPU confirm is still required.
- **Report:** issue 572, against `8c65543`.
- **Code:** `crates/larp-gpu/src/pipeline/manifest.rs`. Blob bytes come from `pipeline/blobs.rs` `name`. Translator inputs are `larp_shader::SWITCHES` (`crates/larp-shader/src/lib.rs`). Screen-effect strips are `shader_cache.rs` (`LARP_DEPTH_OF_FIELD`, `LARP_VIGNETTE`, `LARP_DARK_EDGES`, `LARP_HEAT_HAZE`). `LARP_MIP_BIAS` is read in `sampler.rs`.
- **What landed:** one manifest file per identity; the legacy `warm-manifest-v1.bin` is renamed onto its identity; at most eight identity files are kept, plus the one in use; presentation, path, input, and compile-scheduling variables in `RUNTIME_ONLY` do not change the identity. A miss logs added, removed, and changed variable names. Values are stored only as a 16-hex blake3 prefix.
- **Risk:** if a variable in `RUNTIME_ONLY` actually changes a blob and the old blob is still on disk, a later start will use the old blob. `LARP_WARM_MANIFEST=verify` describes the pipeline anyway and warns on a mismatch. Run that once on Windows after changing the upscaler before trusting the exclusion list.
- **Not excluded, on purpose:** `LARP_DEPTH_OF_FIELD`, `LARP_VIGNETTE`, `LARP_DARK_EDGES`, `LARP_HEAT_HAZE`, `LARP_MIP_BIAS`, `LARP_SHADER_REPLACE`, `LARP_PIPELINE_BLOBS`, `VKD3D_*`, and every name in `larp_shader::SWITCHES`. `LARP_RT_FAST_TRACE` is also still included; it was not proven unused by blob naming.

### Picture and input bugs

- **Status:** NOT TESTED. Issues 588, 580, 228, 553, 581, 586, 583, 507, 474. No capture and no Windows session. The relevant code is under `crates/larp-gpu` (barriers, ray tracing, textures) and `crates/larp-hle/src/modules/gameinput/`.

### Descriptor slot past the table

- **Status:** NOT TESTED. Issue 566 (`title slots past 606782 read a null slot`). Code to read first: `crates/larp-gpu/src/descriptor/`.

## P2

- Frame-time complaints against 0.5.5 versus 0.5.2 (issue 584) and city stutter (315). NOT TESTED. No change landed as an optimization.
- Pipeline compile RAM (569, 571). The 0.5.4 commit throttle is in tree (`wait_for_commit_headroom`). Not remeasured.
- VRAM (456). Not remeasured.

## P3

- Enhancement requests 519, 577, 579, 568. Not started.

## Security notes (inspected, not exploited)

- `updater.rs` `allowed_release_entry` rejects non-normal zip paths and allow-lists names. The zip hash is checked against `SHA256SUMS.txt` from the same release host. That detects a corrupt zip. It does not detect a release host that serves a matching pair of zip and sums. TLS is the authentication. Unchanged.
- `xstore.rs` reports the game licence as local and adds durables named by `LARP_OWNED`. The launcher can set that from edition toggles (`process.rs`). This cycle did not extend that path.
- `mods.rs` documents that loaded mods have full process access. Unchanged.
- `larp-core` `ensure_outside_repo` refuses game-derived writes inside a tree that contains `.larp-root`. Tests in `larp-core` **PASS** on Linux (12 tests). That is not a Windows path-traversal proof; `normalize` is lexical on the missing tail.
