#![no_main]

use djcs_templates::ThemeConfig;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data) {
        if let Ok(theme) = serde_json::from_str::<ThemeConfig>(text) {
            let _ = theme.validate();
        }
    }
});
