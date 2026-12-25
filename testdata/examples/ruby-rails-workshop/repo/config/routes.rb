Rails.application.routes.draw do
  root "repairs#index"

  resource :session, only: %i[new create destroy]

  resources :customers, except: :destroy do
    resources :bikes, only: %i[new create]
  end
  resources :bikes, only: %i[index show edit update]

  resources :repairs, except: :destroy do
    resource :invoice, only: :create
    patch :finish, on: :member
    patch :collect, on: :member
  end
  resources :parts, except: %i[show destroy]

  resources :invoices, only: %i[index show] do
    post :pay, on: :member
    get :paid, on: :member
  end
end
