namespace :api do
  namespace :v1 do
    resources :visits, only: [:index, :show]
  end
end
