# Compatibility

What the upstream README states, and what this machine actually checked. "Upstream says" is not a test result.

## Upstream requirements (from `README.md` at `8c65543`)

- Windows 10 or 11 x64.
- CPU with AVX2 (`x86-64-v3` in the release script).
- NVIDIA GPU for this tree's tested path. The README points AMD users at a different build. Intel is described as unsupported by this fork.
- D3D12, shader model 6.6, resource binding tier 3, 32-lane waves. DXR for hardware ray tracing.
- Agility SDK 1.620.2 beside the executable, fetched by `scripts/get-runtimes.ps1`, which checks pinned SHA-256 values.
- A legally obtained copy of the Xbox Series title. This repository does not contain it.

## What this machine is

| Check | Result |
| --- | --- |
| Linux, not Windows | The host is Ubuntu 24.04.5. The title cannot be launched. **BLOCKED** |
| GPU | No DRM node, no NVIDIA driver. D3D12, DXR, DLSS, FSR, XeSS, Reflex, and frame generation were **NOT TESTED** |
| AVX2 | The vCPU flags include `avx2`. That is not a run of the release binary |
| `dxc` | **Missing.** Replacement HLSL was not recompiled |
| Game files | **Not present.** No path was pointed at a title |

## Code paths that are host-portable

`larp-core`, `larp-formats`, `larp-pe`, `larp-pipeline`, `larp-game` (after `tracing` is a normal dependency), and `larp-deflate` compile and their unit tests pass on this Linux host. See `TEST_REPORT.md`.

`larp-gpu`, `larp-hle`, `larp-loader`, and the `vodka` binary are Windows programs. A MinGW cross build on this machine linked `larp-gpu`'s test exe and Wine ran the manifest tests. That is not a compatibility claim for Windows 10 or 11, and it is not a GPU result.

## Settings and the warm manifest

Changing the upscaler, DLSS preset, frame generation, Reflex, resolution, HDR, or the other names in `RUNTIME_ONLY` keeps the same manifest file in the unit tests (Wine, `TEST_REPORT.md`). Changing a screen-effect strip, mip bias, shader replacement directory, or a translator switch selects a different identity in those tests. The call sites were reviewed. A running title is **NOT TESTED**. `LARP_WARM_MANIFEST=verify` on Windows is the check that the exclusion list matches the blobs.

## Store and ownership

`xstore` answers an offline console. `LARP_OWNED` names durables. This branch does not change that behavior and does not add a platform. Do not treat a successful unit test as a statement that a particular Windows version or GPU runs the title.
