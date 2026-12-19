require_relative "boot"

require "rails/all"

# Short notes that a team shares.
module Notes
  class Application < Rails::Application
    config.load_defaults 8.0
  end
end
