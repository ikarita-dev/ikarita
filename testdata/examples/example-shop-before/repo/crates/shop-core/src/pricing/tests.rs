use super::*;

#[test]
fn a_large_quantity_has_the_discount() {
    assert_eq!(line_price(100, 10).cents, 950);
    assert_eq!(line_price(100, 9).cents, 900);
}
