# Signs a person in with a magic link.
class SessionsController < ActionController::Base
  def create
    Accounts::MagicLink.new(params[:email]).send!
  end
end
