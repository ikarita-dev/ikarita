Rails.application.routes.draw do
  resources :notes, only: %i[index destroy]
end
