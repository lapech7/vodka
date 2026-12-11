# Roadmap

Order is technical priority. Nothing here is a calendar. Items marked BLOCKED need a machine this checkout does not have. Do not start a performance change until it can be measured on that machine.

## P0 — crash, data loss, device removal

1. DirectStorage zlib `0x8007000D` at a large `levels.rpf` offset, then a title breakpoint (`0x80000003`). Upstream issues 551 and 559. The decompressor reuse test in `larp-deflate` passes on ordinary streams, so the next step is to log and compare the bytes `read_from` returns with the file slice, on Windows, with a legally obtained copy. BLOCKED here.
2. Replacement compute shader `191ecaed66eea3b1` (`shaders/replace/191ecaed66eea3b1.compute.hlsl`) stuck in the NVIDIA compiler until commit is exhausted, then device removed. Upstream issue 576. Needs `dxc` and the driver that reproduces it (report cited 616.92). Do not ship a new DXIL that was not compiled and run. BLOCKED here.
3. Device-removed crashes that are not the shader above (upstream 165, 506, 534, 273). Need a GPU, a driver version, and a crash log from that machine. BLOCKED here.

## P1 — wrong picture, input, long stalls

1. Warm manifest discarded by settings that do not change pipeline blobs. Upstream issue 572. Addressed on this branch for the variables listed in `manifest.rs` `RUNTIME_ONLY`. Still needs one Windows launch with `LARP_WARM_MANIFEST=verify` after an upscaler change. If that log reports mismatches, the exclusion list is wrong and must be narrowed.
2. Visual bugs with logs already on the upstream tracker: dark interiors (588), checkerboard ground (580), dark ray-traced shadows (228), blue sea (553), pixel fog (581). Each needs a capture on a GPU before a shader or barrier change.
3. Input bugs: inventory wheel (586), vehicle nitro (583), mouse capture (507). The KBM path is `larp-hle` `modules/gameinput/` and `native_actions.rs`. Reproduce on Windows before editing bindings.

## P2 — performance and image quality

Do not land an optimization this tree cannot time. Upstream README figures were not reproduced here (`PERFORMANCE.md`).

Candidates once a timed Windows run exists: pipeline-compile RAM (569, 571), frame-time regression reports against 0.5.5 (584), VRAM on 8 GB cards (456, and the residency code in `larp-gpu`). Official upscaler paths only. Frame generation must not be presented as base frame rate.

## P3

Launcher wording, extra languages, FOV slider requests, portable-layout requests. After P0 and P1.

## Explicitly out of this cycle

- Extending `xstore` or adding ownership unlocks.
- Vendoring game files, console SDKs, or a new closed-source runtime.
- Claiming a GPU, a Windows version, or a frame rate that was not run.
