//! The text form of the numbers (08b, "The text form").

use crate::places::number::{Decimal, round_up};

fn text(value: f64) -> String {
    Decimal::of(value).to_string()
}

#[test]
fn the_text_form_has_no_plus_no_exponent_and_no_trailing_point_zero() {
    assert_eq!(text(30.0), "30");
    assert_eq!(text(30.5), "30.5");
    assert_eq!(text(-4.2), "-4.2");
    assert_eq!(text(0.1), "0.1");
    assert_eq!(text(0.0), "0");
    assert_eq!(text(-0.0), "0");
    assert_eq!(text(-0.04), "0");
    assert_eq!(text(-0.06), "-0.1");
    assert_eq!(text(1234.56), "1234.6");
    assert_eq!(text(-0.5), "-0.5");
}

#[test]
fn a_value_exactly_halfway_goes_up_also_when_it_is_negative() {
    // round(−2.5) = −2: −0.25 is −2.5 tenths.
    assert_eq!(Decimal::of(-0.25).tenths(), -2);
    assert_eq!(Decimal::of(0.25).tenths(), 3);
    assert_eq!(text(93.24), "93.2");
    assert_eq!(text(170.76), "170.8");
    assert_eq!(text(707.62), "707.6");
}

#[test]
fn the_size_of_the_picture_is_rounded_up() {
    assert_eq!(round_up(978.0), 978);
    assert_eq!(round_up(978.1), 979);
    assert_eq!(round_up(-3.0), 0);
}

#[test]
fn a_rounded_value_keeps_its_tenths() {
    let value = Decimal::of(646.8);
    assert_eq!(value.tenths(), 6468);
    assert!(!value.is_whole());
    assert!((value.value() - 646.8).abs() < 1e-9);
    assert!(Decimal::of(30.0).is_whole());
}
