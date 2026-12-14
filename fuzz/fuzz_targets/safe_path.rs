#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(rel) = std::str::from_utf8(data) {
        let base = std::env::temp_dir().join("djcs-fuzz-base");
        let _ = djcs_storage::resolve_safe_path(&base, rel);
    }
});
