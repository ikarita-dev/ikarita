use super::{Drawn, draw};
use crate::parse::{DslFile, RbParser};
use ikarita_jsonc::inflect::Inflections;

fn dsl(source: &str) -> DslFile {
    RbParser::new().expect("parser").dsl(source)
}

/// The routes as `METHOD path -> controller#action`.
pub(super) fn routes(drawn: &Drawn) -> Vec<String> {
    drawn
        .routes
        .iter()
        .map(|r| {
            format!(
                "{} {} -> {}#{}",
                r.method,
                r.path,
                r.controller.as_deref().unwrap_or("?"),
                r.action.as_deref().unwrap_or("?")
            )
        })
        .collect()
}

pub(super) fn of(source: &str) -> Drawn {
    let file = dsl(source);
    draw(("config/routes.rb", &file), &[], &Inflections::default())
}

fn has(drawn: &Drawn, route: &str) {
    let all = routes(drawn);
    assert!(all.iter().any(|r| r == route), "{route} not in {all:#?}");
}

#[test]
fn resources_give_the_seven_actions() {
    let drawn = of(
        "Rails.application.routes.draw do\n  resources :orders\n  resource :profile, only: [:show, :edit]\n  resources :people, except: :destroy\nend\n",
    );
    assert_eq!(
        routes(&drawn)[..8],
        [
            "GET /orders -> orders#index",
            "POST /orders -> orders#create",
            "GET /orders/new -> orders#new",
            "GET /orders/:id/edit -> orders#edit",
            "GET /orders/:id -> orders#show",
            "PATCH /orders/:id -> orders#update",
            "PUT /orders/:id -> orders#update",
            "DELETE /orders/:id -> orders#destroy",
        ]
    );
    has(&drawn, "GET /profile -> profiles#show");
    has(&drawn, "GET /profile/edit -> profiles#edit");
    assert!(
        !routes(&drawn)
            .iter()
            .any(|r| r.starts_with("PATCH /profile"))
    );
    assert!(
        !routes(&drawn)
            .iter()
            .any(|r| r.starts_with("DELETE /people"))
    );
    assert_eq!(drawn.routes[0].place.line, Some(2));
}

