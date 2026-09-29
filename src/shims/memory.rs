use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::{Mutex, OnceLock};

fn allocation_registry() -> &'static Mutex<HashMap<usize, usize>> {
    static ALLOCATIONS: OnceLock<Mutex<HashMap<usize, usize>>> = OnceLock::new();
    ALLOCATIONS.get_or_init(|| Mutex::new(HashMap::new()))
}

#[no_mangle]
pub extern "C" fn malloc(size: usize) -> *mut c_void {
    let layout = match std::alloc::Layout::from_size_align(size, std::mem::align_of::<u8>()) {
        Ok(layout) => layout,
        Err(_) => return core::ptr::null_mut(),
    };

    let ptr = unsafe { std::alloc::alloc(layout) };
    if !ptr.is_null() {
        allocation_registry()
            .lock()
            .unwrap()
            .insert(ptr as usize, size);
    }

    ptr as *mut c_void
}

#[no_mangle]
pub extern "C" fn free(ptr: *mut c_void) {
    if ptr.is_null() {
        return;
    }

    let size = match allocation_registry()
        .lock()
        .unwrap()
        .remove(&(ptr as usize))
    {
        Some(size) => size,
        None => return,
    };

    if let Ok(layout) = std::alloc::Layout::from_size_align(size, std::mem::align_of::<u8>()) {
        unsafe { std::alloc::dealloc(ptr as *mut u8, layout) }
    }
}

#[no_mangle]
pub extern "C" fn calloc(num: usize, size: usize) -> *mut c_void {
    let total = match num.checked_mul(size) {
        Some(v) => v,
        None => return core::ptr::null_mut(),
    };

    let layout = match std::alloc::Layout::from_size_align(total, std::mem::align_of::<u8>()) {
        Ok(v) => v,
        Err(_) => return core::ptr::null_mut(),
    };

    let ptr = unsafe { std::alloc::alloc_zeroed(layout) };
    if !ptr.is_null() {
        allocation_registry()
            .lock()
            .unwrap()
            .insert(ptr as usize, total);
    }

    ptr as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn memset(dest: *mut c_void, value: i32, count: usize) -> *mut c_void {
    unsafe {
        core::ptr::write_bytes(dest as *mut u8, value as u8, count);
    }
    dest
}

#[no_mangle]
pub unsafe extern "C" fn memcpy(
    dest: *mut c_void,
    src: *const c_void,
    count: usize,
) -> *mut c_void {
    unsafe {
        core::ptr::copy_nonoverlapping(src as *const u8, dest as *mut u8, count);
    }
    dest
}

#[no_mangle]
pub unsafe extern "C" fn memcmp(s1: *const c_void, s2: *const c_void, count: usize) -> i32 {
    unsafe {
        let slice1 = std::slice::from_raw_parts(s1 as *const u8, count);
        let slice2 = std::slice::from_raw_parts(s2 as *const u8, count);
        for (b1, b2) in slice1.iter().zip(slice2.iter()) {
            if b1 != b2 {
                return (*b1 as i32) - (*b2 as i32);
            }
        }
    }
    0
}

#[no_mangle]
pub extern "C" fn alloca(size: usize) -> *mut c_void {
    malloc(size)
}

#[no_mangle]
pub unsafe extern "C" fn memmove(
    dest: *mut c_void,
    src: *const c_void,
    count: usize,
) -> *mut c_void {
    unsafe {
        core::ptr::copy(src as *const u8, dest as *mut u8, count);
    }
    dest
}

#[no_mangle]
pub extern "C" fn realloc(ptr: *mut c_void, new_size: usize) -> *mut c_void {
    if new_size == 0 {
        free(ptr);
        return core::ptr::null_mut();
    }

    if ptr.is_null() {
        return malloc(new_size);
    }

    let new_ptr = malloc(new_size);
    if new_ptr.is_null() {
        return core::ptr::null_mut();
    }

    let old_size = allocation_registry()
        .lock()
        .unwrap()
        .get(&(ptr as usize))
        .copied()
        .unwrap_or(0);

    let copy_size = std::cmp::min(old_size, new_size);
    unsafe {
        memcpy(new_ptr, ptr as *const c_void, copy_size);
    }

    free(ptr);
    new_ptr
}
