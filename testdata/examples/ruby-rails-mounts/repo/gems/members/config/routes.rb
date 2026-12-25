Members::Engine.routes.draw do
  resources :voices, only: [:index]
end
