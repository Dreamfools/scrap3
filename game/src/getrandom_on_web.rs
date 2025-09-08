use sapp_jsutils::JsObject;

unsafe extern "C" {
    fn macroquad_js_get_random_buffer(length: usize) -> JsObject;
}

/// Required by `getrandom` crate.
fn getrandom(buf: &mut [u8]) -> Result<(), getrandom::Error> {
    let obj = unsafe { macroquad_js_get_random_buffer(buf.len()) };
    let mut bytes = Vec::with_capacity(buf.len());
    obj.to_byte_buffer(&mut bytes);

    for (target, data) in buf.iter_mut().zip(bytes) {
        *target = data;
    }
    Ok(())
}

#[unsafe(no_mangle)]
unsafe extern "Rust" fn __getrandom_v03_custom(
    dest: *mut u8,
    len: usize,
) -> Result<(), getrandom::Error> {
    let buf = unsafe {
        // fill the buffer with zeros
        core::ptr::write_bytes(dest, 0, len);
        // create mutable byte slice
        core::slice::from_raw_parts_mut(dest, len)
    };
    getrandom(buf)
}
