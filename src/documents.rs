use std::{
    ffi::{c_char, CStr, OsStr},
    os::unix::ffi::OsStrExt,
    path::PathBuf,
    sync::{Mutex, OnceLock},
};

static PENDING: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
static CONTEXT: OnceLock<eframe::egui::Context> = OnceLock::new();

pub fn register() {
    extern "C" {
        fn json_register_document_receiver();
    }
    // Called on the main thread before AppKit begins launching.
    unsafe { json_register_document_receiver() };
}

pub fn attach(context: &eframe::egui::Context) {
    let _ = CONTEXT.set(context.clone());
}

#[no_mangle]
extern "C" fn json_open_document(path: *const c_char) {
    // AppKit owns the non-null, NUL-terminated path for the duration of this callback.
    let bytes = unsafe { CStr::from_ptr(path) }.to_bytes();
    PENDING
        .lock()
        .unwrap()
        .push(PathBuf::from(OsStr::from_bytes(bytes)));
    if let Some(context) = CONTEXT.get() {
        context.request_repaint();
    }
}

pub fn take_pending() -> Vec<PathBuf> {
    std::mem::take(&mut *PENDING.lock().unwrap())
}

extern "C" {
    fn json_choose_destination() -> *mut c_char;
    fn json_write_document(path: *const c_char, bytes: *const u8, length: usize) -> *mut c_char;
    fn free(pointer: *mut std::ffi::c_void);
}

// Both Cocoa functions return either null or a caller-owned strdup buffer.
fn take_bytes(pointer: *mut c_char) -> Option<Vec<u8>> {
    if pointer.is_null() {
        return None;
    }
    unsafe {
        let bytes = CStr::from_ptr(pointer).to_bytes().to_vec();
        free(pointer.cast());
        Some(bytes)
    }
}

pub fn choose_destination() -> Option<PathBuf> {
    use std::os::unix::ffi::OsStringExt;
    take_bytes(unsafe { json_choose_destination() })
        .map(|bytes| std::ffi::OsString::from_vec(bytes).into())
}

pub fn write(path: &std::path::Path, text: &str) -> std::io::Result<()> {
    let path = std::ffi::CString::new(path.as_os_str().as_bytes())?;
    let error = unsafe { json_write_document(path.as_ptr(), text.as_ptr(), text.len()) };
    match take_bytes(error) {
        Some(bytes) => Err(std::io::Error::other(
            String::from_utf8_lossy(&bytes).into_owned(),
        )),
        None => Ok(()),
    }
}
