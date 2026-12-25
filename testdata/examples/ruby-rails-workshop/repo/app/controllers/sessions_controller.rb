# Signs a mechanic in and out.
class SessionsController < ApplicationController
  skip_before_action :require_mechanic, only: %i[new create]
  rate_limit to: 10, within: 3.minutes, only: :create

  def new
  end

  def create
    mechanic = Mechanic.authenticate_by(email: params[:email], password: params[:password])

    if mechanic
      reset_session
      session[:mechanic_id] = mechanic.id
      redirect_to root_path
    else
      flash.now[:alert] = "The e-mail address or the password is not correct."
      render :new, status: :unprocessable_entity
    end
  end

  def destroy
    reset_session
    redirect_to new_session_path, status: :see_other
  end
end
