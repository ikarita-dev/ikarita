//! The closed lists of machine values of the model: roles, outputs,
//! interface types, the names of the facts of a data store, the facts of
//! the relation "uses" (02a, 02b), and the values of the reader boundary
//! (03a). The order of each list is the order of its table in the spec,
//! and the derived `Ord` follows it.

/// Defines one closed list of machine values: the enum, its text, its
/// JSON form (the text) and its order (the order of declaration).
macro_rules! machine_values {
    (
        $(#[$doc:meta])*
        $name:ident {
            $( $(#[$variant_doc:meta])* $variant:ident = $text:literal, )+
        }
    ) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name {
            $( $(#[$variant_doc])* $variant, )+
        }

        impl $name {
            /// Each value, in the order of the spec.
            pub const ALL: &'static [$name] = &[$($name::$variant,)+];

            const TEXTS: &'static [&'static str] = &[$($text,)+];

            /// The machine value, as the map data writes it.
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self {
                    $($name::$variant => $text,)+
                }
            }

            /// The value of a machine value text, or `None` for a text
            /// that is not in the list.
            #[must_use]
            pub fn from_text(text: &str) -> Option<Self> {
                match text {
                    $($text => Some($name::$variant),)+
                    _ => None,
                }
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str(self.as_str())
            }
        }

        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let text = String::deserialize(deserializer)?;
                Self::from_text(&text).ok_or_else(|| {
                    <D::Error as serde::de::Error>::unknown_variant(&text, Self::TEXTS)
                })
            }
        }
    };
}

machine_values! {
    /// The role of a part (02a, D204): the same five in each language.
    /// The core and the views know a part by its role only.
    Role {
        /// A unit that runs or is built: it has its own manifest or entry.
        App = "app",
        /// A unit of code inside an app.
        Inside = "inside",
        /// A place that keeps data.
        Data = "data",
        /// A service of another owner that the code calls.
        Outside = "outside",
        /// Code that runs on a time or on a message.
        Job = "job",
    }
}

machine_values! {
    /// The form of the shape of a part (02a, D215): `cut` is the second
    /// form of the shape of an app and of a part inside an app, with cut
    /// corners. It keeps two languages of one repository apart.
    Form {
        Plain = "plain",
        Cut = "cut",
    }
}

machine_values! {
    /// The kinds of the data stores that a binding of a Wrangler file
    /// names (03a): the values that the Wrangler reader and the Rust
    /// reader share.
    StoreKind {
        D1 = "d1",
        R2 = "r2",
        Kv = "kv",
        Queue = "queue",
        DurableObject = "durable-object",
    }
}

machine_values! {
    /// What a part produces (02a, D36).
    Output {
        Library = "library",
        Binary = "binary",
        Worker = "worker",
        DesktopApp = "desktop-app",
        /// A website: pages that a browser shows (19a).
        Website = "website",
    }
}

machine_values! {
    /// Why a file of an App is not on the map (19b, D203): the reasons of
    /// the quiet line, in its order.
    LeftOutReason {
        Tests = "tests",
        Benchmarks = "benchmarks",
        Examples = "examples",
        Stories = "stories",
        Scripts = "scripts",
        Helpers = "helpers",
        Configuration = "configuration",
        Generated = "generated",
        Built = "built",
        Types = "types",
        Minified = "minified",
        /// A Homebrew formula or cask of a Ruby repository (27b, D406).
        Packaging = "packaging",
        ThirdParty = "third-party",
    }
}

machine_values! {
    /// The interface type of an entry point (02b, D33, D111).
    Interface {
        Rest = "rest",
        Mcp = "mcp",
        Utcp = "utcp",
        Cli = "cli",
        Worker = "worker",
        Desktop = "desktop",
    }
}

machine_values! {
    /// The name of a fact of a data store (02a, D52).
    FactName {
        Binding = "binding",
        DatabaseName = "database-name",
        BucketName = "bucket-name",
        QueueName = "queue-name",
        ClassName = "class-name",
        DefinedIn = "defined-in",
        ScriptName = "script-name",
        /// A cron expression of a job (21c); a Ruby schedule is local (27e).
        Schedule = "schedule",
        LocalSchedule = "local-schedule",
        /// A queue that a queue consumer takes messages from (21c).
        Queue = "queue",
        /// The route of a Vercel cron job (21c).
        Route = "route",
        /// The job class and the command of a Ruby schedule (27e, D418).
        Class = "class",
        Command = "command",
        Environment = "environment",
        Producer = "producer",
        Consumer = "consumer",
        Worker = "worker",
        WranglerFile = "wrangler-file",
        /// The `vercel.json` of a Vercel cron job (21c).
        VercelFile = "vercel-file",
        /// The file that declares a Ruby schedule (27e, D418).
        ScheduleFile = "schedule-file",
        /// A host of the addresses of a service or a web address (22a):
        /// the first fact of the part, so its box shows it first (D323).
        Host = "host",
        /// A package of the catalog of a service or a database (21a).
        Package = "package",
        /// The file that sets the engine of a database: a Prisma schema or a
        /// configuration file (21a).
        Schema = "schema",
        /// A file that holds only the default engine of a database: the
        /// environment can choose another one (31c, D573).
        DefaultOf = "default-of",
        /// A variable that a file of a service or a database reads (21a).
        Variable = "variable",
        /// A variable with a prefix of a service or a database (21a).
        VariableByName = "variable-by-name",
        /// The base class of a code file that the map gives no line to,
        /// for example `ApplicationRecord` (27c, D424).
        BaseClass = "base-class",
        /// The module of a Rails app in its `config/application.rb` (27a,
        /// D426).
        Module = "module",
        /// The files of a content folder or a static folder, by extension
        /// (28a, D503): a part with this fact has facts in place of a
        /// description.
        Files = "files",
        /// The folders directly in it (28a).
        Folders = "folders",
        /// The pages and routes that show a content folder (28a, D508).
        ShownAt = "shown-at",
        /// The path where the website serves a static folder (28a).
        ServedAt = "served-at",
        /// How many URLs the file or the folder of the routes gives (33b):
        /// a part with this fact needs no description.
        Urls = "urls",
        /// Where the file runs, by its first line: `browser` or `server`.
        RunsIn = "runs-in",
    }
}

