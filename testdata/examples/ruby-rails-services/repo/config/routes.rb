Rails.application.routes.draw do
  resources :concerts, only: [:index, :show, :create]
  root "concerts#index"
end
