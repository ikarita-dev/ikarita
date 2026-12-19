Rails.application.routes.draw do
  devise_for :users
  root "pages#home"
  get "about", to: "pages#about"
  get "up" => "rails/health#show", as: :rails_health_check
  get "old-home", to: redirect("/")

  concern :commentable do
    resources :comments, only: [:index, :create]
  end

  resources :patients do
    resources :appointments, only: [:index, :create, :show] do
      member do
        post :confirm
      end
      get :calendar, on: :collection
    end
    resources :notes, shallow: true, only: [:index, :show, :destroy]
  end
  resource :profile, only: [:show, :update], controller: "staff"
  resources :staff, only: :index, concerns: :commentable

  namespace :admin do
    root to: "dashboard#show"
    resources :patients, only: :index, path: "people"
  end

  match "webhooks/payments", to: "payments#receive", via: [:post, :put]

  %w[privacy terms].each do |page|
    get page, to: "pages##{page}"
  end

  mount Reports::Engine => "/reports"
  if Rails.env.development?
    mount Sidekiq::Web => "/jobs"
  end

  draw :api
end
