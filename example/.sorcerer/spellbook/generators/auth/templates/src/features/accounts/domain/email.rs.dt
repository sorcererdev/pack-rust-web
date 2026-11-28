//! An email address, checked and lower-cased, so the same address is one account.

use crate::shared::form::FieldErrors;

/// An address that has an `@` with text on both sides and a dot after it, at most 254
/// characters, lower-cased with the spaces around it removed.
///
/// Example: `Email::parse("  Ana@Example.TEST ")` is `ana@example.test`; `Email::parse("ana")`
/// is an error on the `email` field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Email(String);

impl Email {
    pub fn parse(text: &str) -> Result<Email, FieldErrors> {
        let address = text.trim().to_lowercase();
        if looks_like_an_address(&address) {
            Ok(Email(address))
        } else {
            Err(FieldErrors::default()
                .with("email", "Enter an email address, like ana@example.com"))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn looks_like_an_address(address: &str) -> bool {
    let Some((name, domain)) = address.split_once('@') else {
        return false;
    };
    address.len() <= 254
        && !name.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !address.contains(char::is_whitespace)
}

#[cfg(test)]
#[path = "email_test.rs"]
mod tests;
