# Shows each bike with its repairs, and adds a bike to a customer.
class BikesController < ApplicationController
  before_action :set_bike, only: %i[show edit update]

  def index
    @bikes = Bike.includes(:customer).order(:brand, :frame_number)
  end

  def show
    @repairs = @bike.repairs.order(created_at: :desc)
  end

  def new
    @bike = customer.bikes.new
  end

  def edit
  end

  def create
    @bike = customer.bikes.new(bike_params)

    if @bike.save
      redirect_to @bike, notice: "The bike is saved."
    else
      render :new, status: :unprocessable_entity
    end
  end

  def update
    if @bike.update(bike_params)
      redirect_to @bike, notice: "The bike is changed."
    else
      render :edit, status: :unprocessable_entity
    end
  end

  private

  def customer
    @customer ||= Customer.find(params.expect(:customer_id))
  end

  def set_bike
    @bike = Bike.find(params.expect(:id))
  end

  def bike_params
    params.expect(bike: %i[brand model frame_number])
  end
end
