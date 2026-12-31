use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{Ecosystem, catalog};

use crate::composer::Composer;
use crate::engine::{self, Engine};
use crate::parse::{ClassRef, PhpFile};
use crate::services::{AWS, DATABASE};

/// Class names of a framework that use another library: the start of the
/// name, and the `lib` that it counts for.
const ALIASES: [(&str, &str); 7] = [
    ("Illuminate\\Support\\Facades\\DB", "Illuminate\\Database"),
    (
        "Illuminate\\Support\\Facades\\Schema",
        "Illuminate\\Database",
    ),
    ("Illuminate\\Foundation\\Auth\\User", "Illuminate\\Database"),
    ("Illuminate\\Support\\Facades\\Redis", "Redis"),
    (
        "Doctrine\\Bundle\\DoctrineBundle\\Repository",
        "Doctrine\\ORM",
    ),
    ("Doctrine\\Persistence", "Doctrine\\ORM"),
    ("Cake\\Datasource\\ConnectionManager", "Cake\\ORM"),
];

/// The functions of PHP that open a database, with their extension.
const FUNCTIONS: [(&str, &str); 4] = [
    ("mysqli_connect", "ext-mysqli"),
    ("mysqli_init", "ext-mysqli"),
    ("pg_connect", "ext-pgsql"),
    ("sqlsrv_connect", "ext-sqlsrv"),
];

/// The rows of the catalog for PHP: the packages of each `lib`.
pub(crate) struct Libs(HashMap<&'static str, Vec<&'static str>>);

impl Libs {
    pub(crate) fn new() -> Self {
        let mut libs: HashMap<&str, Vec<&'static str>> = HashMap::new();
        for (lib, package) in catalog().libs(Ecosystem::Packagist) {
            let packages = libs.entry(lib).or_default();
            if !packages.contains(&package) {
                packages.push(package);
            }
        }
        Libs(libs)
    }

    /// The longest `lib` at the start of a class name, with its packages.
    fn of(&self, class: &str) -> Option<(&'static str, &[&'static str])> {
        let class = ALIASES
            .iter()
            .find(|(start, _)| starts(class, start))
            .map_or(class, |(_, lib)| lib);
        let mut start = class;
        loop {
            if let Some((lib, packages)) = self.0.get_key_value(start) {
                return Some((lib, packages));
            }
            start = start.rsplit_once('\\')?.0;
        }
    }
}

/// True for a class of a database library whose name in a file does not
/// prove that the file reads or writes: the errors, and the types of a query
/// that other code made (D771).
fn is_only_a_type(class: &str) -> bool {
    const TYPES: [&str; 8] = [
        "Cake\\ORM\\Query",
        "Cake\\ORM\\ResultSet",
        "Illuminate\\Database\\Eloquent\\Builder",
        "Illuminate\\Database\\Eloquent\\Collection",
        "Illuminate\\Database\\Eloquent\\Relations",
        "Illuminate\\Database\\Query\\Builder",
        "Illuminate\\Contracts\\Database",
        "Doctrine\\ORM\\QueryBuilder",
    ];
    class.ends_with("Exception") || TYPES.iter().any(|start| starts(class, start))
}

pub(crate) fn starts(class: &str, start: &str) -> bool {
    class
        .strip_prefix(start)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('\\'))
}

/// One App for the facts of its services.
pub(crate) struct Context<'r> {
    pub composer: Option<&'r Composer>,
    pub engine: Engine,
    pub manifest: String,
}

impl Context<'_> {
    /// The package of the App that a class of these packages shows: one that
    /// `require` names, else one that reaches the same service, because a
    /// package brings others (`laravel/cashier` brings Stripe).
    fn package(&self, packages: &[&'static str]) -> Option<&'static str> {
        let Some(composer) = self.composer else {
            // With no manifest, only an extension of PHP itself.
            return packages
                .iter()
                .copied()
                .find(|name| name.starts_with("ext-"));
        };
        if let Some(name) = packages.iter().find(|name| composer.names(name)) {
            return Some(name);
        }
        let targets: BTreeSet<&str> = packages.iter().flat_map(|name| targets(name)).collect();
        catalog()
            .packages()
            .iter()
            .filter(|row| row.ecosystem == Ecosystem::Packagist && composer.names(row.package))
            .filter(|row| !DATABASE.contains(&row.package))
            .find(|row| row.target.is_some_and(|target| targets.contains(target)))
            .map(|row| row.package)
    }
}

fn targets(package: &str) -> impl Iterator<Item = &'static str> {
    catalog()
        .packages()
        .iter()
        .filter(move |row| row.ecosystem == Ecosystem::Packagist && row.package == package)
        .filter_map(|row| row.target)
}

/// The packages that one file uses, each at its lowest line, with the
/// service of AWS.
pub(crate) fn used(
    libs: &Libs,
    context: &Context<'_>,
    file: &PhpFile,
    own: &impl Fn(&str) -> bool,
) -> Vec<(&'static str, u32, Option<String>)> {
    let mut found: BTreeMap<(&'static str, Option<String>), u32> = BTreeMap::new();
    let mut add = |package, variant, line: u32| {
        let lowest = found.entry((package, variant)).or_insert(line);
        *lowest = (*lowest).min(line);
    };
    for ClassRef { name, line, .. } in &file.classes {
        let Some((lib, packages)) = libs.of(name) else {
            continue;
        };
        if let Some(package) = context.package(packages)
            && !own(name)
            && !(DATABASE.contains(&package) && is_only_a_type(name))
        {
            let service = lib.strip_prefix("Aws\\").filter(|_| package == AWS);
            add(package, service.map(str::to_ascii_lowercase), *line);
        }
    }
    for call in &file.calls {
        let name = call.names.last().map_or("", String::as_str);
        if let Some((_, package)) = FUNCTIONS.iter().find(|(function, _)| *function == name) {
            add(package, None, call.line);
        }
    }
    for (word, line) in &file.pdo {
        let package = match engine::variant(word) {
            Some("mysql") => "ext-pdo_mysql",
            Some("pgsql") => "ext-pdo_pgsql",
            Some("sqlite") => "ext-pdo_sqlite",
            Some("sqlsrv") => "ext-pdo_sqlsrv",
            _ => continue,
        };
        add(package, None, *line);
    }
    found
        .into_iter()
        .map(|((package, variant), line)| (package, line, variant))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::is_only_a_type;

    #[test]
    fn an_error_and_the_type_of_a_query_do_not_use_the_database() {
        for class in [
            "Cake\\Datasource\\Exception\\RecordNotFoundException",
            "Cake\\ORM\\Query",
            "Cake\\ORM\\Query\\SelectQuery",
            "Illuminate\\Database\\QueryException",
            "Illuminate\\Database\\Eloquent\\Collection",
        ] {
            assert!(is_only_a_type(class), "{class}");
        }
        for class in [
            "Cake\\ORM\\TableRegistry",
            "Cake\\ORM\\QueryRunner",
            "Illuminate\\Support\\Facades\\DB",
            "Illuminate\\Database\\Eloquent\\Model",
        ] {
            assert!(!is_only_a_type(class), "{class}");
        }
    }
}
