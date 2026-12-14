#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(svg) = std::str::from_utf8(data) {
        let _ = djcs_assets::validate_safe_svg(svg);
    }
});
