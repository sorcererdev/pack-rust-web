//! Forms: what was wrong with one, field by field, for the template to show beside each input;
//! the parsers that read a field's text into its type; and the choices a `<select>` offers.
//!
//! Every parser has the shape `fn(&str) -> Result<T, String>`, and its message is the text the
//! person sees: `int("12")` is `Ok(12)`, `int("x")` is `Err("Enter a whole number")`.

use std::collections::BTreeMap;
use std::fmt::Display;
use std::str::FromStr;

use time::macros::format_description;
use time::{Date, OffsetDateTime, PrimitiveDateTime};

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

    /// These errors, and `message` for `field` when `refused` is true.
    ///
    /// Example: `errors.with_when(name.trim().is_empty(), "name", "Fill this in")`.
    pub fn with_when(
        self,
        refused: bool,
        field: &'static str,
        message: impl Into<String>,
    ) -> FieldErrors {
        if refused {
            self.with(field, message)
        } else {
            self
        }
    }

    /// The errors of a form read field by field: each field with its parser's message, or
    /// `None` when it read.
    ///
    /// Example: `FieldErrors::from_problems([("points", int("x").err())])` has
    /// `Enter a whole number` for `points`.
    pub fn from_problems(
        problems: impl IntoIterator<Item = (&'static str, Option<String>)>,
    ) -> FieldErrors {
        problems.into_iter().fold(
            FieldErrors::default(),
            |errors, (field, problem)| match problem {
                Some(message) => errors.with(field, message),
                None => errors,
            },
        )
    }

    /// Both sets of messages, field by field.
    pub fn merged(self, other: FieldErrors) -> FieldErrors {
        other
            .0
            .into_iter()
            .flat_map(|(field, messages)| messages.into_iter().map(move |m| (field, m)))
            .fold(self, |errors, (field, message)| errors.with(field, message))
    }

    /// `made` when it is `Ok` and these errors are empty; otherwise every message, these and
    /// `made`'s together, so a form shows all its problems at once.
    pub fn combined<T>(self, made: Result<T, FieldErrors>) -> Result<T, FieldErrors> {
        match made {
            Ok(value) => self.or_ok(value),
            Err(more) => Err(self.merged(more)),
        }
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

/// The message for a reference to a row that is not the person's own: another person's id is
/// refused the same way as a typo, so it is never stored.
pub const NOT_YOURS: &str = "Choose one of yours";

/// The message for a value another of the person's rows has already, on a unique field.
pub const TAKEN: &str = "Already taken";

/// The form's messages for a row a unique index refused: `TAKEN` on the first of the model's
/// `unique` fields that `columns` (the index's columns, from `RepoError::Conflict`) name. `None`
/// when they name none of them, so the conflict stays a storage error.
///
/// Example: with `columns` `["user_id", "name"]` and `unique` `&["name"]`, `name` gets
/// `Already taken`; with `unique` empty it is `None`.
pub fn conflict_errors(columns: &[String], unique: &[&'static str]) -> Option<FieldErrors> {
    unique
        .iter()
        .find(|field| columns.iter().any(|column| column == *field))
        .map(|field| FieldErrors::default().with(field, TAKEN))
}

/// Text that must be filled in, without the spaces around it.
///
/// Example: `text("  Back squat ")` is `Ok("Back squat")`; `text("  ")` is `Err("Fill this in")`.
pub fn text(typed: &str) -> Result<String, String> {
    let trimmed = typed.trim();
    if trimmed.is_empty() {
        Err("Fill this in".to_string())
    } else {
        Ok(trimmed.to_string())
    }
}

/// A whole number, such as `12` or `-3`.
pub fn int(typed: &str) -> Result<i64, String> {
    typed
        .trim()
        .parse()
        .map_err(|_| "Enter a whole number".to_string())
}

/// A number, such as `82.5`. `NaN` and the infinities are refused: they cannot be stored and
/// sorted like numbers.
pub fn float(typed: &str) -> Result<f64, String> {
    match typed.trim().parse::<f64>() {
        Ok(number) if number.is_finite() => Ok(number),
        _ => Err("Enter a number".to_string()),
    }
}

/// A checkbox: a ticked box sends `on`, an unticked one sends nothing (the form struct's field
/// is then empty), so empty is `false`. Any other text is refused.
///
/// Example: `boolean("on")` is `Ok(true)`, `boolean("")` is `Ok(false)`.
pub fn boolean(typed: &str) -> Result<bool, String> {
    match typed.trim() {
        "on" | "true" => Ok(true),
        "" | "false" => Ok(false),
        _ => Err("Tick it or leave it".to_string()),
    }
}

/// A date as `<input type="date">` sends it, ISO 8601: `2026-11-27`.
pub fn date(typed: &str) -> Result<Date, String> {
    Date::parse(typed.trim(), format_description!("[year]-[month]-[day]"))
        .map_err(|_| "Enter a date like 2026-11-27".to_string())
}

/// A date and time as `<input type="datetime-local">` sends it (`2026-11-27T18:30`, seconds
/// optional), read **as UTC**: the browser sends no time zone, and the app has no setting for
/// one yet. It is stored as RFC 3339.
///
/// Example: `datetime("2026-11-27T18:30")` is 2026-11-27 18:30 UTC.
pub fn datetime(typed: &str) -> Result<OffsetDateTime, String> {
    let typed = typed.trim();
    PrimitiveDateTime::parse(
        typed,
        format_description!("[year]-[month]-[day]T[hour]:[minute]"),
    )
    .or_else(|_| {
        PrimitiveDateTime::parse(
            typed,
            format_description!("[year]-[month]-[day]T[hour]:[minute]:[second]"),
        )
    })
    .map(PrimitiveDateTime::assume_utc)
    .map_err(|_| "Enter a date and time".to_string())
}

/// An id from a `<select>`: the text of one of the ids it offered.
///
/// Example: `id::<ProjectId>("0192f0c1-7c2e-7d3a-9b1e-4f5a6b7c8d9e")` is that project's id.
pub fn id<T: FromStr>(typed: &str) -> Result<T, String> {
    typed.trim().parse().map_err(|_| "Choose one".to_string())
}

/// A field that may be left empty: empty (or only spaces) is `None`, anything else is read by
/// `parse`.
///
/// Example: `optional("", int)` is `Ok(None)`; `optional("4", int)` is `Ok(Some(4))`.
pub fn optional<T>(
    typed: &str,
    parse: impl Fn(&str) -> Result<T, String>,
) -> Result<Option<T>, String> {
    if typed.trim().is_empty() {
        Ok(None)
    } else {
        parse(typed).map(Some)
    }
}

/// A stored value as its form field shows it again: `12`, `82.5`, `2026-11-27`, an id.
pub fn shown<T: Display>(value: &T) -> String {
    value.to_string()
}

/// A stored flag as its checkbox sends it: `on` when ticked, empty when not.
pub fn shown_bool(value: &bool) -> String {
    if *value { "on" } else { "" }.to_string()
}

/// A stored time as `<input type="datetime-local">` shows it, in UTC: `2026-11-27T18:30`.
pub fn shown_datetime(value: &OffsetDateTime) -> String {
    value
        .format(format_description!("[year]-[month]-[day]T[hour]:[minute]"))
        .unwrap_or_default()
}

/// An optional stored value as its field shows it: empty for `None`.
pub fn shown_optional<T>(value: &Option<T>, show: impl Fn(&T) -> String) -> String {
    value.as_ref().map(show).unwrap_or_default()
}

/// One option of a `<select>`: the value it sends and the text it shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub value: String,
    pub label: String,
}

/// The options of a `<select>`, in the order shown.
///
/// Example: `Choices::new([(id, "Back squat".to_string())]).label_of(id)` is `Back squat`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Choices(Vec<Choice>);

impl Choices {
    pub fn new<V: Display>(options: impl IntoIterator<Item = (V, String)>) -> Choices {
        let choices = options.into_iter().map(|(value, label)| Choice {
            value: value.to_string(),
            label,
        });
        Choices(choices.collect())
    }

    pub fn all(&self) -> &[Choice] {
        &self.0
    }

    /// The text of the option whose value is `value`; empty when none is.
    pub fn label_of(&self, value: impl Display) -> String {
        let value = value.to_string();
        self.0
            .iter()
            .find(|choice| choice.value == value)
            .map(|choice| choice.label.clone())
            .unwrap_or_default()
    }
}

/// A number of the type a method takes (`u32`, `i64`, `f64`, …), read from its field.
///
/// Example: `number::<u32>("12")` is `Ok(12)`; `number::<u32>("-1")` is `Enter a number`.
pub fn number<T: FromStr>(typed: &str) -> Result<T, String> {
    typed
        .trim()
        .parse()
        .map_err(|_| "Enter a number".to_string())
}
#[cfg(test)]
#[path = "form_test.rs"]
mod tests;
