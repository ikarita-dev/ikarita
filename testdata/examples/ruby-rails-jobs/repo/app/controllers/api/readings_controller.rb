module Api
  # Takes the readings of the sensors.
  class ReadingsController < ApplicationController
    def create
      Plant.find(params[:plant_id]).record(params[:value])
    end
  end
end
