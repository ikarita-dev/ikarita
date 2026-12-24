//! Forms of code that real apps have.

use super::*;

/// The schema of the programs of this file.
const SCHEMA: (&str, &str) = (
    "db/1.sql",
    "CREATE TABLE books (id INT); CREATE TABLE loans (id INT);",
);

#[test]
fn gin_joins_a_path_without_a_slash_and_goes_through_a_chain_of_use() {
    let text = r#"package main

import "github.com/gin-gonic/gin"

func main() {
	r := gin.New()
	own := r.Group("/api").Use(auth).Use(log)
	own.GET("current/user", user)
}

func auth(c *gin.Context) {}
func log(c *gin.Context)  {}
func user(c *gin.Context) {}
"#;
    assert_eq!(
        answers(&[("main.go", text)]),
        ["GET /api/current/user -> user"]
    );
}

#[test]
fn a_route_with_a_known_path_has_no_twin_with_a_hole() {
    let text = r#"package main

import "net/http"

func main() {
	mux := http.NewServeMux()
	mux.HandleFunc("GET /books", books)
	base := base()
	if base == "" {
		http.Handle("/", mux)
	} else {
		http.Handle(base+"/", http.StripPrefix(base, mux))
	}
}

func books(w http.ResponseWriter, r *http.Request) {}
"#;
    let found = answers(&[("main.go", text)]);
    assert_eq!(found, ["GET /books -> books"]);
}

#[test]
fn a_function_in_a_variable_and_one_that_a_function_gives_back() {
    let text = r#"package main

import "net/http"

type app struct{}

func (app) fresh()  {}
func (app) stored() {}
func (app) rename() {}
func (app) remove() {}

func (a app) action(name string) func() {
	switch name {
	case "rename":
		return a.rename
	}
	return a.remove
}

var own app

func main() { http.HandleFunc("/x", x) }

func x(w http.ResponseWriter, r *http.Request) {
	get := own.fresh
	if r.FormValue("old") != "" {
		get = own.stored
	}
	get()
	own.action("rename")()
}
"#;
    assert_eq!(
        steps(&[("main.go", text)]),
        [
            "app.action > app.remove",
            "app.action > app.rename",
            "x > app.action",
            "x > app.fresh",
            "x > app.stored",
        ]
    );
}

#[test]
fn a_type_with_other_parameters_is_not_behind_an_interface() {
    let text = r#"package main

import "net/http"

type Book struct{}
type Loan struct{}
type books interface{ Insert(b *Book) (*Book, error) }
type bookRows struct{}
type loanRows struct{}

func (bookRows) Insert(b *Book) (*Book, error) { return b, nil }
func (loanRows) Insert(l *Loan) (*Loan, error) { return l, nil }

var own books

func main() { http.HandleFunc("/x", x) }

func x(w http.ResponseWriter, r *http.Request) { own.Insert(nil) }
"#;
    assert_eq!(steps(&[("main.go", text)]), ["x > bookRows.Insert"]);
}

#[test]
fn a_long_sum_and_a_table_before_a_part_that_is_not_known() {
    let columns = "id, ".repeat(600);
    let text = format!(
        r#"package main

import (
	"database/sql"
	"net/http"
)

func main() {{ http.HandleFunc("/x", x) }}

func x(w http.ResponseWriter, r *http.Request) {{
	var db *sql.DB
	db.Query("SELECT {columns} id" + r.FormValue("more") + " FROM books")
	db.Query("SELECT id FROM loans" + r.FormValue("where"))
}}
"#
    );
    assert_eq!(
        tables(&[("main.go", &text), SCHEMA]),
        ["read books", "read loans"]
    );
}

#[test]
fn a_statement_of_gorm_through_a_function() {
    let text = r#"package main

import (
	"net/http"

	"gorm.io/gorm"
)

type Category struct{ gorm.Model }

var db *gorm.DB

func main() { http.HandleFunc("/x", x) }

func recent(q *gorm.DB) *gorm.DB { return q.Where("id > 1") }

func x(w http.ResponseWriter, r *http.Request) {
	recent(db.Model(&Category{})).Count(nil)
}
"#;
    assert_eq!(tables(&[("main.go", text)]), ["read categories"]);
}

#[test]
fn a_function_that_makes_the_code_around_a_handler() {
    let text = r#"package main

import "net/http"

func main() { http.Handle("/x", signedIn("staff")(http.HandlerFunc(x))) }

func signedIn(role string) func(http.Handler) http.Handler {
	return func(next http.Handler) http.Handler { return next }
}

func x(w http.ResponseWriter, r *http.Request) {}
"#;
    let files = [("main.go", text)];
    assert_eq!(answers(&files), ["ANY /x -> x"]);
    assert_eq!(steps(&files), ["x > signedIn"]);
}
