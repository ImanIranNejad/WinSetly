//! Computer-name generation. Names follow the NetBIOS limit of 15 chars,
//! use only letters, digits and hyphens, and are derived from the machine
//! serial by default so a fleet names itself consistently.

use crate::error::{invalid, Result};
use crate::profile::{HostnamePattern, HostnameSource};

pub const MAX_HOSTNAME_LEN: usize = 15;

/// Keep only hostname-safe characters, uppercased.
pub fn sanitize(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .map(|c| c.to_ascii_uppercase())
        .collect::<String>()
        .trim_matches('-')
        .to_string()
}

pub fn validate(name: &str) -> Result<()> {
    if name.is_empty() || name.len() > MAX_HOSTNAME_LEN {
        return invalid("computer name must be 1-15 characters");
    }
    if name != sanitize(name) || name.starts_with('-') || name.ends_with('-') {
        return invalid("computer name may only contain letters, digits and hyphens");
    }
    if name.chars().all(|c| c.is_ascii_digit()) {
        return invalid("computer name must not be all digits");
    }
    Ok(())
}

/// Generate a name from the profile pattern. `serial` is the machine serial
/// (may be empty on some hardware) and `username` the operator's account.
pub fn generate(pattern: &HostnamePattern, serial: &str, username: &str) -> String {
    if pattern.source == HostnameSource::Fixed {
        let fixed = sanitize(&pattern.fixed_name);
        if !fixed.is_empty() {
            return truncate(&fixed);
        }
    }
    let base = match pattern.source {
        HostnameSource::Username => sanitize(username),
        _ => {
            let cleaned = sanitize(serial);
            // The last 6 chars of a serial are the distinctive part.
            let tail: String = cleaned
                .chars()
                .rev()
                .take(6)
                .collect::<String>()
                .chars()
                .rev()
                .collect();
            if tail.is_empty() {
                "PC".to_string()
            } else {
                tail
            }
        }
    };
    let prefix = sanitize(&pattern.prefix);
    let name = if prefix.is_empty() {
        base
    } else {
        format!("{prefix}-{base}")
    };
    truncate(&name)
}

fn truncate(name: &str) -> String {
    let mut out: String = name.chars().take(MAX_HOSTNAME_LEN).collect();
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        "PC".to_string()
    } else {
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pattern(prefix: &str) -> HostnamePattern {
        HostnamePattern {
            prefix: prefix.to_string(),
            source: HostnameSource::Serial,
            fixed_name: String::new(),
        }
    }

    #[test]
    fn blank_prefix_uses_serial_tail() {
        assert_eq!(generate(&pattern(""), "S4PTNJ0R502318", "Admin"), "502318");
    }

    #[test]
    fn prefix_is_configurable() {
        assert_eq!(
            generate(&pattern("lab"), "ABC123456", "Admin"),
            "LAB-123456"
        );
    }

    #[test]
    fn missing_serial_falls_back() {
        assert_eq!(generate(&pattern(""), "", "Admin"), "PC");
        assert_eq!(generate(&pattern("ws"), "  ", "Admin"), "WS-PC");
    }

    #[test]
    fn long_names_are_truncated_to_15() {
        let name = generate(&pattern("verylongprefix"), "ABC123456", "Admin");
        assert!(name.len() <= 15);
        validate(&name).unwrap();
    }

    #[test]
    fn validation_rules() {
        assert!(validate("LAB-01").is_ok());
        assert!(validate("").is_err());
        assert!(validate("has space").is_err());
        assert!(validate("123456").is_err());
        assert!(validate("this-name-is-way-too-long").is_err());
    }
}
