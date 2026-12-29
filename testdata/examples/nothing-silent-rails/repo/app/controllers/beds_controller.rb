class BedsController < ApplicationController
  def index
    render json: Bed.all
  end
end
