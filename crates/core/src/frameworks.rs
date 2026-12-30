//! What the map has for each framework (39b): the table of the site, which a
//! test compares with the map of an example repository of each one.

mod followed;

pub(crate) use followed::Stack;
pub(crate) use followed::{Followed, followed};

/// What the map has for an app of a framework (39b): the rows of the table on
/// the page of the frameworks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MapFact {
    /// The first picture goes the way of a request.
    Path,
    /// The addresses that a changed file can break.
    ToCheck,
    /// Which code can read and which can write a table.
    ReadWrite,
    /// The way of one address.
    Follow,
    /// Where and why the code changed: from git, for each language.
    WhereWhy,
    /// What an address uses now that it did not use before.
    Different,
    /// The place that makes a table.
    TableMade,
    /// The columns of a table, and a query to copy.
    Columns,
    /// The tables that a foreign key joins with a table.
    ForeignKeys,
}

impl MapFact {
    pub const ALL: [MapFact; 9] = [
        MapFact::Path,
        MapFact::ToCheck,
        MapFact::ReadWrite,
        MapFact::Follow,
        MapFact::WhereWhy,
        MapFact::Different,
        MapFact::TableMade,
        MapFact::Columns,
        MapFact::ForeignKeys,
    ];

    /// The words of the row.
    #[must_use]
    pub fn words(self) -> &'static str {
        match self {
            MapFact::Path => "The path of a request",
            MapFact::ToCheck => "Addresses to check",
            MapFact::ReadWrite => "Which code can read or write a table",
            MapFact::Follow => "Follow one address",
            MapFact::WhereWhy => "Where and why the code changed",
            MapFact::Different => "Different now",
            MapFact::TableMade => "Where a table is made",
            MapFact::Columns => "The columns of a table, and a query to copy",
            MapFact::ForeignKeys => "The tables that a foreign key joins with a table",
        }
    }
}

/// The answer of a framework for one fact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Yes,
    /// Yes, with words that say for which code.
    For(&'static str),
    NotYet,
    /// The map does not follow the framework; with what it has in its place.
    No(&'static str),
}

impl Answer {
    #[must_use]
    pub fn is_yes(self) -> bool {
        matches!(self, Answer::Yes | Answer::For(_))
    }

    /// The words of the cell.
    #[must_use]
    pub fn words(self) -> String {
        match self {
            Answer::Yes => "yes".to_owned(),
            Answer::For(words) => format!("yes, {words}"),
            Answer::NotYet => "not yet".to_owned(),
            Answer::No("") => "no".to_owned(),
            Answer::No(words) => format!("no: {words}"),
        }
    }
}

/// One framework, with the example repositories that prove its answers.
#[derive(Clone, Copy, Debug)]
pub struct Framework {
    pub name: &'static str,
    /// The pattern of its routes in the map; empty for the others.
    pub pattern: &'static str,
    /// The words of the column that it is in.
    pub column: &'static str,
    /// Folders of `testdata/examples`. An example with a folder
    /// `<name>-before` proves what is different after a change.
    pub proofs: &'static [&'static str],
    answers: fn(MapFact) -> Answer,
}

impl Framework {
    #[must_use]
    pub fn answer(&self, fact: MapFact) -> Answer {
        (self.answers)(fact)
    }
}

