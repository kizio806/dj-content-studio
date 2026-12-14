---
name: fuzz-testing
description: Author and run fuzz harnesses with seed corpora and minimized regression tests for untrusted parsers and path/range boundaries.
---

# Skill: Fuzz Testing

- **When to use**: Hardening untrusted parsers (`rekordbox` XML, `ThemeConfig` JSON, SVG safety validator, `resolve_safe_path`, HTTP `Range` header parser).
- **Required context**: `.agents/rules/tauri-security.md`, `.agents/rules/testing.md`.
- **Prerequisites**: Bounded deterministic target APIs isolated from global side effects.

## Procedure

1. Select parsing boundaries accepting untrusted inputs without OS writes (`parse_rekordbox_xml_str`, `validate_safe_svg`, `parse_byte_range_header`, `resolve_safe_path`).
2. Configure `fuzz/` Cargo harnesses targeting `libfuzzer-sys` / `cargo-fuzz` cleanly (Linux nightly when running `cargo fuzz`).
3. Maintain compact seed corpora covering valid edge cases and malformed inputs.
4. Capture any crash or hang as a deterministic unit test inside the target crate so regressions never depend solely on fuzzing.

- **Expected outputs**: Reproducible fuzz harnesses under `fuzz/`, seed corpus, and unit regression tests.
- **Verification**: `cargo check` across fuzz targets (when standalone) + bounded `cargo fuzz run` on Linux when `cargo-fuzz` + nightly toolchain are available.
- **Failure handling**: Never require `cargo-fuzz` inside standard Windows/PR CI checks.
- **Related**: `.agents/skills/security-review/SKILL.md`, `.agents/workflows/security-review.md`.
