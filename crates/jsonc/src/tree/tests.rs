use super::Lines;

#[test]
fn a_line_counts_the_lf_bytes_before_the_byte() {
    let lines = Lines::new("a\r\nb\n\nc");
    assert_eq!(lines.line(0), 1);
    assert_eq!(lines.line(1), 1);
    assert_eq!(lines.line(2), 1);
    assert_eq!(lines.line(3), 2);
    assert_eq!(lines.line(5), 3);
    assert_eq!(lines.line(6), 4);
    assert_eq!(lines.line(100), 4);
}
