use ikarita_model::Budget;

use super::*;
use crate::patterns::{lines, unit_of};

fn find(files: &[(&str, &str)]) -> Vec<String> {
    lines(&NetHttpRoute.find(&unit_of(files), &mut Budget::default()))
}

#[test]
fn the_example_of_the_spec() {
    let text = "package api\n\nimport \"net/http\"\n\nfunc Routes(mux *http.ServeMux) {\n\tmux.HandleFunc(\"GET /products/{id}\", showProduct)\n\tmux.Handle(\"/static/\", files)\n}\n\nfunc init() { http.HandleFunc(\"example.com/health\", health) }\n";
    assert_eq!(
        find(&[("api/routes.go", text)]),
        [
            "ANY /static/ api/routes.go:7",
            "ANY example.com/health api/routes.go:10",
            "GET /products/{id} api/routes.go:6",
        ]
    );
}

#[test]
fn each_receiver_and_each_pattern() {
    let a = r#"package api

import web "net/http"

type server struct{ mux *web.ServeMux }

func newMux() *web.ServeMux { return web.NewServeMux() }

func routes(s *server) {
	m1 := web.NewServeMux()
	m2 := &web.ServeMux{}
	var m3 = new(web.ServeMux)
	m4 := newMux()
	m1.HandleFunc("get /a", nil)
	m2.Handle("POST  /b", nil)
	m3.Handle("\t/c", nil)
	m4.HandleFunc(`DELETE /d/{id}`, nil)
	s.mux.Handle("/e", nil)
	web.DefaultServeMux.Handle("/f", nil)
	web.Handle(pattern, nil)
	web.Handle("nopath", nil)
	other().Handle("/g", nil)
	unknown.HandleFunc("/h", nil)
	m1.HandleFunc("/i", nil, 3)
}
"#;
    assert_eq!(
        find(&[("api/a.go", a)]),
        [
            "ANY /c api/a.go:16",
            "ANY /e api/a.go:18",
            "ANY /f api/a.go:19",
            "DELETE /d/{id} api/a.go:17",
            "POST /b api/a.go:15",
            "get /a api/a.go:14",
            "! net/http route patterns that the map cannot read api/a.go:20",
            "! net/http route patterns that the map cannot read api/a.go:21",
        ]
    );
}

#[test]
fn the_names_are_known_across_the_files_of_the_unit() {
    let a = "package api\n\nimport \"net/http\"\n\nvar mux = http.NewServeMux()\n";
    let b = "package api\n\nfunc init() {\n\tmux.HandleFunc(\"/x\", nil)\n}\n";
    assert_eq!(find(&[("a.go", a), ("b.go", b)]), ["ANY /x b.go:4"]);
}

#[test]
fn a_route_label() {
    assert_eq!(route_label("GET /x"), Some("GET /x".to_owned()));
    assert_eq!(
        route_label("example.com/"),
        Some("ANY example.com/".to_owned())
    );
    assert_eq!(route_label("GET x"), None);
}
