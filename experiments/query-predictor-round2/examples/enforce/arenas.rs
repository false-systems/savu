//! Start the same trace with glibc's default arena policy or a one-arena cap.
use super::Result;
use serde_json::{Value, json};
use std::os::unix::process::CommandExt;
use std::{env, process::Command};

const ONE: &str = "glibc.malloc.arena_max=1";

// glibc reads its tunables at startup. Replace the launcher in its own
// cgroup so both arms follow the same startup path without a resident parent.
pub(super) fn launch(raw: &str, setting: &str) -> Result<()> {
    let mut cmd = Command::new(env::current_exe()?);
    cmd.args(["arena-trace", raw]).env_remove("GLIBC_TUNABLES");
    for (name, _) in env::vars_os() {
        if name.as_encoded_bytes().starts_with(b"MALLOC_") {
            cmd.env_remove(name);
        }
    }
    match setting {
        "default" => {}
        "one" => {
            cmd.env("GLIBC_TUNABLES", ONE);
        }
        _ => return Err("expected default or one".into()),
    }
    Err(cmd.exec().into())
}

// Capture only after the final memory samples, including the cgroup peak.
pub(super) fn report() -> Result<Value> {
    let setting = match env::var_os("GLIBC_TUNABLES") {
        None => "default",
        Some(s) if s == ONE => "one",
        _ => return Err("unexpected glibc tunables".into()),
    };
    if env::vars_os().any(|(k, _)| k.as_encoded_bytes().starts_with(b"MALLOC_")) {
        return Err("unexpected allocator override".into());
    }
    Ok(json!({"setting": setting, "xml": malloc_info_xml()?}))
}

#[allow(unsafe_code)]
fn malloc_info_xml() -> Result<String> {
    use std::ffi::{c_char, c_int, c_void};
    unsafe extern "C" {
        fn open_memstream(buf: *mut *mut c_char, len: *mut usize) -> *mut c_void;
        fn malloc_info(options: c_int, stream: *mut c_void) -> c_int;
        fn fclose(stream: *mut c_void) -> c_int;
        fn free(buf: *mut c_void);
    }
    let mut buf = std::ptr::null_mut();
    let mut len = 0;
    // SAFETY: Both output locations live until fclose. Only glibc accesses
    // them while the non-null stream is open. The stream is closed once.
    let status = unsafe {
        let stream = open_memstream(&raw mut buf, &raw mut len);
        if stream.is_null() {
            return Err(std::io::Error::last_os_error().into());
        }
        let status = malloc_info(0, stream);
        if fclose(stream) != 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        status
    };
    if buf.is_null() {
        return Err("missing malloc_info buffer".into());
    }
    // SAFETY: After successful close, glibc transfers a buffer with len
    // initialized bytes to us. Copy before freeing with the same allocator.
    let bytes = unsafe {
        let bytes = std::slice::from_raw_parts(buf.cast::<u8>(), len).to_vec();
        free(buf.cast());
        bytes
    };
    if status != 0 {
        return Err("malloc_info failed".into());
    }
    Ok(String::from_utf8(bytes)?)
}

#[cfg(test)]
mod tests {
    #[test]
    fn glibc_reports_at_least_the_main_arena() {
        let xml = super::malloc_info_xml().unwrap();
        assert!(xml.contains("<heap nr=\"0\">"));
        assert!(xml.trim_end().ends_with("</malloc>"));
    }
}
