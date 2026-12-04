//! A value of each plain type for the tests of use cases: the input a test gives a method or a
//! constructor when the value itself does not matter. A type of your own (a `Weight`) gets an
//! `impl Sample` of its own, beside this list or beside the type.
#![cfg(test)]

/// A value of this type that every rule accepts.
///
/// Example: `let input = LogSetWorkoutInput { reps: Sample::sample(), … };` gives `reps` 5.
pub trait Sample {
    fn sample() -> Self;
}

impl Sample for String {
    fn sample() -> String {
        crate::shared::test::sample_text()
    }
}

impl Sample for bool {
    fn sample() -> bool {
        true
    }
}

impl Sample for time::Date {
    fn sample() -> time::Date {
        time::macros::date!(2026 - 11 - 27)
    }
}

impl Sample for time::OffsetDateTime {
    fn sample() -> time::OffsetDateTime {
        time::macros::datetime!(2026 - 11 - 27 9:00 UTC)
    }
}

impl<T: Sample> Sample for Option<T> {
    fn sample() -> Option<T> {
        Some(T::sample())
    }
}

impl<T: Sample> Sample for Vec<T> {
    fn sample() -> Vec<T> {
        vec![T::sample()]
    }
}

/// `impl Sample` for each number type, with the value `5` (`5.0` for a fraction).
macro_rules! numbers {
    ($value:expr => $($number:ty),*) => {
        $(
            impl Sample for $number {
                fn sample() -> $number {
                    $value
                }
            }
        )*
    };
}

numbers!(5 => i64, i32, i16, i8, u64, u32, u16, u8, usize);
numbers!(5.0 => f64, f32);
