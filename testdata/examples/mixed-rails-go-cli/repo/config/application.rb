require_relative "boot"

require "rails/all"

# The shop: orders, payments and receipts for small sellers.
module Shop
  class Application < Rails::Application
    config.load_defaults 8.0
    config.autoload_lib(ignore: %w[assets tasks])
  end
end
