use std::ffi::c_void;
use std::os::raw::c_long;

#[no_mangle]
pub extern "C" fn floor(x: f64) -> f64 {
    x.floor()
}

#[no_mangle]
pub extern "C" fn ceil(x: f64) -> f64 {
    x.ceil()
}

#[no_mangle]
pub extern "C" fn sqrt(x: f64) -> f64 {
    x.sqrt()
}

#[no_mangle]
pub extern "C" fn sin(x: f64) -> f64 {
    x.sin()
}

#[no_mangle]
pub extern "C" fn cos(x: f64) -> f64 {
    x.cos()
}

#[no_mangle]
pub extern "C" fn asin(x: f64) -> f64 {
    x.asin()
}

#[no_mangle]
pub extern "C" fn acos(x: f64) -> f64 {
    x.acos()
}

#[no_mangle]
pub extern "C" fn atan(x: f64) -> f64 {
    x.atan()
}

#[no_mangle]
pub extern "C" fn labs(x: c_long) -> c_long {
    x.abs()
}

#[no_mangle]
pub extern "C" fn fabs(x: f64) -> f64 {
    x.abs()
}

#[no_mangle]
pub extern "C" fn qsort(
    base: *mut c_void,
    nmemb: usize,
    size: usize,
    compar: unsafe extern "C" fn(*const c_void, *const c_void) -> i32,
) {
    unsafe {
        let slice = std::slice::from_raw_parts_mut(base as *mut u8, nmemb * size);
        slice.sort_unstable_by(|a, b| {
            let a_ptr = a as *const u8 as *const c_void;
            let b_ptr = b as *const u8 as *const c_void;
            let result = compar(a_ptr, b_ptr);
            result.cmp(&0)
        });
    }
}

#[no_mangle]
pub extern "C" fn rint(x: f64) -> f64 {
    x.round()
}

#[no_mangle]
pub extern "C" fn log(x: f64) -> f64 {
    x.ln()
}

#[no_mangle]
pub extern "C" fn exp(x: f64) -> f64 {
    x.exp()
}

#[no_mangle]
pub extern "C" fn abs(x: i32) -> i32 {
    x.abs()
}

#[no_mangle]
pub extern "C" fn exit(status: i32) -> ! {
    std::process::exit(status)
}
