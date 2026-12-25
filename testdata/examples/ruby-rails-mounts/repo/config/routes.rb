Rails.application.routes.draw do
  mount Members::Engine, at: "/members"
  resources :concerts, only: [:index, :show]
  root "concerts#index"
end
