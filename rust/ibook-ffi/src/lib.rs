//! C ABI boundary for `ibook-ffi`.
//!
//! All `unsafe` code in this crate is confined to this file: reading the
//! three incoming C strings and returning an allocated UTF-8 JSON buffer that
//! the GObject-Introspection caller frees via `g_free`.

mod dispatch;

use std::ffi::CStr;
use std::os::raw::c_char;

/// ABI version for the C entry points. Bump when the data protocol changes.
#[unsafe(no_mangle)]
pub extern "C" fn ibook_ffi_abi_version() -> u32 {
    1
}

/// Call one pure kernel operation.
///
/// Returns a malloc-allocated NUL-terminated JSON envelope:
/// `{"ok":true,"value":...}` or `{"ok":false,"error":"..."}`.
/// The caller owns the returned string; GObject-Introspection transfers it
/// back with `g_free`, which uses the same C allocator.
#[unsafe(no_mangle)]
pub extern "C" fn ibook_ffi_call(
    namespace: *const c_char,
    method: *const c_char,
    arguments_json: *const c_char,
) -> *mut c_char {
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if namespace.is_null() || method.is_null() || arguments_json.is_null() {
            return dispatch::error_envelope("TypeError: null pointer passed to ibook_ffi_call");
        }
        // SAFETY: the three pointers come from GJS and remain valid for this
        // call. Each is checked non-null above and must be NUL-terminated UTF-8.
        let (namespace, method, arguments) = unsafe {
            (
                CStr::from_ptr(namespace),
                CStr::from_ptr(method),
                CStr::from_ptr(arguments_json),
            )
        };
        match (namespace.to_str(), method.to_str(), arguments.to_str()) {
            (Ok(namespace), Ok(method), Ok(arguments)) => {
                dispatch::call(namespace, method, arguments)
            }
            _ => dispatch::error_envelope("TypeError: C string is not valid UTF-8"),
        }
    }));

    let text = match outcome {
        Ok(text) => text,
        Err(_) => dispatch::error_envelope("Rust panic in ibook_ffi_call"),
    };
    to_c_string(text)
}

fn to_c_string(text: String) -> *mut c_char {
    let bytes = text.into_bytes();
    // SAFETY: allocate exactly `bytes.len() + 1` bytes through libc so the GI
    // binding's `g_free` releases the same allocator. Copy the bytes and NUL.
    unsafe {
        let ptr = libc::malloc(bytes.len() + 1).cast::<u8>();
        if ptr.is_null() {
            return std::ptr::null_mut();
        }
        if !bytes.is_empty() {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
        }
        *ptr.add(bytes.len()) = 0;
        ptr.cast::<c_char>()
    }
}
