//! The frameworks that the map follows in one repository (39b): what the
//! first page of the map says about their requests and tables.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{PartFact, Role, StableName};

use crate::run::ReaderFacts;

/// A framework with the path of a request, or a group of them with one word.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Stack {
    CakePhp,
    Laravel,
    Rails,
    Next,
    Axum,
    /// net/http, chi, Gin, Echo and gorilla/mux.
    Go,
    FastApi,
    /// Django, also with its REST framework.
    Django,
}

impl Stack {
    pub const ALL: [Stack; 8] = [
        Stack::CakePhp,
        Stack::Laravel,
        Stack::Rails,
        Stack::Next,
        Stack::Axum,
        Stack::Go,
        Stack::FastApi,
        Stack::Django,
    ];

    /// The word before `app` in a sentence.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Stack::CakePhp => "CakePHP",
            Stack::Laravel => "Laravel",
            Stack::Rails => "Rails",
            Stack::Next => "Next.js",
            Stack::Axum => "Axum",
            Stack::Go => "Go",
            Stack::FastApi => "FastAPI",
            Stack::Django => "Django",
        }
    }

    /// What the map does not find about the tables of such an app.
    #[must_use]
    pub fn limit(self) -> &'static str {
        match self {
            Stack::CakePhp | Stack::Laravel => {
                "tables with no model that only a job or a command uses"
            }
            Stack::Rails => "which code of a Rails app reads a table, and which code writes it",
            Stack::Next => "tables of a Next.js app that do not come from Prisma or Drizzle",
            Stack::Axum | Stack::Go | Stack::FastApi | Stack::Django => {
                "tables that only a job or a command uses"
            }
        }
    }

    /// The framework of an address or a page, from the pattern that found it.
    fn of(pattern: &str) -> Option<Self> {
        Some(match pattern {
            "cakephp-route" => Stack::CakePhp,
            "laravel-route" => Stack::Laravel,
            "rails-route" => Stack::Rails,
            "next-app-route" | "next-app-page" | "next-pages-api" | "next-pages-page" => {
                Stack::Next
            }
            "axum-route" => Stack::Axum,
            "net-http-route" | "chi-route" | "gin-route" | "echo-route" | "gorilla-mux-route" => {
                Stack::Go
            }
            "fastapi-route" => Stack::FastApi,
            "django-route" | "drf-route" => Stack::Django,
            _ => return None,
        })
    }

    /// The framework of the addresses and the pages of a part.
    fn of_part(part: &PartFact) -> Option<Self> {
        let routes = part.entry_points.iter().map(|own| &own.pattern);
        let mut patterns = routes.chain(part.pages.iter().map(|own| &own.pattern));
        patterns.find_map(|own| Stack::of(own))
    }
}

/// The Apps of a repository, by what the map knows of their requests.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Followed {
    /// The frameworks with an address, and how many Apps have each one.
    pub stacks: BTreeMap<Stack, usize>,
    /// True when an App has code that no request of these Apps passes.
    pub others: bool,
}

/// What the readers follow in this repository.
pub(crate) fn followed(all: &[ReaderFacts]) -> Followed {
    let parts = all.iter().flat_map(|own| &own.facts.parts);
    let parts: HashMap<&StableName, &PartFact> = parts.map(|part| (&part.name, part)).collect();
    let app_of = |name: &StableName| {
        let mut part = *parts.get(name)?;
        for _ in 0..=parts.len() {
            if part.role == Role::App {
                return Some(part);
            }
            part = parts.get(part.parent.as_ref()?)?;
        }
        None
    };
    let mut passed: BTreeSet<&StableName> = BTreeSet::new();
    let mut stacks: BTreeMap<Stack, BTreeSet<&StableName>> = BTreeMap::new();
    for own in all {
        for start in &own.facts.starts {
            let app = app_of(&start.owner);
            let stack = parts.get(&start.owner).copied().and_then(Stack::of_part);
            let found = stack.zip(app);
            if let Some((stack, app)) = found {
                stacks.entry(stack).or_default().insert(&app.name);
                passed.insert(&app.name);
            }
        }
        passed.extend(own.facts.not_followed.iter().map(|own| &own.app));
    }
    let mut apps = parts.values().filter(|part| part.role == Role::App);
    Followed {
        stacks: stacks
            .into_iter()
            .map(|(stack, apps)| (stack, apps.len()))
            .collect(),
        others: apps.any(|app| !passed.contains(&app.name)),
    }
}
