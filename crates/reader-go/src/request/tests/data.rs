//! The steps, the tables and the templates of a request.

use super::*;

const HEAD: &str = r#"package main

import (
	"database/sql"
	"fmt"
	"net/http"

	"gorm.io/gorm"
)

func main() { http.HandleFunc("/x", x) }
"#;

fn with(code: &str) -> String {
    format!("{HEAD}\n{code}")
}

const SCHEMA: (&str, &str) = (
    "db/1.sql",
    "CREATE TABLE books (id INT); CREATE TABLE loans (id INT);",
);

#[test]
fn an_interface_goes_to_its_types_and_not_to_the_one_of_a_test() {
    let code = with(
        r#"
type store interface{ Save() error }
type disk struct{}
func (disk) Save() error { return nil }
type box struct{ *disk }
type mockStore struct{}
func (mockStore) Save() error { return nil }

type sender interface{ Send() }
type mail struct{}
func (*mail) Send() {}
type paper struct{ *mail }
type sms struct{}
func (sms) Send() {}

type app struct{ store store; sender sender }
var own app
func x(w http.ResponseWriter, r *http.Request) { own.store.Save(); own.sender.Send() }
"#,
    );
    assert_eq!(
        steps(&[("main.go", &code)]),
        ["x > disk.Save", "x > ~mail.Send", "x > ~sms.Send"]
    );
}

/// D875: a value of the running program chooses the function.
#[test]
fn a_function_in_a_map_or_a_list_of_the_package() {
    let code = with(
        r#"
type rule struct{ least int; apply func(string) string }
var shared = rule{apply: upper}
var rules = map[string]rule{
	"trim": {apply: trim},
	"cut": {least: 1, apply: func(own string) string { return cut(own) }},
	"upper": shared,
}
var checks = []func(string) string{lower}
var other = []func(string) string{unused}
func upper(own string) string { return own }
func lower(own string) string { return own }
func trim(own string) string { return own }
func cut(own string) string { return own }
func more(own string) []string { return nil }
func unused(own string) string { return own }
func x(w http.ResponseWriter, r *http.Request) {
	if rule, ok := rules[r.URL.Path]; ok { rule.apply("a") }
	for _, check := range checks { check("a") }
	names := append([]string{}, more("a")...)
}
"#,
    );
    assert_eq!(
        steps(&[("main.go", &code)]),
        [
            "closure at line 18 > cut",
            "x > ~closure at line 18",
            "x > ~lower",
            "x > more",
            "x > ~trim",
            "x > ~upper"
        ]
    );
}

#[test]
fn a_method_through_a_result_a_field_a_range_and_a_type_switch() {
    let code = with(
        r#"
type shelf struct{ books []*book }
type book struct{}
func (b *book) open() {}
func (b *book) read() {}
func (b *book) burn() {}
func find() (*shelf, error) { return nil, nil }
func run(f func()) { f() }
func x(w http.ResponseWriter, r *http.Request) {
	s, err := find()
	for _, b := range s.books { b.open() }
	run(s.books[0].read)
	var any interface{}
	switch v := any.(type) { case *book: v.burn() }
}
"#,
    );
    assert_eq!(
        steps(&[("main.go", &code)]),
        [
            "x > book.burn",
            "x > book.open",
            "x > book.read",
            "x > find",
            "x > run"
        ]
    );
}

#[test]
fn the_tables_of_the_texts() {
    let code = with(
        r#"
const columns = "id"
const one = "SELECT " + columns + " FROM books"
func x(w http.ResponseWriter, r *http.Request) {
	var db *sql.DB
	db.Query(one)
	q := "DELETE FROM loans"
	db.Exec(q)
	db.Exec(fmt.Sprintf("INSERT INTO %s (id) VALUES (1)", "books"))
	db.Exec("SELECT * FROM " + r.FormValue("t"))
	db.Exec("SELECT * FROM shelves")
	fmt.Printf("select one from loans")
}
"#,
    );
    let files = [("main.go", code.as_str()), SCHEMA];
    assert_eq!(tables(&files), ["read books", "write books", "write loans"]);
    let open = format!("! {OPEN_TABLE} main.go:22");
    assert!(routes(&files).contains(&open), "{:?}", routes(&files));
    // With no `CREATE TABLE`, the names are not sure.
    assert_eq!(
        tables(&files[..1]),
        [
            "read ~books",
            "read ~shelves",
            "write ~books",
            "write ~loans"
        ]
    );
}

#[test]
fn the_tables_of_gorm() {
    let code = with(
        r#"
type Author struct{ ID uint }
type Book struct{ gorm.Model; Author Author }
type Loan struct{}
func (Loan) TableName() string { return "lent" }
type Lamp struct{}
var tables = []any{&Author{}}
func migrate(db *gorm.DB) { for _, t := range tables { db.AutoMigrate(t) } }

type repo struct{ *gorm.DB }
var own repo
func x(w http.ResponseWriter, r *http.Request) {
	var books []Book
	q := own.Where("id > ?", 1)
	q = q.Preload("Author").Order("id")
	q.Find(&books)
	own.Create(&Loan{})
	own.Model(&Lamp{}).Update("on", true)
	own.Table("shelves s").Count(nil)
	own.Raw("SELECT 1").Scan(&books)
	own.Save(r)
}
"#,
    );
    let files = [("main.go", code.as_str())];
    assert_eq!(
        tables(&files),
        [
            "read authors",
            "read books",
            "read ~shelves",
            "write lent",
            "write ~lamps"
        ]
    );
    let open = format!("! {OPEN_TABLE} main.go:33");
    assert!(routes(&files).contains(&open), "{:?}", routes(&files));
}

#[test]
fn the_templates_by_name_through_a_helper() {
    let code = r#"package main

import (
	"html/template"
	"net/http"
	"path/filepath"
)

var pages map[string]*template.Template
var fixed = template.Must(template.New("x").ParseFiles("web/fixed.html"))

func main() { http.HandleFunc("/x", x) }

func show(w http.ResponseWriter, name string) { load(w, name+".html") }

func load(w http.ResponseWriter, file string) {
	t, _ := template.ParseFiles(filepath.Join("web", file), "web/layout.html")
	t.Execute(w, nil)
}

func x(w http.ResponseWriter, r *http.Request) {
	show(w, "books")
	pages["home.html"].Execute(w, nil)
	fixed.Execute(w, nil)
	fixed.ExecuteTemplate(w, r.FormValue("page"), nil)
}
"#;
    let files = [
        ("main.go", code),
        ("web/books.html", "{{template \"row\" .}}"),
        ("web/fixed.html", ""),
        ("web/home.html", ""),
        ("web/layout.html", "<script src=\"/web/app.js\"></script>"),
        ("web/other.html", ""),
        ("web/row.html", "{{define \"row\"}}{{end}}"),
        ("web/app.js", ""),
    ];
    let mut found = steps(&files);
    found.sort();
    assert_eq!(
        found,
        [
            "load > web/layout.html",
            "show > load",
            "web/books.html > web/row.html",
            "web/layout.html > ~web/app.js",
            "x > show",
            "x > web/books.html",
            "x > web/fixed.html",
            "x > web/home.html",
        ]
    );
    let open = format!("! {OPEN_TEMPLATE} main.go:25");
    assert!(routes(&files).contains(&open), "{:?}", routes(&files));
}
