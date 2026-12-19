# Reads the forecast of the next day.
class WeatherClient
  BASE = "https://api.skyfacts.dev"

  def forecast
    Net::HTTP.get(URI("#{BASE}/v2/forecast"))
  end
end
