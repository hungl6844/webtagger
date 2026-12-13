#[no_mangle]
pub extern "C" fn fopen(_filename: *const i8, _mode: *const i8) -> *mut crate::FileHandle {
    crate::FILE.with_borrow_mut(|file| {
        let state = match file.as_mut() {
            Some(state) => state,
            None => return std::ptr::null_mut(),
        };

        state.position = 0;
        state.handle.as_mut()
    })
}

#[no_mangle]
pub extern "C" fn fseek(
    _file: *mut crate::FileHandle,
    offset: std::os::raw::c_long,
    whence: i32,
) -> i32 {
    const SEEK_CUR: i32 = 1;
    const SEEK_END: i32 = 2;
    const SEEK_SET: i32 = 0;

    crate::FILE.with_borrow_mut(|file| {
        let state = match file.as_mut() {
            Some(state) => state,
            None => return -1,
        };

        let len = state.data.len() as std::os::raw::c_long;
        let current = state.position as std::os::raw::c_long;
        let new_position = match whence {
            SEEK_SET => offset,
            SEEK_CUR => current.saturating_add(offset),
            SEEK_END => len.saturating_add(offset),
            _ => return -1,
        };

        if new_position < 0 || new_position > len {
            return -1;
        }

        state.position = new_position as usize;
        0
    })
}

#[no_mangle]
pub extern "C" fn fclose(_file: *mut crate::FileHandle) -> i32 {
    crate::FILE.with_borrow_mut(|file| {
        if let Some(state) = file.as_mut() {
            state.position = 0;
        }
    });
    0
}

#[no_mangle]
pub extern "C" fn fread(
    ptr: *mut std::ffi::c_void,
    size: usize,
    count: usize,
    _file: *mut crate::FileHandle,
) -> usize {
    if ptr.is_null() || size == 0 || count == 0 {
        return 0;
    }

    crate::FILE.with_borrow_mut(|file| {
        let state = match file.as_mut() {
            Some(state) => state,
            None => return 0,
        };

        let requested = size.saturating_mul(count);
        let available = state.data.len().saturating_sub(state.position);
        let bytes_to_copy = requested.min(available);

        unsafe {
            core::ptr::copy_nonoverlapping(
                state.data.as_ptr().add(state.position),
                ptr as *mut u8,
                bytes_to_copy,
            );
        }

        state.position += bytes_to_copy;
        bytes_to_copy / size
    })
}
