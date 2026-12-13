use super::{TAGS, tag_of};

#[test]
fn a_family_with_a_major_version_or_a_sub_package_gives_its_tag() {
    assert_eq!(tag_of("github.com/go-chi/chi"), Some("chi"));
    assert_eq!(tag_of("github.com/go-chi/chi/v5"), Some("chi"));
    assert_eq!(tag_of("github.com/go-chi/chi/v5/middleware"), Some("chi"));
    assert_eq!(tag_of("github.com/urfave/cli/v2"), Some("urfave/cli"));
    assert_eq!(tag_of("github.com/gorilla/mux"), Some("gorilla/mux"));
}

#[test]
fn a_path_that_only_starts_with_the_text_of_a_family_gives_no_tag() {
    assert_eq!(tag_of("github.com/go-chi/chimera"), None);
    assert_eq!(tag_of("github.com/stretchr/testify"), None);
    assert_eq!(tag_of("net/http"), None);
}

#[test]
fn the_list_has_the_twenty_five_entries_of_the_spec() {
    assert_eq!(TAGS.len(), 25);
}
