//! What was wrong with a form, field by field, for the template to show beside each input.

use std::collections::BTreeMap;

/// The messages for each field of a form that did not parse. Domain constructors return it; a
/// template asks `errors.for_field("email")`.
///
/// Example: `FieldErrors::default().with("email", "Enter an email address")` has one message for
/// `email` and none for any other field.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FieldErrors(BTreeMap<&'static str, Vec<String>>);

impl FieldErrors {
    /// These errors and one more message for `field`.
    pub fn with(self, field: &'static str, message: impl Into<String>) -> FieldErrors {
        let mut errors = self.0;
        errors.entry(field).or_default().push(message.into());
        FieldErrors(errors)
    }

    /// Both sets of messages, field by field.
    pub fn merged(self, other: FieldErrors) -> FieldErrors {
        other
            .0
            .into_iter()
            .flat_map(|(field, messages)| messages.into_iter().map(move |m| (field, m)))
            .fold(self, |errors, (field, message)| errors.with(field, message))
    }

    /// The messages for one field; none when it was fine.
    pub fn for_field(&self, field: &str) -> &[String] {
        self.0.get(field).map(Vec::as_slice).unwrap_or_default()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// `Ok(value)` when there are no messages, else these errors.
    pub fn or_ok<T>(self, value: T) -> Result<T, FieldErrors> {
        if self.is_empty() {
            Ok(value)
        } else {
            Err(self)
        }
    }
}

#[cfg(test)]
#[path = "form_test.rs"]
mod tests;
