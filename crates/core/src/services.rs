//! The catalog join (21a, D278): the services and the databases from the
//! `PackageFact`s of all readers, their relations `package` and their
//! facts. It has no rule for one reader: it knows only the ecosystems and
//! the rows of the catalog.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use ikarita_model::{
    AddressFact, Ecosystem, Fact, FactKind, FactName, PackageFact, PartFact, PartKind, Place, Role,
    SharedNameType, StableName, Target, VariableFact, catalog,
};

use crate::merge::Use;
use crate::run::ReaderFacts;

/// The kinds of the catalog join. The core declares them; no reader may
/// give a part of these kinds (21a, "The parts").
pub(crate) const KINDS: [&str; 2] = ["service", "database"];

/// What the join makes of one target of the catalog.
struct Found<'a> {
    target: &'static Target,
    /// The place of the first declared fact, and of the first fact.
    declared: Option<&'a Place>,
    first: &'a Place,
    facts: BTreeSet<Fact>,
    /// The files of the used facts: the variables of these files belong
    /// to the part.
    files: BTreeSet<&'a str>,
}

/// The parts `service:` and `database:`, one `Use` of the fact `package`
/// for each fact that reaches a target, and one `Use` of the fact
/// `address` for each address of a host of the catalog (22a, step 3).
pub(crate) fn catalog_join<'a>(
    all: &'a [ReaderFacts],
    addresses: &[(&'static Target, &'a AddressFact)],
) -> (Vec<PartFact>, Vec<Use>) {
    let mut packages: Vec<&PackageFact> = all.iter().flat_map(|f| &f.facts.packages).collect();
    packages.sort();
    let mut found: BTreeMap<&str, Found> = BTreeMap::new();
    let mut uses = Vec::new();
    for fact in packages {
        let rows = catalog().matches(fact.ecosystem, &fact.name, &fact.variants);
        for row in rows {
            let Some(target) = row.target.and_then(|id| catalog().target(id)) else {
                continue;
            };
            let item = found.entry(target.id).or_insert_with(|| Found {
                target,
                declared: None,
                first: &fact.place,
                facts: BTreeSet::new(),
                files: BTreeSet::new(),
            });
            if fact.declared {
                item.declared.get_or_insert(&fact.place);
            } else {
                item.files.insert(&fact.place.path);
            }
            let feature = row.variant.filter(|_| fact.ecosystem == Ecosystem::Crates);
            item.facts
                .insert(fact_of(FactName::Package, package_value(fact, feature)));
            if let (Some(schema), Some(_)) = (&fact.schema, row.variant) {
                let name = if fact.by_default {
                    FactName::DefaultOf
                } else {
                    FactName::Schema
                };
                item.facts.insert(fact_of(name, written(schema)));
            }
            uses.push(Use {
                from: fact.from.clone(),
                to: name_of(target),
                fact: FactKind::Package,
                place: fact.place.clone(),
                name: Some(fact.name.clone()),
            });
        }
    }
    for (target, fact) in addresses {
        let item = found.entry(target.id).or_insert_with(|| Found {
            target,
            declared: None,
            first: &fact.place,
            facts: BTreeSet::new(),
            files: BTreeSet::new(),
        });
        item.files.insert(&fact.place.path);
        item.facts
            .insert(fact_of(FactName::Host, fact.host.clone()));
        uses.push(crate::addresses::address_use(fact, name_of(target)));
    }
    let variables = variables(all);
    let parts = found
        .into_values()
        .map(|item| part(item, &variables))
        .collect();
    (parts, uses)
}

/// The variables of all readers, without the binding names of the map:
/// `env.NAME` in a Worker names a binding too (D279).
pub(crate) fn variables(all: &[ReaderFacts]) -> Vec<&VariableFact> {
    let bindings: HashSet<&str> = all
        .iter()
        .flat_map(|f| &f.facts.parts)
        .flat_map(|part| &part.shared_names)
        .filter(|shared| shared.name_type == SharedNameType::Binding)
        .map(|shared| shared.name.as_str())
        .collect();
    all.iter()
        .flat_map(|f| &f.facts.variables)
        .filter(|variable| !bindings.contains(variable.name.as_str()))
        .collect()
}

/// The part of one target, with its facts `variable` (read by its files)
/// and `variable-by-name` (read elsewhere), each with a prefix of the
/// target.
fn part(item: Found, variables: &[&VariableFact]) -> PartFact {
    let Found {
        target,
        declared,
        first,
        mut facts,
        files,
    } = item;
    // A variable of a file of the part belongs to it only with a prefix
    // of its target (22a, D323): `SHOP_REGION` in the file of a payment
    // call is not a key of the service.
    let read: BTreeSet<&str> = variables
        .iter()
        .filter(|variable| files.contains(variable.place.path.as_str()))
        .map(|variable| variable.name.as_str())
        .filter(|name| catalog().owns_by_name(target, name))
        .collect();
    for variable in variables {
        let name = variable.name.as_str();
        if !read.contains(name) && catalog().owns_by_name(target, name) {
            facts.insert(fact_of(FactName::VariableByName, name.to_owned()));
        }
    }
    facts.extend(
        read.into_iter()
            .map(|name| fact_of(FactName::Variable, name.to_owned())),
    );
    without_bare_packages(&mut facts);
    let kind = PartKind::new(kind_of(target.role), target.role, target.word);
    let code = declared.unwrap_or(first).clone();
    let mut part = PartFact::new(name_of(target), &kind, target.name, code);
    part.facts = facts.into_iter().collect();
    part
}

/// Removes `<name> in <manifest>` of a use when the same manifest
/// declares the package with its version (`stripe ~> 12.0 in Gemfile`):
/// one fact for each package and manifest (D438).
fn without_bare_packages(facts: &mut BTreeSet<Fact>) {
    let packages: Vec<String> = facts
        .iter()
        .filter(|fact| fact.name == FactName::Package)
        .map(|fact| fact.value.clone())
        .collect();
    facts.retain(|fact| {
        fact.name != FactName::Package
            || !fact
                .value
                .split_once(" in ")
                .is_some_and(|(name, manifest)| {
                    !name.contains(' ')
                        && packages.iter().any(|other| {
                            other != &fact.value
                                && other.starts_with(&format!("{name} "))
                                && other.ends_with(&format!(" in {manifest}"))
                        })
                })
    });
}

/// `<name> <version> (feature <feature>) in <manifest>` (21a).
fn package_value(fact: &PackageFact, feature: Option<&str>) -> String {
    let mut value = fact.package.clone();
    if let Some(version) = &fact.version {
        value.push(' ');
        value.push_str(version);
    }
    if let Some(feature) = feature {
        value.push_str(&format!(" (feature {feature})"));
    }
    value.push_str(" in ");
    value.push_str(&fact.manifest);
    value
}

/// `config/app.php:12`, or the file alone.
fn written(place: &Place) -> String {
    match place.line {
        Some(line) => format!("{}:{line}", place.path),
        None => place.path.clone(),
    }
}

fn fact_of(name: FactName, value: String) -> Fact {
    Fact { name, value }
}

const fn kind_of(role: Role) -> &'static str {
    match role {
        Role::Data => KINDS[1],
        _ => KINDS[0],
    }
}

/// `service:<id>` or `database:<id>`.
pub(crate) fn name_of(target: &Target) -> StableName {
    StableName::from_text(&format!("{}:{}", kind_of(target.role), target.id))
}

#[cfg(test)]
mod tests;
