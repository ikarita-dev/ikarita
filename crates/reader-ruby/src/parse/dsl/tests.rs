use super::{Arg, DslFile};
use crate::parse::RbParser;

fn dsl(source: &str) -> DslFile {
    RbParser::new().expect("parser").dsl(source)
}

/// Each call as `parent> method args`, with `+` for a block.
fn calls(file: &DslFile) -> Vec<String> {
    file.calls
        .iter()
        .map(|call| {
            let parent = call.parent.map_or_else(String::new, |at| {
                format!("{}> ", file.calls[at as usize].method)
            });
            let block = if call.block { " +" } else { "" };
            format!("{parent}{} {:?}{block}", call.method, call.args)
        })
        .collect()
}

#[test]
fn the_calls_of_a_routes_file_with_their_blocks() {
    let file = dsl(
        "Rails.application.routes.draw do\n  root \"pages#home\"\n  resources :orders, only: %i[index show] do\n    member do\n      get :preview\n    end\n  end\n  get \"/up\" => \"rails/health#show\", as: :up\n  if Rails.env.development?\n    mount Letters::Engine, at: \"/letters\"\n  else\n    get \"x\", to: redirect(\"/\")\n  end\n  devise_for :users\nend\n",
    );
    assert!(!file.partial);
    assert_eq!(
        file.calls[0].receiver.as_deref(),
        Some("Rails.application.routes")
    );
    let s = |v: &str| Arg::Str(v.to_owned());
    let y = |v: &str| Arg::Sym(v.to_owned());
    let pair = |k: Arg, v: Arg| Arg::Pair(Box::new(k), Box::new(v));
    assert_eq!(
        calls(&file),
        [
            "draw [] +".to_owned(),
            format!("draw> root {:?}", [s("pages#home")]),
            format!(
                "draw> resources {:?} +",
                [
                    y("orders"),
                    pair(y("only"), Arg::List(vec![y("index"), y("show")]))
                ]
            ),
            "resources> member [] +".to_owned(),
            format!("member> get {:?}", [y("preview")]),
            format!(
                "draw> get {:?}",
                [
                    pair(s("/up"), s("rails/health#show")),
                    pair(y("as"), y("up"))
                ]
            ),
            format!(
                "draw> mount {:?}",
                [
                    Arg::Const("Letters::Engine".to_owned()),
                    pair(y("at"), s("/letters"))
                ]
            ),
            format!("draw> get {:?}", [s("x"), pair(y("to"), Arg::Other)]),
            format!("draw> devise_for {:?}", [y("users")]),
        ]
    );
    assert_eq!(file.calls[4].line, 5);
}

#[test]
fn the_calls_of_inflections_and_an_error() {
    let file = dsl(
        "ActiveSupport::Inflector.inflections(:en) do |inflect|\n  inflect.irregular \"campus\", \"campuses\"\n  inflect.uncountable %w[staff]\n  inflect.plural(/^(ox)$/i, '\\1en')\nend\n",
    );
    let methods: Vec<(&str, Option<&str>)> = file
        .calls
        .iter()
        .map(|c| (c.method.as_str(), c.receiver.as_deref()))
        .collect();
    assert_eq!(
        methods,
        [
            ("inflections", Some("ActiveSupport::Inflector")),
            ("irregular", Some("inflect")),
            ("uncountable", Some("inflect")),
            ("plural", Some("inflect")),
        ]
    );
    assert_eq!(file.calls[3].args[0], Arg::Other);
    let broken = dsl("Rails.application.routes.draw do\n  get \"a\", to: \"a#b\"\n  get(\nend\n");
    assert!(broken.partial);
}
