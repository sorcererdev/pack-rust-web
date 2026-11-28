//! Ids: a UUIDv7 (time-ordered, RFC 9562) in a type of its own per kind of record, stored as
//! TEXT. `id_newtype!(WorkoutId);` makes `WorkoutId`, so a workout's id cannot be passed where a
//! user's is expected.

/// Declares an id type: `id_newtype!(UserId);` makes `UserId` with `UserId::new()` (a fresh
/// UUIDv7), `Display` and `FromStr` (the hyphenated text), serde, and sqlx's TEXT encoding.
///
/// Example: `UserId::new().to_string()` is like `0192f0c1-7c2e-7d3a-9b1e-4f5a6b7c8d9e`.
#[macro_export]
macro_rules! id_newtype {
    ($name:ident) => {
        #[derive(
            Debug,
            Clone,
            Copy,
            PartialEq,
            Eq,
            Hash,
            PartialOrd,
            Ord,
            serde::Serialize,
            serde::Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(uuid::Uuid);

        impl $name {
            /// A new id, ordered after every id made before it.
            #[allow(clippy::new_without_default)]
            pub fn new() -> $name {
                $name(uuid::Uuid::now_v7())
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                self.0.hyphenated().fmt(f)
            }
        }

        impl std::str::FromStr for $name {
            type Err = uuid::Error;

            fn from_str(text: &str) -> Result<$name, uuid::Error> {
                uuid::Uuid::parse_str(text).map($name)
            }
        }

        impl sqlx::Type<sqlx::Sqlite> for $name {
            fn type_info() -> sqlx::sqlite::SqliteTypeInfo {
                <uuid::fmt::Hyphenated as sqlx::Type<sqlx::Sqlite>>::type_info()
            }
        }

        impl<'q> sqlx::Encode<'q, sqlx::Sqlite> for $name {
            fn encode_by_ref(
                &self,
                buffer: &mut sqlx::sqlite::SqliteArgumentsBuffer,
            ) -> Result<sqlx::encode::IsNull, sqlx::error::BoxDynError> {
                <uuid::fmt::Hyphenated as sqlx::Encode<'q, sqlx::Sqlite>>::encode_by_ref(
                    &self.0.hyphenated(),
                    buffer,
                )
            }
        }

        impl<'r> sqlx::Decode<'r, sqlx::Sqlite> for $name {
            fn decode(
                value: sqlx::sqlite::SqliteValueRef<'r>,
            ) -> Result<$name, sqlx::error::BoxDynError> {
                let text =
                    <uuid::fmt::Hyphenated as sqlx::Decode<'r, sqlx::Sqlite>>::decode(value)?;
                Ok($name(text.into_uuid()))
            }
        }
    };
}

#[cfg(test)]
#[path = "ids_test.rs"]
mod tests;
