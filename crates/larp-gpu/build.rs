//! Compiles D3D12 Memory Allocator and the layer's two C functions over it (`d3d12ma/`), for
//! `src/texheap.rs`. Only a Windows target has D3D12.

fn main() {
    println!("cargo:rerun-if-changed=d3d12ma");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut build = cc::Build::new();
    build
        .cpp(true)
        .std("c++17")
        // Avoid MSVC 17.10+ constexpr std::mutex ABI break (0xc0000005 in MSVCP140.dll!_Mtx_lock
        // on machines with Visual C++ Redistributable < 14.40).
        .define("_DISABLE_CONSTEXPR_MUTEX_CONSTRUCTOR", None)
        .include("d3d12ma")
        .file("d3d12ma/D3D12MemAlloc.cpp")
        .file("d3d12ma/shim.cpp")
        .warnings(false);
    // MinGW-w64's d3d12.h (GCC 13) ends D3D12_HEAP_FLAGS at
    // ALLOW_ONLY_RT_DS_TEXTURES. D3D12MA's JSON dump names the three flags
    // the Windows SDK adds next (0x100, 0x200, 0x400). The MSVC build uses
    // the SDK enum and must not get these macros, which would rewrite it.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
        // g++ rejects `enum &= int` from those macros. This is the JSON
        // dump in D3D12MA, not the allocator. MSVC does not get the flag.
        build.flag("-fpermissive");
        build
            .define(
                "D3D12_HEAP_FLAG_HARDWARE_PROTECTED",
                Some("((D3D12_HEAP_FLAGS)0x100)"),
            )
            .define(
                "D3D12_HEAP_FLAG_ALLOW_WRITE_WATCH",
                Some("((D3D12_HEAP_FLAGS)0x200)"),
            )
            .define(
                "D3D12_HEAP_FLAG_ALLOW_SHADER_ATOMICS",
                Some("((D3D12_HEAP_FLAGS)0x400)"),
            );
        // The final link (scripts/mingw-link.sh, gnu target only) appends
        // -luuid and -lmingw32. ld is single-pass, libgcc's win32 thread
        // helper references __mingwthr_key_dtor after -lmingw32 was scanned,
        // and IID_IUnknown lives in libuuid. MSVC does not use that script.
    }
    build.compile("larp_d3d12ma");
}
