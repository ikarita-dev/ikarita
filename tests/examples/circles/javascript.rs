//! Next.js.

use super::{Files, SIZE, add, after, ends_with, others};

#[test]
fn modules_and_components_that_use_each_other_in_next() {
    let mut files = Files::new();
    add(
        &mut files,
        "package.json",
        r#"{"name":"shop","dependencies":{"next":"15.0.0","react":"19.0.0","drizzle-orm":"0.40.0"}}"#,
    );
    add(
        &mut files,
        "tsconfig.json",
        r#"{"extends":["./tsconfig0.json"],"compilerOptions":{"paths":{"@/*":["./*"]}}}"#,
    );
    for own in 0..SIZE {
        let (near, far) = (after(own, 1), after(own, 2));
        add(
            &mut files,
            format!("tsconfig{own}.json"),
            format!(r#"{{"extends":["./tsconfig{near}.json","./tsconfig{far}.json"]}}"#),
        );
        let imports = others(own, "\n", |other| {
            let next = after(other, 1);
            format!(
                "import d{other}, * as n{other} from './m{other}';\nimport {{ u{other}, k{other}, C{other}, useH{other}, act{other} }} from './m{other}';\nexport * from './m{other}';\nexport {{ e{next} as e{other} }} from './m{other}';"
            )
        });
        let texts = others(own, " ", |other| {
            format!("if (x === {other}) return `/a${{u{other}(x)}}${{k{other}}}`;")
        });
        let hooks = others(own, " ", |other| format!("useH{other}();"));
        let acts = others(own, " ", |other| {
            format!("await act{other}(x); await n{other}.n{own}.act{other}();")
        });
        let shows = others(own, "", |other| {
            format!("<C{other}><n{other}.C{other}/><d{other}/></C{other}>")
        });
        add(
            &mut files,
            format!("lib/m{own}.tsx"),
            format!(
                "{imports}\nexport function u{own}(x) {{ {texts} return u{near}(x); }}\nexport const k{own} = x ? k{near} + k{far} : k{far};\nexport function useH{own}() {{ {hooks} useEffect(() => {{ fetch(u{own}(k{own})); fetch(k{own}); }}, []); }}\nexport async function act{own}(x) {{ {acts} fetch(u{own}(1)); }}\nexport function C{own}() {{ useH{own}(); return <>{shows}</>; }}\nexport default dynamic(() => import('./m{near}'));\n"
            ),
        );
        add(
            &mut files,
            format!("app/p{own}/page.tsx"),
            format!(
                "import D, {{ C{own}, missing{own}, e{own} }} from '@/lib/m{own}';\nexport default function Page() {{ missing{own}(); e{own}(); return <C{own}><D/></C{own}>; }}\n"
            ),
        );
        add(
            &mut files,
            format!("app/api/a{own}/route.ts"),
            format!("export {{ act{own} as GET, nothing as POST }} from '@/lib/m{own}';\n"),
        );
    }
    ends_with("next", &files, "/api/a1");
}
