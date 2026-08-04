#[no_mangle]
pub extern "C" fn toupper(c: i32) -> i32 {
    if c >= 97 && c <= 122 {
        c - 32
    } else {
        c
    }
}
