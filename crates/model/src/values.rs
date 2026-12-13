//! The closed lists of machine values of the model: kinds, outputs,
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
    /// The kind of a part (02a, D32, D33).
    Kind {
        Crate = "crate",
        Module = "module",
        GoModule = "go-module",
        GoPackage = "go-package",
        D1 = "d1",
        R2 = "r2",
        Kv = "kv",
        Queue = "queue",
        DurableObject = "durable-object",
    }
}

machine_values! {
    /// The kind of a data store (03a): the five last kinds of `Kind`.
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
        Environment = "environment",
        Producer = "producer",
        Consumer = "consumer",
        Worker = "worker",
        WranglerFile = "wrangler-file",
    }
}

machine_values! {
    /// The fact that gives a relation "uses" (02b, D45).
    FactKind {
        CargoDependency = "cargo-dependency",
        GoImport = "go-import",
        Binding = "binding",
        UseLine = "use-line",
        Path = "path",
    }
}

machine_values! {
    /// A reader, in reader order (03a, D74).
    ReaderId {
        Rust = "rust",
        Go = "go",
        Wrangler = "wrangler",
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

impl Kind {
    /// True for the five kinds of a data store (02a).
    #[must_use]
    pub const fn is_data_store(self) -> bool {
        self.store_kind().is_some()
    }

    /// The kind of a data store, or `None` for a code part.
    #[must_use]
    pub const fn store_kind(self) -> Option<StoreKind> {
        match self {
            Kind::D1 => Some(StoreKind::D1),
            Kind::R2 => Some(StoreKind::R2),
            Kind::Kv => Some(StoreKind::Kv),
            Kind::Queue => Some(StoreKind::Queue),
            Kind::DurableObject => Some(StoreKind::DurableObject),
            Kind::Crate | Kind::Module | Kind::GoModule | Kind::GoPackage => None,
        }
    }

    /// True when a part of this kind is on level 1, with no parent (02a).
    #[must_use]
    pub const fn is_level_one(self) -> bool {
        !matches!(self, Kind::Module | Kind::GoPackage)
    }

    /// True when a part of this kind can contain a part of the kind
    /// `child`: the tree of parts of 02a.
    #[must_use]
    pub const fn can_contain(self, child: Kind) -> bool {
        matches!(
            (self, child),
            (Kind::Crate | Kind::Module, Kind::Module) | (Kind::GoModule, Kind::GoPackage)
        )
    }

    /// The reader whose parts have this kind (03a).
    #[must_use]
    pub const fn reader(self) -> ReaderId {
        match self {
            Kind::Crate | Kind::Module => ReaderId::Rust,
            Kind::GoModule | Kind::GoPackage => ReaderId::Go,
            Kind::D1 | Kind::R2 | Kind::Kv | Kind::Queue | Kind::DurableObject => {
                ReaderId::Wrangler
            }
        }
    }
}

impl From<StoreKind> for Kind {
    fn from(kind: StoreKind) -> Self {
        match kind {
            StoreKind::D1 => Kind::D1,
            StoreKind::R2 => Kind::R2,
            StoreKind::Kv => Kind::Kv,
            StoreKind::Queue => Kind::Queue,
            StoreKind::DurableObject => Kind::DurableObject,
        }
    }
}

impl FactKind {
    /// True when the fact gives an exact relation (02b, D48).
    #[must_use]
    pub const fn is_exact(self) -> bool {
        matches!(
            self,
            FactKind::CargoDependency | FactKind::GoImport | FactKind::Binding
        )
    }
}

#[cfg(test)]
mod tests;
