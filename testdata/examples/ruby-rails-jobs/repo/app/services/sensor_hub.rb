# Lists the sensors of the hub.
class SensorHub
  include HTTParty
  base_uri "https://hub.sensorly.dev"

  def sensors = self.class.get("/sensors")
end
