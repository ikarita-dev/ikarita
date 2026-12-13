//! The hashes of 07a: the lines, the hash of a file, the Git LFS pointer
//! and the hash of a span.

use super::{
    Lines, file_hash, file_hash_streamed, lfs_oid, lines, merge_ranges, sha256_hex, span_hash,
};

const FILE: &[u8] = b"line 1\nmod a {\n    fn f() {}\n    mod b {\n    }\n}\nline 7\n";

#[test]
fn sha256_is_64_lowercase_hexadecimal_digits() {
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
}

#[test]
fn a_line_holds_its_lf_and_a_cr_is_a_normal_byte() {
    assert_eq!(lines(b"a\nb\r\nc"), vec![&b"a\n"[..], b"b\r\n", b"c"]);
    assert_eq!(
        lines(b"a\n"),
        vec![&b"a\n"[..]],
        "no empty line after the last LF"
    );
    assert!(lines(b"").is_empty());
    assert_eq!(lines(b"\n\n"), vec![&b"\n"[..], b"\n"]);
}

#[test]
fn with_no_span_the_hash_is_the_sha256_of_all_bytes() {
    assert_eq!(file_hash(FILE, vec![]), sha256_hex(FILE));
}

#[test]
fn the_lines_of_a_span_are_not_in_the_hash_of_the_file() {
    let outer = (2, 6);
    let inner = (4, 5);
    assert_eq!(
        file_hash(FILE, vec![outer, inner]),
        sha256_hex(b"line 1\nline 7\n")
    );
    // Only the inner span: the lines 4 and 5 are marked.
    assert_eq!(
        file_hash(FILE, vec![inner]),
        sha256_hex(b"line 1\nmod a {\n    fn f() {}\n}\nline 7\n")
    );
}

#[test]
fn a_change_inside_a_span_does_not_change_the_hash_of_the_file() {
    let changed = b"line 1\nmod a {\n    fn g() {}\n    mod b {\n    }\n}\nline 7\n";
    let outer = (2, 6);
    assert_eq!(
        file_hash(FILE, vec![outer]),
        file_hash(changed, vec![outer])
    );
    assert_ne!(file_hash(FILE, vec![]), file_hash(changed, vec![]));
}

#[test]
fn the_hash_of_a_span_leaves_out_the_spans_inside_it() {
    let outer = (2, 6);
    let inner = (4, 5);
    assert_eq!(
        span_hash(&Lines::new(FILE), outer, &[inner]),
        sha256_hex(b"mod a {\n    fn f() {}\n}\n")
    );
    assert_eq!(
        span_hash(&Lines::new(FILE), inner, &[]),
        sha256_hex(b"    mod b {\n    }\n")
    );
    // A change inside the inner module does not change the outer hash.
    let changed = b"line 1\nmod a {\n    fn f() {}\n    mod b { fn x() {}\n    }\n}\nline 7\n";
    assert_eq!(
        span_hash(&Lines::new(FILE), outer, &[inner]),
        span_hash(&Lines::new(changed), outer, &[inner])
    );
    assert_ne!(
        span_hash(&Lines::new(FILE), inner, &[]),
        span_hash(&Lines::new(changed), inner, &[])
    );
}

#[test]
fn a_span_past_the_end_of_the_file_takes_the_lines_that_exist() {
    assert_eq!(
        span_hash(&Lines::new(b"a\nb\n"), (2, 9), &[]),
        sha256_hex(b"b\n")
    );
}

const OID: &str = "4d7a214614ab2935c943f9e0ff69d22eadbb8f32b1258daaa5e2ca24d17e2393";

fn pointer(oid_line: &str) -> Vec<u8> {
    format!("version https://git-lfs.github.com/spec/v1\n{oid_line}\nsize 12345\n").into_bytes()
}

#[test]
fn the_hash_of_a_git_lfs_pointer_is_its_oid() {
    let bytes = pointer(&format!("oid sha256:{OID}"));
    assert_eq!(lfs_oid(&bytes), Some(OID));
    assert_eq!(file_hash(&bytes, vec![]), OID);
}

#[test]
fn a_file_that_is_not_a_complete_pointer_gets_its_sha256() {
    let upper = pointer(&format!("oid sha256:{}", OID.to_uppercase()));
    let short = pointer(&format!("oid sha256:{}", &OID[1..]));
    let no_size = format!("version https://git-lfs.github.com/spec/v1\noid sha256:{OID}\n");
    let other_first =
        format!("version https://git-lfs.github.com/spec/v2\noid sha256:{OID}\nsize 1\n");
    let mut long = pointer(&format!("oid sha256:{OID}"));
    long.extend(std::iter::repeat_n(b'x', 1025));
    let crlf =
        format!("version https://git-lfs.github.com/spec/v1\r\noid sha256:{OID}\r\nsize 1\r\n");
    for bytes in [
        upper,
        short,
        no_size.into_bytes(),
        other_first.into_bytes(),
        long,
        crlf.into_bytes(),
    ] {
        assert_eq!(lfs_oid(&bytes), None);
        assert_eq!(file_hash(&bytes, vec![]), sha256_hex(&bytes));
    }
}

#[test]
fn a_pointer_of_1024_bytes_is_still_a_pointer() {
    let mut bytes = pointer(&format!("oid sha256:{OID}"));
    bytes.extend(b"ext-0-x ");
    while bytes.len() < 1023 {
        bytes.push(b'y');
    }
    bytes.push(b'\n');
    assert_eq!(bytes.len(), 1024);
    assert_eq!(lfs_oid(&bytes), Some(OID));
}

#[test]
fn the_ranges_are_merged() {
    assert_eq!(
        merge_ranges(vec![(5, 6), (1, 2), (3, 3), (8, 9), (9, 12)]),
        [(1, 3), (5, 6), (8, 12)]
    );
}

#[test]
fn a_span_on_one_line_marks_that_line() {
    let bytes = b"a\nb c\nd";
    assert_eq!(file_hash(bytes, vec![(2, 2), (2, 2)]), sha256_hex(b"a\nd"));
    assert_eq!(
        span_hash(&Lines::new(bytes), (2, 2), &[]),
        sha256_hex(b"b c\n")
    );
    assert_eq!(
        span_hash(&Lines::new(bytes), (2, 2), &[(2, 2)]),
        sha256_hex(b"")
    );
}

#[test]
fn the_streamed_hash_is_the_hash_of_the_file() {
    let mut cases: Vec<Vec<u8>> = vec![
        Vec::new(),
        FILE.to_vec(),
        pointer(&format!("oid sha256:{OID}")),
        vec![b'a'; 1024],
        vec![b'a'; 1025],
    ];
    // A pointer with more than 1024 bytes is not a pointer.
    let mut long = pointer(&format!("oid sha256:{OID}"));
    long.extend(vec![b'\n'; 1100]);
    cases.push(long);
    cases.push((0..3u32 << 20).map(|n| (n % 253) as u8).collect());
    for bytes in cases {
        let streamed = file_hash_streamed(bytes.as_slice()).expect("a hash");
        assert_eq!(streamed, file_hash(&bytes, vec![]), "{} bytes", bytes.len());
    }
}
