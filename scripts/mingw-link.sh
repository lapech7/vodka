#!/bin/sh
# GNU ld is single-pass. Rust's windows-gnu target scans -lmingw32 before
# libgcc, so libgcc's win32 thread helper cannot see __mingwthr_key_dtor.
# D3D12MA also needs IID_IUnknown from libuuid. Append both. The MSVC
# release build does not use this linker.
exec x86_64-w64-mingw32-gcc "$@" -luuid -lmingw32
