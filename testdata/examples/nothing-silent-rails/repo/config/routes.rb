Rails.application.routes.draw do
  resources :beds, only: [:index]
end
