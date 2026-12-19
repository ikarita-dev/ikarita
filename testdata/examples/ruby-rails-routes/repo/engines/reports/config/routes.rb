Reports::Engine.routes.draw do
  resources :summaries, only: :index
end
