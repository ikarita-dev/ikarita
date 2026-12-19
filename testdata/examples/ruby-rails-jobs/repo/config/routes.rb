Rails.application.routes.draw do
  resources :plants, only: [:index, :show]
  namespace :api do
    resources :readings, only: :create
  end
end
