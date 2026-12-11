# Release checklist

The release script is `scripts/build-release.ps1` on Windows. This machine did not run it. A build from this branch is not a release until the items below are actually done. Mark each one when it is run, with the machine and the result.

## Before tagging

- [ ] Windows 10 or 11 x64, MSVC, Windows SDK, `dxc` on PATH or `DXC` set.
- [ ] `rustc` matches `rust-toolchain.toml` (1.98.1).
- [ ] `.\scripts\build-release.ps1` exits 0 and writes `dist\vodka-win64` plus `dist\SHA256SUMS.txt`.
- [ ] The zip entry paths use forward slashes (the 0.5.3 note). Spot-check one archive listing.
- [ ] `Get-FileHash -Algorithm SHA256` of the zip matches `SHA256SUMS.txt`.
- [ ] The binary's `VODKA-BUILD-ID` matches the commit that was built.
- [ ] Source for that exact commit is published (GPL-3.0 section 6): build scripts, shader sources, launcher sources.

## Runtime, still on Windows

- [ ] `.\scripts\get-runtimes.ps1 -Components D3D12` verifies the pinned digest. Do not skip the hash check.
- [ ] No game file, save, or cache was placed inside the git checkout.
- [ ] Launch with a legally obtained title is a separate step. Do not claim it from this repository's CI, because this tree has no build workflow.

## This branch, specifically

- [ ] One launch with the previous `warm-manifest-v1.bin` present. The log should say the manifest loaded, and the legacy file should now be `warm-manifest-v1-<64 hex>.bin`.
- [ ] Change only the upscaler or DLSS preset and launch again. The same identity file should load. `Compiling pipelines` should not walk the full set if the blobs are still there.
- [ ] `LARP_WARM_MANIFEST=verify` for one of those launches. Mismatches in the log mean `RUNTIME_ONLY` is too wide. Narrow it before shipping.
- [ ] Change `LARP_VIGNETTE` or `LARP_DEPTH_OF_FIELD` and confirm the log names that variable and uses a different identity file.
- [ ] Issue 576: if `191ecaed66eea3b1.compute.dxil` is still shipped, confirm on the NVIDIA driver you support that pipeline creation finishes. This machine did not.

## Must be provided by the person running the title

- Windows 10 or 11 x64 build number.
- GPU, VRAM, and driver version.
- A legally obtained copy of the Xbox Series title, stored outside this repository.
- `dxc` if shader sources change.

## Not done on the audit machine

Windows, MSVC, `dxc`, a GPU, and game files were absent. `cargo check --target x86_64-pc-windows-msvc --workspace --locked` **FAIL** (no `ml64.exe`). Do not mark this checklist complete from that result.
