//! The outside services in the picture of a request of 33c: also the ones
//! that only the manifest of the App names (D898).

use ikarita_model::Role;

use super::*;

#[test]
fn a_service_with_only_a_package_has_a_line_from_the_code_of_the_app() {
    let mut core = core(&FOLDERS);
    let maker = MapMaker::new()
        .tops(&["crate:shop", "r2:files"])
        .with("r2:files", |part| part.role = Role::Outside)
        .uses("crate:shop", "r2:files", FactKind::Binding);
    let with = maker.build();
    let service = with.parts.iter().filter(|part| part.role == Role::Outside);
    core.map.parts.extend(service.cloned());
    core.map.relations.extend(with.relations);
    core.map.sort();
    let drawn = drawn(&core, None);
    let service = name("r2:files");
    assert!(drawn.boxes.iter().any(|item| item.part == service));
    assert!(drawn.lines.iter().any(|line| line.to == service));
    assert_eq!(problems(&drawn), Vec::<String>::new());
}
