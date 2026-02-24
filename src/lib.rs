use std::ffi::CStr;
use std::io::Cursor;
use std::os::raw::c_char;
use std::panic;

use serde::Serialize;
use base64::Engine;

#[derive(Serialize, Debug)]
struct Tag {
    title: Option<String>,
    artist: Option<String>,
    album: Option<String>,
    year: Option<String>,
    album_cover: Option<String>,
}

#[no_mangle]
pub extern "C" fn process_file_c(
    file_name: *const c_char,
    file_data: *const u8,
    file_size: usize,
    out: *mut *const c_char,
) -> i32 {
    panic::set_hook(Box::new(|panic_info| {
        eprintln!("Panic: {:?}", panic_info);
    }));

    if file_name.is_null() || file_data.is_null() {
        eprintln!("Error: null pointer");
        return -1;
    }

    let file_name = match unsafe { CStr::from_ptr(file_name).to_str() } {
        Ok(s) => s.to_string(),
        Err(_) => {
            eprintln!("Error: invalid UTF-8 in filename");
            return -2;
        }
    };

    let file_data = unsafe { std::slice::from_raw_parts(file_data, file_size).to_vec() };

    match process_file_impl(file_name, file_data) {
        Ok(tag) => {
            let c_string = std::ffi::CString::new(tag);
            match c_string {
                Ok(s) => unsafe {
                    *out = s.into_raw();
                    0
                },
                Err(e) => {
                    eprintln!("Error: {}", e);
                    -4
                }
            }
        }
        Err(e) => {
            eprintln!("Error: {}", e);
            -3
        }
    }
}

fn process_file_impl(
    file_name: String,
    file_data: Vec<u8>,
) -> Result<String, Box<dyn std::error::Error>> {
    println!("Processing file: {}", file_name);
    println!("File size: {} bytes", file_data.len());

    let ext = file_name.split(".").last().unwrap_or("");
    let meta = multitag::Tag::read_from(ext, Cursor::new(file_data))?;
    let album_info = meta.get_album_info();
    
    let tag = Tag {
        title: meta.title().map(|s| s.to_string()),
        artist: meta.artist().map(|s| s.to_string()),
        album: album_info.as_ref().and_then(|a| a.title.clone()),
        year: meta.date().map(|s| s.to_string()),
        album_cover: album_info.and_then(|a| a.cover.as_ref().map(|c| base64::prelude::BASE64_STANDARD.encode(&c.data))),
    };

    Ok(serde_json::to_string(&tag)?)
}
