# Sends each person who is not signed in to the sign-in page.
class ApplicationController < ActionController::Base
  before_action :require_mechanic

  helper_method :current_mechanic

  private

  def current_mechanic
    @current_mechanic ||= Mechanic.find_by(id: session[:mechanic_id])
  end

  def require_mechanic
    redirect_to new_session_path, alert: "Sign in first." unless current_mechanic
  end
end
