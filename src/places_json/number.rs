//! The text form of a number of the places (08b).

use serde::{Serialize, Serializer};

use ikarita_core::Decimal;

/// A number in the text form of 08b: an integer when it has no tenths,
/// else a number with one decimal. serde_json writes the shortest text
/// that gives the same floating-point number, which for r / 10 is the
/// text of 08b; a test checks it.
#[derive(Clone, Copy)]
pub struct Number(pub Decimal);

impl Serialize for Number {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.0.is_whole() {
            serializer.serialize_i64(self.0.tenths() / 10)
        } else {
            serializer.serialize_f64(self.0.value())
        }
    }
}

#[cfg(test)]
mod tests {
    use ikarita_core::Decimal;

    use super::Number;

    #[test]
    fn each_number_has_the_text_form_of_08b_in_json() {
        for tenths in -200_000..=200_000 {
            let value = Decimal::from_tenths(tenths);
            let json = serde_json::to_string(&Number(value)).expect("a number serializes");
            assert_eq!(json, value.to_string());
        }
    }
}
