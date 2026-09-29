use std::ffi::c_void;
use std::os::raw::c_char;

#[no_mangle]
pub extern "C" fn memchr(s: *const c_void, c: i32, count: usize) -> *mut c_void {
    if s.is_null() {
        return core::ptr::null_mut();
    }

    let target = c as u8;
    unsafe {
        let bytes = std::slice::from_raw_parts(s as *const u8, count);
        for (index, byte) in bytes.iter().enumerate() {
            if *byte == target {
                return (s as *const u8).add(index) as *mut c_void;
            }
        }
    }

    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "C" fn strlen(s: *const c_char) -> usize {
    if s.is_null() {
        return 0;
    }
    let mut len = 0;
    unsafe {
        while *s.add(len) != 0 {
            len += 1;
        }
    }
    len
}

#[no_mangle]
pub extern "C" fn strcmp(s1: *const c_char, s2: *const c_char) -> i32 {
    unsafe {
        let mut i = 0;
        loop {
            let c1 = *s1.add(i);
            let c2 = *s2.add(i);
            if c1 != c2 || c1 == 0 || c2 == 0 {
                return (c1 as i32) - (c2 as i32);
            }
            i += 1;
        }
    }
}

#[no_mangle]
pub extern "C" fn strcpy(dest: *mut c_char, src: *const c_char) -> *mut c_char {
    unsafe {
        let mut i = 0;
        loop {
            let c = *src.add(i);
            *dest.add(i) = c;
            if c == 0 {
                break;
            }
            i += 1;
        }
    }
    dest
}

#[no_mangle]
pub extern "C" fn strcat(dest: *mut c_char, src: *const c_char) -> *mut c_char {
    unsafe {
        let mut dest_len = 0;
        while *dest.add(dest_len) != 0 {
            dest_len += 1;
        }
        let mut i = 0;
        loop {
            let c = *src.add(i);
            *dest.add(dest_len + i) = c;
            if c == 0 {
                break;
            }
            i += 1;
        }
    }
    dest
}
