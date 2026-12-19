module Accounts
  # The sign-in pages of the engine.
  class SessionsController < ActionController::Base
    def new
      MagicLink.new(nil)
    end
  end
end
