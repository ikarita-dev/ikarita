require_relative "boot"

require "rails/all"

Bundler.require(*Rails.groups)

# A bike workshop: the staff follow each repair from the counter to the payment.
module Workshop
  class Application < Rails::Application
    config.load_defaults 8.0
    config.autoload_lib(ignore: %w[assets tasks])
    config.active_job.queue_adapter = :solid_queue
    config.time_zone = "UTC"
  end
end
