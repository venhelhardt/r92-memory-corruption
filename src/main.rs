use core::num::NonZero;
use std::hint::black_box;

#[link(name = "System")]
unsafe extern "C" {
    fn malloc_size(ptr: *const core::ffi::c_void) -> usize;
    fn malloc_zone_from_ptr(ptr: *const core::ffi::c_void) -> *mut core::ffi::c_void;
}
unsafe fn first_u64<T>(v: &Vec<T>) -> u64 {
    unsafe { *(v.as_ptr() as *const u64) }
}

fn main() {
    for i in 0..50 {
        let v0: Vec<Option<(NonZero<u32>, u64, u64)>> = {
            let mut v = Vec::with_capacity(black_box(16));

            v.resize(16, None);
            v
        };
        let v1: Vec<Option<(NonZero<u32>, u64, u64)>> = std::vec::from_elem(None, black_box(16));
        let v2: Vec<Option<(NonZero<u32>, u64, u64)>> = {
            let mut v = Vec::with_capacity(black_box(16));

            v.resize(16, None);
            v
        };

        println!("========= [{i}]");
        println!(
            "v0 ptr={:p}, len={}, cap={}, malloc_zone={:p}, malloc_size={}, first_u64=0x{:016x}",
            v0.as_ptr(),
            v0.len(),
            v0.capacity(),
            unsafe { malloc_zone_from_ptr(v0.as_ptr() as *const _) },
            unsafe { malloc_size(v0.as_ptr() as *const _) },
            unsafe { first_u64(&v0) }
        );
        println!(
            "v1 ptr={:p}, len={}, cap={}, malloc_zone={:p}, malloc_size={}, first_u64=0x{:016x}",
            v1.as_ptr(),
            v1.len(),
            v1.capacity(),
            unsafe { malloc_zone_from_ptr(v1.as_ptr() as *const _) },
            unsafe { malloc_size(v1.as_ptr() as *const _) },
            unsafe { first_u64(&v1) }
        );
        println!(
            "v2 ptr={:p}, len={}, cap={}, malloc_zone={:p}, malloc_size={}, first_u64=0x{:016x}",
            v2.as_ptr(),
            v2.len(),
            v2.capacity(),
            unsafe { malloc_zone_from_ptr(v2.as_ptr() as *const _) },
            unsafe { malloc_size(v2.as_ptr() as *const _) },
            unsafe { first_u64(&v2) }
        );
        println!("drop v0");
        black_box(drop(v0));
        println!("drop v1");
        black_box(drop(v1));
        println!("drop v2");
        black_box(drop(v2));
    }
}
