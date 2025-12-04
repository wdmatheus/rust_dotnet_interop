use base64::{Engine, engine::general_purpose};
use std::ffi::{CStr, CString};
use std::os::raw::c_char;

#[unsafe(no_mangle)]
pub extern "C" fn to_base_64(input: *const c_char) -> *mut c_char {
    if input.is_null() {
        return std::ptr::null_mut();
    }
    
    let c_str = unsafe { CStr::from_ptr(input) };
    let input_str = match c_str.to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };
    
    let encoded = to_base_64_int(input_str);
    
    match CString::new(encoded) {
        Ok(c_string) => c_string.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn from_base_64(input: *const c_char) -> *mut c_char {
    if input.is_null() {
        return std::ptr::null_mut();
    }
    
    let c_str = unsafe { CStr::from_ptr(input) };
    let input_str = match c_str.to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };
    
    match from_base_64_int(input_str) {
        Ok(decoded_string) => match CString::new(decoded_string) {
            Ok(c_string) => c_string.into_raw(),
            Err(_) => std::ptr::null_mut(),
        },
        Err(_) => std::ptr::null_mut(),
    }    
}

#[unsafe(no_mangle)]
pub extern "C" fn free_string(s: *mut c_char) {
    if !s.is_null() {
        unsafe { drop(CString::from_raw(s)); }
    }
}

pub fn to_base_64_int(input: &str) -> String {
    general_purpose::STANDARD.encode(input)
}

pub fn from_base_64_int(input: &str) -> Result<String, String> {
    let decoded_bytes = match general_purpose::STANDARD.decode(input) {
        Ok(bytes) => bytes,
        Err(_) => return Err("Failed to decode base64".to_string()),
    };
    match String::from_utf8(decoded_bytes) {
        Ok(decoded_string) => Ok(decoded_string),
        Err(e) => Err(e.utf8_error().to_string()),
    }
}