machine_values! {
    /// The fact that gives a relation "uses" (02b, D45).
    FactKind {
        CargoDependency = "cargo-dependency",
        GoImport = "go-import",
        PackageDependency = "package-dependency",
        Import = "import",
        Binding = "binding",
        /// A Worker serves a website (19d): exact.
        ServedFolder = "served-folder",
        /// A Worker serves a folder that another website can also build
        /// (19d, D225): approximate. Only the core gives it, in the join.
        ServedFolderAbove = "served-folder-above",
        UseLine = "use-line",
        Path = "path",
        /// A part declares or uses a package of the catalog (21a): exact.
        Package = "package",
        /// A queue consumer takes the messages of its queue (21c): exact.
        Consumes = "consumes",
        /// A job runs the code of a part (21c): exact.
        Runs = "runs",
        /// The code holds an address of the used part (22a): approximate.
        Address = "address",
        /// A file of a website calls a path that the used part serves
        /// (22c), or a Vercel cron reaches a route by a dynamic segment
        /// (D321): approximate.
        Calls = "calls",
        /// A file calls a route of its own app by its fixed path: exact.
        CallsRoute = "calls-route",
        /// The browser calls a server function by its name: exact.
        CallsAction = "calls-action",
        /// A Ruby file names a constant that the used file owns (27c,
        /// D403), or a PHP file names a function, a plain path or a table
        /// of a framework (31c): approximate.
        Constant = "constant",
        /// A PHP file names a class of the used file, and the rules of PHP
        /// and of Composer give that one file (31c, D565): exact.
        ClassName = "class-name",
        /// A file reads a content folder or a static folder (28a, D505):
        /// approximate.
        ReadsFolder = "reads-folder",
        /// The way in names the code that answers a route (33b): exact.
        RunsRoute = "runs-route",
        /// The code shows a template of the folder (33b): exact.
        ShowsPage = "shows-page",
        /// A template of the folder includes a template of another folder
        /// (33b): exact.
        IncludesTemplate = "includes-template",
        /// A template loads a file of the static folder (33b): exact.
        LoadsScript = "loads-script",
        /// The code uses a setting or a constant of a file of the settings
        /// (33b): approximate, by the name of the setting.
        UsesSetting = "uses-setting",
        /// The code sends an e-mail with a template of the folder (33b):
        /// exact.
        SendsMail = "sends-mail",
    }
}

machine_values! {
    /// The ecosystem of a package (21a, 21b): the registry of its name.
    Ecosystem {
        Npm = "npm",
        Crates = "crates",
        Go = "go",
        Rubygems = "rubygems",
        Packagist = "packagist",
        Pypi = "pypi",
    }
}

machine_values! {
    /// A reader, in reader order (03a, D74).
    ReaderId {
        Rust = "rust",
        Go = "go",
        Wrangler = "wrangler",
        Js = "js",
        Ruby = "ruby",
        Php = "php",
        Python = "python",
    }
}

machine_values! {
    /// The type of a shared name (03a, D78). v0 has one type.
    SharedNameType {
        Binding = "binding",
    }
}

machine_values! {
    /// An outside command that a reader can run (03a, 03e).
    Program {
        Cargo = "cargo",
        Go = "go",
    }
}

impl Role {
    /// True for a code part: an app, or a part inside an app (02a). The
    /// other roles are on level 1, with facts in place of a description.
    #[must_use]
    pub const fn is_code(self) -> bool {
        matches!(self, Role::App | Role::Inside)
    }

    /// True when a part of this role is on level 1, with no parent (02a).
    #[must_use]
    pub const fn is_level_one(self) -> bool {
        !matches!(self, Role::Inside)
    }

    /// True when a part of this role can contain a part of the role
    /// `child`: the tree of parts of 02a.
    #[must_use]
    pub const fn can_contain(self, child: Role) -> bool {
        self.is_code() && matches!(child, Role::Inside)
    }
}

mod fact_kind;
mod station;

pub use station::Station;

#[cfg(test)]
mod tests;
