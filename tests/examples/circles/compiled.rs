//! Go and Rust. The compiler refuses some of these circles, but the map also
//! reads code that does not compile yet.

use super::{Files, SIZE, add, after, ends_with, others};

#[test]
fn functions_and_types_that_use_each_other_in_go() {
    let mut files = Files::new();
    add(&mut files, "go.mod", "module example.com/shop\n\ngo 1.22\n");
    let mut text = "package main\n\nimport (\n\t\"database/sql\"\n\t\"net/http\"\n)\n\nvar db *sql.DB\n\nfunc main() {\n\tm := http.NewServeMux()\n\tput0(m, m)\n\tm.HandleFunc(\"/start\", h0)\n\thttp.ListenAndServe(\":80\", w0(m))\n}\n".to_owned();
    for own in 0..SIZE {
        let (near, far) = (after(own, 1), after(own, 2));
        let texts = others(own, "\n", |other| {
            format!("\tif x == {other} {{ return \"/a\" + s{other}(x) + s{other}(x) }}")
        });
        let wraps = others(own, "\n", |other| {
            format!("\tif h == nil {{ return w{other}(w{other}(h)) }}")
        });
        let puts = others(own, "\n", |other| {
            format!("\tput{other}(m, x)\n\tput{other}(x, m)\n\tm.Handle(\"/x{other}/\", x)")
        });
        let calls = others(own, "\n", |other| format!("\th{other}(w, r)"));
        let holds = others(own, "; ", |other| format!("K{other}"));
        let methods = others(own, "\n", |other| {
            let next = after(other, 1);
            format!("func (k K{own}) m{other}() K{other} {{ return k.m{next}().m{other}() }}")
        });
        text += &format!(
            "func s{own}(x int) string {{\n{texts}\n\treturn s{near}(x) + t{far}\n}}\nvar t{own} = \"select \" + t{near} + t{far}\nfunc w{own}(h http.Handler) http.Handler {{\n{wraps}\n\treturn h\n}}\nfunc put{own}(m, x *http.ServeMux) {{\n{puts}\n\tm.HandleFunc(s{own}(1), h{own})\n}}\nfunc h{own}(w http.ResponseWriter, r *http.Request) {{\n{calls}\n\tdb.Query(s{own}(1))\n\tdb.Query(t{own})\n\tK{own}{{}}.m0().m1()\n\tK{own}{{}}.none()\n}}\ntype K{own} struct {{ {holds} }}\n{methods}\n"
        );
    }
    add(&mut files, "main.go", text);
    ends_with("go", &files, "/start");
}

#[test]
fn functions_and_modules_that_use_each_other_in_rust() {
    let mut files = Files::new();
    add(
        &mut files,
        "Cargo.toml",
        "[package]\nname = \"shop\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\naxum = \"0.8\"\nsqlx = \"0.8\"\ntokio = \"1\"\n",
    );
    let mut text = "use axum::{Router, routing::get};\n#[tokio::main]\nasync fn main() { let app = r0(Router::new()); axum::serve(l, app).await; }\n".to_owned();
    for own in 0..SIZE {
        let (near, far) = (after(own, 1), after(own, 2));
        let texts = others(own, "\n", |other| {
            format!(
                "if x == {other} {{ return format!(\"a{{}}{{}}\", s{other}(x), s{other}(x)); }}"
            )
        });
        let routers = others(own, "\n", |other| {
            format!(
                "if true {{ return r{other}(r).merge(r{other}(r)).nest(\"/x{other}\", r{other}(r)); }}"
            )
        });
        let calls = others(own, " ", |other| format!("h{other}().await;"));
        let methods = others(own, "\n", |other| {
            let next = after(other, 1);
            format!(
                "fn m{other}(&self) -> K{other} {{ let a = self.m{next}(); a.p{other}.m{next}() }}"
            )
        });
        let fields = others(own, ", ", |other| format!("p{other}: K{other}"));
        text += &format!(
            "pub mod n{own} {{ pub use super::n{near}::*; pub use super::n{far}::Z as Y; pub use super::n{near}::Y as Z; }}\nconst C{own}: &str = concat!(C{near}, C{far});\nfn s{own}(x: i32) -> String {{ {texts} s{near}(x) }}\nfn r{own}(r: Router) -> Router {{ {routers} r.route(\"/a{own}\", get(h{own})).route(&s{own}(1), get(n{own}::Y)) }}\nasync fn h{own}() {{ {calls} sqlx::query(&s{own}(1)).fetch_all(&p).await; sqlx::query(C{own}); K{own}::new().m0().m1(); }}\ntrait T{own}: T{near} + T{far} {{ fn t{own}(&self) {{ self.t{near}(); self.t{far}(); }} }}\npub struct K{own} {{ {fields} }}\nimpl K{own} {{ fn new() -> Self {{ K{near}::new() }} {methods} }}\n"
        );
    }
    add(&mut files, "src/main.rs", text);
    ends_with("rust", &files, "GET /a3");
}