#[test]
fn nested_resources_namespaces_and_scopes() {
    let drawn = of(r#"Rails.application.routes.draw do
  root "pages#home"
  resources :orders, only: [] do
    resources :line_items, only: :index
    member do
      get :preview
    end
    collection { get "search" }
    get :export, on: :collection
    post "pay", to: "payments#create"
  end
  namespace :admin do
    root to: "dashboard#show"
    resources :users, param: :slug, path: "people" do
      resources :notes, only: :index
    end
  end
  scope "(:locale)", module: :shop do
    get "about", to: "pages#about"
  end
  controller :sessions do
    get "login" => :new
    delete "logout", action: :destroy
  end
  get "/up" => "rails/health#show", as: :rails_health_check
  get "photos/search"
  match "hook", to: "hooks#receive", via: [:get, :post]
  match "any", to: "hooks#any", via: :all
  match "media/*key", to: "media#show", via: [:get, :head]
  resource :wizard, only: :show do
    post :trailer_audio, action: :upload_trailer, path: "trailer-audio"
  end
  get "elsewhere", to: redirect("/")
end
"#);
    has(&drawn, "GET / -> pages#home");
    has(
        &drawn,
        "GET /orders/:order_id/line_items -> line_items#index",
    );
    has(&drawn, "GET /orders/:id/preview -> orders#preview");
    has(&drawn, "GET /orders/search -> orders#search");
    has(&drawn, "GET /orders/export -> orders#export");
    has(&drawn, "POST /orders/:order_id/pay -> payments#create");
    has(&drawn, "GET /admin -> admin/dashboard#show");
    has(&drawn, "GET /admin/people/:slug -> admin/users#show");
    has(
        &drawn,
        "GET /admin/people/:user_slug/notes -> admin/notes#index",
    );
    has(&drawn, "GET /(:locale)/about -> shop/pages#about");
    has(&drawn, "GET /login -> sessions#new");
    has(&drawn, "DELETE /logout -> sessions#destroy");
    has(&drawn, "GET /up -> rails/health#show");
    has(&drawn, "GET /photos/search -> photos#search");
    has(&drawn, "GET /hook -> hooks#receive");
    has(&drawn, "POST /hook -> hooks#receive");
    has(&drawn, "ANY /any -> hooks#any");
    has(&drawn, "GET /media/*key -> media#show");
    has(&drawn, "HEAD /media/*key -> media#show");
    has(
        &drawn,
        "POST /wizard/trailer-audio -> wizards#upload_trailer",
    );
    assert!(!routes(&drawn).iter().any(|r| r.contains("elsewhere")));
    assert!(drawn.entries.is_empty(), "{:?}", drawn.entries);
}

#[test]
fn shallow_concerns_mounts_branches_and_gems() {
    let drawn = of(r#"Accounts::Engine.routes.draw do
  concern :commentable do
    resources :comments, only: [:index, :show]
  end
  resources :posts, shallow: true, concerns: :commentable
  resources :articles do
    concerns :commentable
    resources :tags, only: [:index, :show], shallow: true
  end
  resource :account, only: [] do
    resources :keys, only: :show, shallow: true
  end
  mount Sidekiq::Web => "/sidekiq"
  mount Letters::Engine, at: "/letters"
  if Rails.env.development?
    get "debug", to: "debug#show"
  else
    get "status", to: "status#show"
  end
  devise_for :users
  authenticate :user do
    get "secret", to: "secrets#show"
  end
  %w[about terms].each do |page|
    get page, to: "pages##{page}"
  end
end
"#);
    assert_eq!(drawn.module.as_deref(), Some("Accounts"));
    has(&drawn, "GET /posts/:post_id/comments -> comments#index");
    has(&drawn, "GET /comments/:id -> comments#show");
    has(
        &drawn,
        "GET /articles/:article_id/comments/:id -> comments#show",
    );
    has(&drawn, "GET /articles/:article_id/tags -> tags#index");
    has(&drawn, "GET /tags/:id -> tags#show");
    has(&drawn, "GET /account/keys/:id -> keys#show");
    has(&drawn, "GET /debug -> debug#show");
    has(&drawn, "GET /status -> status#show");
    has(&drawn, "GET /secret -> secrets#show");
    let mounts: Vec<(Option<&str>, &str)> = drawn
        .mounts
        .iter()
        .map(|m| (m.target.as_deref(), m.path.as_str()))
        .collect();
    assert_eq!(
        mounts,
        [
            (Some("Sidekiq::Web"), "/sidekiq/*"),
            (Some("Letters::Engine"), "/letters/*")
        ]
    );
    let entries: Vec<(&str, Option<u32>)> = drawn
        .entries
        .iter()
        .map(|e| (e.text.as_str(), e.place.as_ref().and_then(|p| p.line)))
        .collect();
    assert_eq!(
        entries,
        [
            ("routes that a gem adds with a method", Some(20)),
            ("routes whose path is not a fixed text", Some(25)),
        ]
    );
}

#[test]
fn a_drawn_file_and_a_loop_of_concerns() {
    let main = dsl(
        "Rails.application.routes.draw do\n  draw :admin\n  draw :admin\n  draw :missing\nend\n",
    );
    let admin =
        dsl("namespace :admin do\n  resources :reports, only: :index\n  draw :admin\nend\n");
    let named = [(
        "admin".to_owned(),
        "config/routes/admin.rb".to_owned(),
        admin,
    )];
    let drawn = draw(("config/routes.rb", &main), &named, &Inflections::default());
    assert_eq!(
        routes(&drawn),
        [
            "GET /admin/reports -> admin/reports#index",
            "GET /admin/reports -> admin/reports#index"
        ]
    );
    assert_eq!(drawn.routes[0].place.path, "config/routes/admin.rb");
    let looped = of(
        "Rails.application.routes.draw do\n  concern :a do\n    concerns :a\n    get \"x\", to: \"x#y\"\n  end\n  resources :b, only: [], concerns: :a\nend\n",
    );
    assert_eq!(routes(&looped), ["GET /b/:b_id/x -> x#y"]);
}

#[test]
fn a_part_of_a_path_that_is_not_fixed_shows_as_an_ellipsis() {
    let drawn = of(r##"Rails.application.routes.draw do
  %w[about terms].each do |page|
    get page, to: "pages##{page}"
    get "#{page}/print", to: "pages#print"
    get page
  end
  scope ENV["ROOT"] do
    resources :orders, only: [:index, :show]
  end
  namespace :admin, path: "#{prefix}-admin" do
    root to: "home#show"
  end
  get "x", to: "y#z", path: name
  get "#{old}", to: redirect("/")
  mount Sidekiq::Web => Settings.path
end
"##);
    assert_eq!(
        routes(&drawn),
        [
            "GET /… -> pages#?",
            "GET /…/print -> pages#print",
            "GET /…/orders -> orders#index",
            "GET /…/orders/:id -> orders#show",
            "GET /…-admin -> admin/home#show",
            "GET /… -> y#z",
        ]
    );
    assert_eq!(drawn.mounts[0].path, "/…/*");
    let lines: Vec<Option<u32>> = drawn
        .entries
        .iter()
        .map(|e| e.place.as_ref().and_then(|p| p.line))
        .collect();
    assert_eq!(
        lines,
        [3, 4, 5, 8, 11, 13, 15].map(Some),
        "one entry for each line"
    );
}
