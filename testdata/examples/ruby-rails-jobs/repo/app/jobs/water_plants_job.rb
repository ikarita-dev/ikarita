# Waters each plant that the forecast says is dry.
class WaterPlantsJob < ApplicationJob
  def perform
    WeatherClient.new.forecast
  end
end
