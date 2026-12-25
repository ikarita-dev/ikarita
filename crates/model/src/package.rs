//! The facts of the readers that the core joins after the parts (21a,
//! 21c): a package of the catalog that a part declares or uses, an
//! environment variable that a part reads, and the code that a job runs.
//! They are facts of the boundary, not keys of the map data.

use crate::map::Place;
use crate::stable_name::StableName;
use crate::values::Ecosystem;

/// A code part declares or uses a third-party package that the catalog
/// names (21a, "PackageFact"). The derived order is the order of 21a: by
/// `from`, then `ecosystem`, `name`, `declared` (false first) and the
/// place.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PackageFact {
    /// The App for a declared package; the deepest code part that holds
    /// the import for a used package.
    pub from: StableName,
    pub ecosystem: Ecosystem,
    /// npm: the module name of the import, or the key of the manifest;
    /// crates: the package name; go: the import path.
    pub name: String,
    /// True: from the manifest, and `place` is the line of its key. False:
    /// from the code, and `place` is the line of the import or the path.
    pub declared: bool,
    pub place: Place,
    /// The package as its manifest names it: npm, the package of the
    /// module name (`drizzle-orm`); crates, the package name; go, the
    /// module path of the `require` line, or the import path with none.
    pub package: String,
    /// crates: the features that the manifest writes, in byte order; npm:
    /// the Prisma provider for `@prisma/client`; else empty.
    pub variants: Vec<String>,
    /// The version as the manifest writes it.
    pub version: Option<String>,
    /// The path of the manifest that declares the package.
    pub manifest: String,
    /// The file that names the engine of `variants`: a Prisma schema, or a
    /// configuration file. It has a line when one line names the engine.
    pub schema: Option<Place>,
    /// True when `schema` holds only a default, and the environment can
    /// choose another engine (31c, D573).
    pub by_default: bool,
}

/// A code part reads an environment variable with a fixed name (21a,
/// "VariableFact"): the name, never its value.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VariableFact {
    pub from: StableName,
    pub name: String,
    pub place: Place,
}

/// The `main` of one scope of a Wrangler file (07e, D361): the core finds
/// the Worker of the file, the App of its `main`, as for a job (D281).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorkerMainFact {
    /// The Wrangler file.
    pub file: String,
    /// The `main` of the scope, from the root.
    pub main: String,
    /// The key `main` in the file.
    pub place: Place,
}

/// A job runs the code of the `main` of its Worker (21c, "The relations
/// of a job"): the reader does not know the parts of the other readers,
/// so the core finds the part (D281).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RunsFact {
    pub job: StableName,
    /// The `main` of the scope of the job, from the root.
    pub main: String,
    /// `scheduled` or `queue`.
    pub handler: String,
    pub place: Place,
}