const PHP: fn(MapFact) -> Answer = |fact| match fact {
    MapFact::TableMade => Answer::For("from the migrations and SQL files"),
    MapFact::Columns | MapFact::ForeignKeys => Answer::NotYet,
    _ => Answer::Yes,
};
const RAILS: fn(MapFact) -> Answer = |fact| match fact {
    MapFact::Path | MapFact::ToCheck | MapFact::WhereWhy => Answer::Yes,
    _ => Answer::NotYet,
};
const PRISMA: &str = "with the tables of Prisma and Drizzle";
const NEXT: fn(MapFact) -> Answer = |fact| match fact {
    MapFact::Path | MapFact::ReadWrite | MapFact::Follow => Answer::For(PRISMA),
    MapFact::ToCheck | MapFact::WhereWhy => Answer::Yes,
    _ => Answer::NotYet,
};
const FROM_SQL: &str = "from SQL files and SQL text (not from Diesel or SeaORM)";
const AXUM: fn(MapFact) -> Answer = |fact| match fact {
    MapFact::ReadWrite | MapFact::Follow => {
        Answer::For("with the tables of SQL text (not of Diesel or SeaORM)")
    }
    MapFact::TableMade | MapFact::Columns | MapFact::ForeignKeys => Answer::For(FROM_SQL),
    _ => Answer::Yes,
};
const GO: fn(MapFact) -> Answer = |fact| match fact {
    MapFact::Path | MapFact::ToCheck | MapFact::WhereWhy => Answer::Yes,
    MapFact::ReadWrite => Answer::For("with the tables of SQL text and GORM"),
    _ => Answer::NotYet,
};
const FASTAPI: fn(MapFact) -> Answer = |fact| match fact {
    MapFact::ReadWrite | MapFact::Follow => {
        Answer::For("with the tables of SQL text, SQLAlchemy and SQLModel")
    }
    MapFact::TableMade | MapFact::Columns | MapFact::ForeignKeys => {
        Answer::For("from SQL files, SQL text, SQLAlchemy and SQLModel")
    }
    _ => Answer::Yes,
};
const DJANGO: fn(MapFact) -> Answer = |fact| match fact {
    MapFact::ReadWrite | MapFact::Follow => Answer::For("with the tables of Django models"),
    MapFact::TableMade | MapFact::Columns | MapFact::ForeignKeys => {
        Answer::For("from Django models")
    }
    _ => Answer::Yes,
};
const OTHER: fn(MapFact) -> Answer = |fact| match fact {
    MapFact::Path => Answer::No("a box for each top folder"),
    MapFact::WhereWhy => Answer::For("without the way of a request"),
    _ => Answer::No(""),
};

/// The column of the frameworks that the map does not follow.
pub const ANOTHER: &str = "Another framework";
const PHP_COLUMN: &str = "CakePHP, Laravel";
const GO_COLUMN: &str = "Go: net/http, chi, Gin, Echo, gorilla/mux";
const GO_PROOFS: &[&str] = &["go-request-workshop"];

const fn go(name: &'static str, pattern: &'static str) -> Framework {
    Framework {
        name,
        pattern,
        column: GO_COLUMN,
        proofs: GO_PROOFS,
        answers: GO,
    }
}

/// What the map has for each framework. A test makes the map of each example
/// and compares: a wrong yes fails, and so does a wrong `not yet`.
pub const FRAMEWORKS: [Framework; 13] = [
    Framework {
        name: "CakePHP",
        pattern: "cakephp-route",
        column: PHP_COLUMN,
        proofs: &["php-cakephp-migrations", "php-cakephp-workshop"],
        answers: PHP,
    },
    Framework {
        name: "Laravel",
        pattern: "laravel-route",
        column: PHP_COLUMN,
        proofs: &["php-laravel-migrations", "php-laravel-theatre"],
        answers: PHP,
    },
    Framework {
        name: "Ruby on Rails",
        pattern: "rails-route",
        column: "Ruby on Rails",
        proofs: &["ruby-rails-workshop"],
        answers: RAILS,
    },
    Framework {
        name: "Next.js",
        pattern: "next-app-route",
        column: "Next.js",
        proofs: &["js-next-prisma", "js-next-workshop"],
        answers: NEXT,
    },
    Framework {
        name: "Axum",
        pattern: "axum-route",
        column: "Rust: Axum",
        proofs: &["rust-request-library", "rust-request-migrations"],
        answers: AXUM,
    },
    go("net/http", "net-http-route"),
    go("chi", "chi-route"),
    go("Gin", "gin-route"),
    go("Echo", "echo-route"),
    go("gorilla/mux", "gorilla-mux-route"),
    Framework {
        name: "FastAPI",
        pattern: "fastapi-route",
        column: "Python: FastAPI",
        proofs: &["python-request-board", "python-request-orm"],
        answers: FASTAPI,
    },
    Framework {
        name: "Django",
        pattern: "django-route",
        column: "Python: Django",
        proofs: &["python-request-django"],
        answers: DJANGO,
    },
    Framework {
        name: ANOTHER,
        pattern: "",
        column: ANOTHER,
        proofs: &["php-symfony-desk", "python-flask-routes"],
        answers: OTHER,
    },
];

/// The columns of the table, each with one of its frameworks: all the
/// frameworks of a column have the same answers.
#[must_use]
pub fn columns() -> Vec<Framework> {
    let mut found: Vec<Framework> = Vec::new();
    for own in FRAMEWORKS {
        if found.iter().all(|other| other.column != own.column) {
            found.push(own);
        }
    }
    found
}
