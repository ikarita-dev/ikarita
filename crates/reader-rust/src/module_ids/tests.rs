use super::*;

#[test]
fn the_same_path_has_the_same_number() {
    let mut ids = ModuleIds::default();
    let a = ids.child(ROOT, "a");
    let b = ids.child(a, "b");
    assert_eq!(ids.child(ROOT, "a"), a);
    assert_eq!(ids.child(a, "b"), b);
    assert_ne!(ids.child(ROOT, "b"), b);
    assert_eq!(ids.segments(b), ["a", "b"]);
    assert_eq!(ids.parent(b), Some(a));
    assert_eq!(ids.parent(ROOT), None);
    assert_eq!(ids.name(b), "b");
    assert_eq!(ids.path(&["a", "b"]), Some(b));
    assert_eq!(ids.path(&["a", "c"]), None);
    assert!(ids.segments(ROOT).is_empty());
}
