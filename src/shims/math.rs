use std::cmp::Ordering;
use std::ffi::c_void;
use std::os::raw::c_long;

#[no_mangle]
pub extern "C" fn floor(x: f64) -> f64 {
    libm::floor(x)
}

#[no_mangle]
pub extern "C" fn ceil(x: f64) -> f64 {
    libm::ceil(x)
}

#[no_mangle]
pub extern "C" fn sqrt(x: f64) -> f64 {
    libm::sqrt(x)
}

#[no_mangle]
pub extern "C" fn sin(x: f64) -> f64 {
    libm::sin(x)
}

#[no_mangle]
pub extern "C" fn cos(x: f64) -> f64 {
    libm::cos(x)
}

#[no_mangle]
pub extern "C" fn asin(x: f64) -> f64 {
    libm::asin(x)
}

#[no_mangle]
pub extern "C" fn acos(x: f64) -> f64 {
    libm::acos(x)
}

#[no_mangle]
pub extern "C" fn atan(x: f64) -> f64 {
    libm::atan(x)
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
    if base.is_null() || nmemb <= 1 || size == 0 {
        return;
    }

    unsafe {
        let raw_bytes = std::slice::from_raw_parts_mut(base as *mut u8, nmemb * size);
        let mut offsets: Vec<usize> = (0..nmemb).map(|i| i * size).collect();

        offsets.sort_unstable_by(|&a, &b| {
            let res = compar(
                raw_bytes.as_ptr().add(a) as *const c_void,
                raw_bytes.as_ptr().add(b) as *const c_void,
            );
            if res < 0 {
                Ordering::Less
            } else if res > 0 {
                Ordering::Greater
            } else {
                Ordering::Equal
            }
        });

        for i in 0..nmemb {
            let mut current = i;
            while offsets[current] != usize::MAX && offsets[current] != current * size {
                let next = offsets[current] / size;
                std::ptr::swap_nonoverlapping(
                    raw_bytes.as_mut_ptr().add(current * size),
                    raw_bytes.as_mut_ptr().add(next * size),
                    size,
                );
                current = std::mem::replace(&mut offsets[current], usize::MAX) / size;
            }
        }
    }
}

#[no_mangle]
pub extern "C" fn rint(x: f64) -> f64 {
    x.round()
}

#[no_mangle]
pub extern "C" fn log(x: f64) -> f64 {
    libm::log(x)
}

#[no_mangle]
pub extern "C" fn exp(x: f64) -> f64 {
    libm::exp(x)
}

#[no_mangle]
pub extern "C" fn abs(x: i32) -> i32 {
    x.abs()
}

#[no_mangle]
pub extern "C" fn exit(status: i32) -> ! {
    std::process::exit(status)
}
