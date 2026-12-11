//! libdeflate's whole-buffer zlib decompression (libdeflate 1.27, Eric Biggers, MIT), built from its source folder
//! by `build.rs`, behind a small safe type: one decompressor per thread.

use std::ffi::c_void;

unsafe extern "C" {
    fn libdeflate_alloc_decompressor() -> *mut c_void;
    fn libdeflate_free_decompressor(d: *mut c_void);
    fn libdeflate_zlib_decompress_ex(
        d: *mut c_void,
        input: *const c_void,
        in_nbytes: usize,
        out: *mut c_void,
        out_nbytes_avail: usize,
        actual_in_nbytes_ret: *mut usize,
        actual_out_nbytes_ret: *mut usize,
    ) -> i32;
}

/// What a decompression ended with (`enum libdeflate_result`): 1 bad data, 2 short output (not given when the
/// actual size is asked for), 3 insufficient space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Error(pub i32);

/// A decompressor (a few KB of tables); not shared between threads.
pub struct Decompressor(*mut c_void);

impl Decompressor {
    pub fn new() -> Option<Decompressor> {
        // SAFETY: a plain call; null when out of memory.
        let d = unsafe { libdeflate_alloc_decompressor() };
        (!d.is_null()).then_some(Decompressor(d))
    }

    /// Decompresses the zlib stream at the start of `input` into `out`: the bytes written (the stream may be
    /// shorter than `out`; bytes after the stream in `input` are left alone). Its Adler-32 is checked.
    pub fn zlib(&mut self, input: &[u8], out: &mut [u8]) -> Result<usize, Error> {
        let (mut used, mut written) = (0usize, 0usize);
        // SAFETY: a live decompressor; the input and output hold what is passed.
        let r = unsafe {
            libdeflate_zlib_decompress_ex(
                self.0,
                input.as_ptr().cast(),
                input.len(),
                out.as_mut_ptr().cast(),
                out.len(),
                &mut used,
                &mut written,
            )
        };
        if r == 0 { Ok(written) } else { Err(Error(r)) }
    }
}

impl Drop for Decompressor {
    fn drop(&mut self) {
        // SAFETY: the decompressor this owns.
        unsafe { libdeflate_free_decompressor(self.0) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// zlib wrappers produced by Python's `zlib.compress` (wbits 15).
    const STREAM_A: &[u8] = &[
        120, 156, 43, 203, 79, 201, 78, 84, 200, 201, 76, 74, 73, 77, 203, 73, 44, 73, 85, 40, 74,
        45, 45, 78, 85, 112, 44, 27, 21, 31, 21, 31, 130, 226, 0, 123, 236, 11, 4,
    ];
    const PLAIN_A: &[u8] = b"vodka libdeflate reuse A";
    const STREAM_B: &[u8] = &[
        120, 156, 99, 96, 100, 98, 102, 97, 101, 99, 231, 224, 228, 226, 230, 225, 229, 227, 23,
        16, 20, 18, 22, 17, 21, 19, 151, 144, 148, 146, 150, 145, 149, 147, 87, 80, 84, 82, 86, 81,
        85, 83, 215, 208, 212, 210, 214, 209, 213, 211, 55, 48, 52, 50, 54, 49, 53, 51, 183, 176,
        180, 178, 182, 177, 181, 179, 119, 112, 116, 114, 118, 113, 117, 115, 247, 240, 244, 242,
        246, 241, 245, 243, 15, 8, 12, 10, 14, 9, 13, 11, 143, 136, 140, 138, 142, 137, 141, 139,
        79, 72, 76, 74, 78, 73, 77, 75, 207, 200, 204, 202, 206, 201, 205, 203, 47, 40, 44, 42, 46,
        41, 45, 43, 175, 168, 172, 170, 174, 169, 173, 171, 111, 104, 108, 106, 110, 105, 109, 107,
        239, 232, 236, 234, 238, 233, 237, 235, 159, 48, 113, 210, 228, 41, 83, 167, 77, 159, 49,
        115, 214, 236, 57, 115, 231, 205, 95, 176, 112, 209, 226, 37, 75, 151, 45, 95, 177, 114,
        213, 234, 53, 107, 215, 173, 223, 176, 113, 211, 230, 45, 91, 183, 109, 223, 177, 115, 215,
        238, 61, 123, 247, 237, 63, 112, 240, 208, 225, 35, 71, 143, 29, 63, 113, 242, 212, 233,
        51, 103, 207, 157, 191, 112, 241, 210, 229, 43, 87, 175, 93, 191, 113, 243, 214, 237, 59,
        119, 239, 221, 127, 240, 240, 209, 227, 39, 79, 159, 61, 127, 241, 242, 213, 235, 55, 111,
        223, 189, 255, 240, 241, 211, 231, 47, 95, 191, 125, 255, 241, 243, 215, 239, 63, 127, 255,
        253, 103, 24, 245, 255, 168, 255, 71, 176, 255, 1, 228, 201, 254, 16,
    ];

    fn plain_a() -> Vec<u8> {
        PLAIN_A.repeat(30)
    }

    fn plain_b() -> Vec<u8> {
        (0u8..=255).cycle().take(1024).collect()
    }

    fn inflate(d: &mut Decompressor, input: &[u8], expected: usize) -> Vec<u8> {
        let mut out = vec![0u8; expected];
        let written = d.zlib(input, &mut out).expect("zlib stream");
        assert_eq!(written, expected);
        out
    }

    #[test]
    fn one_decompressor_reuses_across_streams() {
        let mut d = Decompressor::new().expect("decompressor");
        let a = plain_a();
        let b = plain_b();
        assert_eq!(inflate(&mut d, STREAM_A, a.len()), a);
        assert_eq!(inflate(&mut d, STREAM_A, a.len()), a);
        assert_eq!(inflate(&mut d, STREAM_B, b.len()), b);
        assert_eq!(inflate(&mut d, STREAM_A, a.len()), a);
        assert!(
            d.zlib(&STREAM_A[..STREAM_A.len() - 1], &mut vec![0u8; a.len()])
                .is_err()
        );
        assert_eq!(
            inflate(&mut d, STREAM_B, b.len()),
            b,
            "a failed stream leaves the decompressor usable"
        );
    }
}
