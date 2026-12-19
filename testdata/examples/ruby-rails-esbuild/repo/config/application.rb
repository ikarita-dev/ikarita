require_relative "boot"

require "rails/all"

# The phone desk: calls between the support team and the customers.
module PhoneDesk
  class Application < Rails::Application
    config.load_defaults 8.0
  end
end
