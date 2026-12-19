require_relative "boot"

require "rails/all"

# The trip planner: maps, stops and plans of a trip.
module TripPlanner
  class Application < Rails::Application
    config.load_defaults 8.0
  end
end
