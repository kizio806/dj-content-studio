use djcs_domain::{DomainError, DomainResult};

fn validate_required_text(raw: &str, field_name: &str, max_len: usize) -> DomainResult<String> {
    let trimmed = raw.trim();
    let count = trimmed.chars().count();
    if count == 0 || count > max_len {
        return Err(DomainError::validation(format!(
            "{field_name} must be between 1 and {max_len} characters"
        )));
    }
    Ok(trimmed.to_string())
}

fn validate_optional_text(
    raw: Option<&str>,
    field_name: &str,
    max_len: usize,
) -> DomainResult<Option<String>> {
    match raw.map(str::trim).filter(|s| !s.is_empty()) {
        None => Ok(None),
        Some(trimmed) => {
            if trimmed.chars().count() > max_len {
                return Err(DomainError::validation(format!(
                    "{field_name} must be between 1 and {max_len} characters"
                )));
            }
            Ok(Some(trimmed.to_string()))
        }
    }
}

pub fn validate_project_name(raw: &str) -> DomainResult<String> {
    validate_required_text(raw, "Project name", 120)
}

pub fn validate_folder_name(raw: &str) -> DomainResult<String> {
    validate_required_text(raw, "Folder name", 60)
}

pub fn validate_track_title(raw: &str) -> DomainResult<String> {
    validate_required_text(raw, "Track title", 120)
}

pub fn validate_optional_artist(raw: Option<&str>) -> DomainResult<Option<String>> {
    validate_optional_text(raw, "Track artist", 120)
}

pub fn validate_brand_override(raw: Option<&str>) -> DomainResult<Option<String>> {
    validate_optional_text(raw, "Brand label override", 40)
}
