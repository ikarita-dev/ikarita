//! The modules that a file opens only to put another one in them (33h).

use crate::index::underscore;
use crate::parse::RbFile;

/// True for a file with `module Rails; module EngineExtensions`, when the
/// code names `Rails.configuration`: the module is of a gem, and the file
/// only has another module in it. The file `rails.rb` is the one of `Rails`.
pub(super) fn only_opens(file: &RbFile, path: &str, name: &str) -> bool {
    let name = name.trim_start_matches("::");
    let mut segments = name.split("::");
    let first = segments.next().unwrap_or(name);
    let second = segments.next();
    let below = |own: &str| {
        let rest = own.strip_prefix(first)?.strip_prefix("::")?;
        rest.split("::").next().map(str::to_owned)
    };
    let mut decls = file.decls.iter();
    let stem = path.rsplit('/').next().unwrap_or(path);
    decls.clone().any(|own| own.name == first)
        && decls.clone().any(|own| below(&own.name).is_some())
        && !decls.any(|own| second.is_some() && below(&own.name).as_deref() == second)
        && stem.strip_suffix(".rb") != Some(&underscore(first))
        && !file.inside.members.iter().any(|own| {
            let around = file.inside.nestings.get(own.nesting as usize);
            // The body of a module is a member with no name.
            let says = !(own.name.is_empty() && own.sets.is_empty() && own.chains.is_empty());
            says && around
                .and_then(|names| names.first())
                .is_some_and(|own| own == first)
        })
}
