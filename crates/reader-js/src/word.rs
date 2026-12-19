//! The word, the outputs and the tags of an App (19a, "The word, the
//! outputs and the tags"; D227): only from `package.json`, the Wrangler
//! files and the names of files. The table is fixed, in this one place.

use std::collections::HashSet;

use ikarita_model::Output;

use crate::apps::{App, Source, has_config};
use crate::manifest::Package;
use crate::paths::{at_or_below, folder_of, in_folder};
use crate::scan::Repo;

/// The words of the first rows of "The word": a package name, or a
/// configuration file of a framework.
const NAMED: [(&[&str], Option<&str>, &str); 8] = [
    (&["next"], Some("next"), "Next.js app"),
    (&["nuxt"], Some("nuxt"), "Nuxt app"),
    (&["astro"], Some("astro"), "Astro website"),
    (&["@sveltejs/kit"], None, "SvelteKit app"),
    (
        &["@react-router/dev", "@remix-run/dev"],
        None,
        "React Router app",
    ),
    (&["@angular/core"], None, "Angular app"),
    (&["expo", "react-native"], None, "React Native app"),
    (&["electron"], None, "Electron app"),
];

/// The packages that are a tag (19a, "The tags").
const TAGS: [&str; 41] = [
    "next",
    "nuxt",
    "astro",
    "vite",
    "react",
    "preact",
    "vue",
    "svelte",
    "solid-js",
    "@angular/core",
    "lit",
    "@hotwired/stimulus",
    "three",
    "expo",
    "react-native",
    "electron",
    "@tauri-apps/api",
    "express",
    "fastify",
    "hono",
    "koa",
    "@nestjs/core",
    "@trpc/server",
    "graphql",
    "commander",
    "yargs",
    "drizzle-orm",
    "prisma",
    "@prisma/client",
    "kysely",
    "typeorm",
    "mongoose",
    "pg",
    "postgres",
    "mysql2",
    "redis",
    "ioredis",
    "better-sqlite3",
    "better-auth",
    "@modelcontextprotocol/sdk",
    "@modelcontextprotocol/server",
];

/// True when the package names the framework as a package that the App
/// runs on. A library names its framework only in `peerDependencies` or
/// `devDependencies`: that is no word of the framework (D237). Electron
/// is the exception: an Electron app has `main` and the package in
/// `devDependencies`.
fn runs_on(package: Option<&Package>, name: &str) -> bool {
    package.is_some_and(|p| {
        let entry = p.field("main").is_some() || p.field("module").is_some() || p.exports.is_some();
        if !entry || name == "electron" {
            p.names(name)
        } else {
            [0, 3]
                .iter()
                .any(|at| p.lists[*at].iter().any(|d| d.name == name))
        }
    })
}

/// The word of the first rows of "The word": a package name or a
/// configuration file of a framework, or `None`.
pub(crate) fn framework_word(
    repo: &Repo<'_>,
    folder: &str,
    package: Option<&Package>,
) -> Option<&'static str> {
    NAMED
        .iter()
        .find(|(packages, config, _)| {
            packages.iter().any(|name| runs_on(package, name))
                || config.is_some_and(|config| has_config(repo, folder, config))
        })
        .map(|(_, _, word)| *word)
}

/// The word, the outputs and the tags of one App.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Words {
    pub word: &'static str,
    pub outputs: Vec<Output>,
    pub tags: Vec<String>,
}

/// What the words of an App need besides its files.
pub(crate) struct Facts<'a> {
    pub package: Option<&'a Package>,
    /// Its code is the `main` of a Wrangler file.
    pub worker: bool,
    /// A script of its package names one of its kept code files.
    pub scripted: bool,
    /// A Wrangler file serves its folder or a folder in it, for example its
    /// build output `web/dist` (D238).
    pub served: bool,
    /// The package names of the Apps of the repository.
    pub names: &'a HashSet<&'a str>,
}

/// The words of an App.
pub(crate) fn words(repo: &Repo<'_>, app: &App, facts: &Facts<'_>) -> Words {
    let folder = app.folder.as_str();
    let index = repo.has(&in_folder(folder, "index.html"));
    let entry = facts.package.is_some_and(|p| {
        p.field("main").is_some() || p.field("module").is_some() || p.exports.is_some()
    });
    let bin = facts.package.is_some_and(|p| p.has_bin);
    let vite_index = index
        || repo.files.iter().any(|path| {
            crate::paths::file_name(path) == "index.html"
                && at_or_below(folder, path)
                && folder_of(folder_of(path)) == folder
        });
    let runs_on = |name: &str| runs_on(facts.package, name);
    let served = facts.served;
    let word = match framework_word(repo, folder, facts.package) {
        Some(word) => word,
        None if app.source == Source::Importmap => crate::browser::BROWSER_CODE,
        None if facts.worker => "Worker",
        None if has_config(repo, folder, "vite") && (vite_index || served) => "Vite website",
        None if runs_on("vue") && holds(repo, folder, "vue") => "Vue app",
        None if runs_on("svelte") && holds(repo, folder, "svelte") => "Svelte app",
        None if served && !bin => "website",
        None if bin => "command-line program",
        None if entry && !index && !facts.scripted => "library",
        None if index => "website",
        None if app.source == Source::Program => "JavaScript program",
        None if app.source == Source::Package => "Node.js program",
        None => "website",
    };
    let mut outputs = Vec::new();
    if bin || matches!(word, "Node.js program" | "JavaScript program") {
        outputs.push(Output::Binary);
    }
    if facts.worker {
        outputs.push(Output::Worker);
    }
    if word == "Electron app" {
        outputs.push(Output::DesktopApp);
    }
    let site_word = (word.ends_with("website") || word.ends_with(" app"))
        && !matches!(word, "Electron app" | "React Native app");
    if site_word || (index && !matches!(word, "React Native app" | "Electron app")) {
        outputs.push(Output::Website);
    }
    if entry && outputs.is_empty() {
        outputs.push(Output::Library);
    }
    let tags = facts.package.map_or_else(Vec::new, |package| {
        TAGS.iter()
            .filter(|tag| !facts.names.contains(**tag))
            .filter(|tag| {
                [0, 1, 2]
                    .iter()
                    .any(|at| package.lists[*at].iter().any(|d| d.name == **tag))
            })
            .map(|tag| (*tag).to_owned())
            .collect()
    });
    Words {
        word,
        outputs,
        tags,
    }
}

/// True when a file with the extension is in the App folder, at any
/// depth, in no skipped path (D383).
fn holds(repo: &Repo<'_>, folder: &str, extension: &str) -> bool {
    repo.files.iter().any(|path| {
        crate::paths::extension(path) == Some(extension)
            && at_or_below(folder, path)
            && !crate::paths::is_skipped(path)
    })
}

#[cfg(test)]
mod tests;
