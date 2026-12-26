use super::tests::{of, routes};

fn all(body: &str) -> Vec<String> {
    routes(&of(&format!(
        "Rails.application.routes.draw do\n{body}\nend\n"
    )))
}

#[test]
fn with_options_gives_its_options_to_each_call() {
    let own = all("  concern :batch do
    post :batch, on: :collection
  end
  with_options only: [:index], concerns: :batch do
    resources :tags
    resources :links, only: [:show]
  end
  resources :notes, only: :index");
    assert_eq!(
        own,
        [
            "GET /tags -> tags#index",
            "POST /tags/batch -> tags#batch",
            "GET /links/:id -> links#show",
            "POST /links/batch -> links#batch",
            "GET /notes -> notes#index",
        ]
    );
}

#[test]
fn nested_with_options_the_inner_one_wins() {
    let own = all("  with_options only: [:index], module: :admin do
    with_options only: [:show] do
      resources :tags
    end
    resources :links do
      resources :clicks
    end
  end
  with_options to: 'accounts#show' do
    get '/@:name', as: :short
    get '/old', to: 'old#show'
  end
  with_options to: redirect('/new') do
    get '/settings'
  end");
    assert_eq!(
        own,
        [
            "GET /tags/:id -> admin/tags#show",
            "GET /links -> admin/links#index",
            "GET /links/:link_id/clicks -> admin/admin/clicks#index",
            "GET /@:name -> accounts#show",
            "GET /old -> old#show",
        ]
    );
}

#[test]
fn the_name_of_the_block_takes_the_options() {
    let own = all("  with_options only: :index do |lists|
    lists.resources :tags do
      get :top, on: :collection
    end
    resources :notes, only: :show
    %w[a b].each do |name|
      get 'c', to: 'd#e'
    end
  end");
    assert_eq!(
        own,
        [
            "GET /tags -> tags#index",
            "GET /tags/top -> tags#top",
            "GET /notes/:id -> notes#show",
            "GET /c -> d#e",
        ]
    );
}

#[test]
fn the_options_of_a_block_do_not_go_into_a_concern() {
    let own = all("  concern :commented do
    resources :comments, only: :create
    resources :marks, except: [:index, :new, :create, :edit, :show, :update]
  end
  with_options param: :slug, only: :show do
    resources :posts, concerns: :commented
  end
  scope only: :index do
    resources :tags
    resources :links, only: :show
    resources :sites, except: [:new, :create, :edit, :show, :update, :destroy]
  end");
    assert_eq!(
        own,
        [
            "GET /posts/:slug -> posts#show",
            "POST /posts/:post_slug/comments -> comments#create",
            "DELETE /posts/:post_slug/marks/:id -> marks#destroy",
            "GET /tags -> tags#index",
            "GET /links/:id -> links#show",
            "GET /sites -> sites#index",
        ]
    );
}
