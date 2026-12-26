//! What the code uses outside the repository: the places of each service, and the parts that use one.

use std::collections::HashSet;

use ikarita_model::{Map, Place, Role, StableName};

/// The parts that use something outside the repository.
pub(super) fn users_of_outside(map: &Map) -> HashSet<&StableName> {
    let outside = map.parts.iter().filter(|part| part.role == Role::Outside);
    let outside: HashSet<&StableName> = outside.map(|part| &part.name).collect();
    let all = map.relations.iter();
    all.filter(|own| outside.contains(&own.to))
        .map(|own| &own.from)
        .collect()
}

/// The places where the code uses a service outside the repository.
pub(super) fn services(map: &Map) -> impl Iterator<Item = (&Place, &StableName)> {
    let outside = |name: &StableName| {
        let found = map.parts.binary_search_by(|part| part.name.cmp(name));
        found.is_ok_and(|at| map.parts[at].role == Role::Outside)
    };
    let all = map.relations.iter().filter(move |own| outside(&own.to));
    all.flat_map(|own| {
        let places = own.found.iter().map(|found| &found.place);
        places.map(|place| (place, &own.to))
    })
}
