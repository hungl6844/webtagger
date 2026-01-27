use std::ffi::CStr;
use std::io::Cursor;
use std::os::raw::c_char;
use std::panic;

#[no_mangle]
pub extern "C" fn process_file_c(
    file_name: *const c_char,
    file_data: *const u8,
    file_size: usize,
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
        Ok(_) => 0,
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

    let title = meta.title().unwrap_or_default().to_string();
    println!("Title: {}", title);
    Ok(title)
}
