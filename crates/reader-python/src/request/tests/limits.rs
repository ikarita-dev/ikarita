//! The words for the tables that the map cannot name (33k).

use super::facts_of;

const APP: &str = "from fastapi import FastAPI\napp = FastAPI()\n@app.get('/')\ndef home(): pass\n";

/// The words of an App with this file next to its address, and the libraries
/// that the card of an address names.
fn unread(code: &str) -> (Vec<String>, Vec<String>) {
    let facts = facts_of(&[("main.py", APP), ("db.py", code)]);
    let [own] = &facts.not_followed[..] else {
        panic!("one App: {:?}", facts.not_followed);
    };
    for words in &own.unread {
        let said = own.unread_in("this app").join(" ");
        assert!(said.contains(&format!("In this app, {words}.")), "{said}");
    }
    let limits = facts.way_limits.expect("the limits of a way");
    // The card names a library only when the code has one.
    let said = limits
        .left_out
        .iter()
        .any(|own| own.contains("the queries of"));
    assert_eq!(said, !limits.builders.is_empty(), "{code}");
    (own.unread.clone(), limits.builders)
}

#[test]
fn an_app_with_tables_of_a_library_says_that_they_are_not_read() {
    let cases = [
        (
            "from django.db import models\n",
            "the tables of Django models are not read yet",
        ),
        (
            "from sqlmodel import SQLModel\nfrom tortoise.models import Model\nimport peewee\nfrom django.db import models\n",
            "the tables of Django models, Peewee and Tortoise ORM are not read yet",
        ),
        ("import aiosql\n", "the queries of aiosql are not read"),
    ];
    for (code, words) in cases {
        let (own, builders) = unread(code);
        assert_eq!(own, [words], "{code}");
        assert!(!builders.is_empty(), "{code}");
    }
}

#[test]
fn a_session_or_a_text_of_the_library_says_nothing_about_tables() {
    for code in [
        "import sqlite3\n",
        "from sqlalchemy import create_engine, text\n",
        "import sqlalchemy as sa\nfrom sqlalchemy.ext.asyncio import AsyncSession\n",
        "from sqlmodel import Session\n",
        // Their classes are tables on the map (33l).
        "from sqlalchemy.orm import DeclarativeBase\nclass Base(DeclarativeBase): pass\n",
    ] {
        assert_eq!(unread(code), (Vec::new(), Vec::new()), "{code}");
    }
}

/// The card of an address has the same words for all Apps, so it names no
/// library that only one of them has.
#[test]
fn an_app_says_nothing_about_the_library_of_another_one() {
    let facts = super::facts_in(&[
        ("one/requirements.txt", "fastapi\n"),
        ("one/main.py", APP),
        ("one/db.py", "from django.db import models\n"),
        ("two/requirements.txt", "fastapi\n"),
        ("two/main.py", APP),
    ]);
    let all = facts.not_followed.iter();
    let all: Vec<_> = all
        .map(|own| (own.app.as_str(), own.unread.len()))
        .collect();
    assert_eq!(all, [("python-app:one", 1), ("python-app:two", 0)]);
    let limits = facts.way_limits.expect("limits");
    assert!(limits.builders.is_empty());
    assert!(limits.left_out[0].contains("Django models, in the apps that use it"));
}
