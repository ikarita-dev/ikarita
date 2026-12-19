# Asks the planning assistant for the stops of a trip.
class PlannerClient
  DEFAULT_ENDPOINT = "http://127.0.0.1:4100".freeze

  def endpoint
    ENV.fetch("PLANNER_URL", DEFAULT_ENDPOINT)
  end
end
