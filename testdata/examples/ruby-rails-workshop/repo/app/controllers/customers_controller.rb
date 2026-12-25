# Keeps the names and the addresses of the customers.
class CustomersController < ApplicationController
  before_action :set_customer, only: %i[show edit update]

  def index
    @customers = Customer.search(params[:query]).order(:name)
  end

  def show
    @bikes = @customer.bikes.order(:model)
  end

  def new
    @customer = Customer.new
  end

  def edit
  end

  def create
    @customer = Customer.new(customer_params)

    if @customer.save
      redirect_to @customer, notice: "The customer is saved."
    else
      render :new, status: :unprocessable_entity
    end
  end

  def update
    if @customer.update(customer_params)
      redirect_to @customer, notice: "The customer is changed."
    else
      render :edit, status: :unprocessable_entity
    end
  end

  private

  def set_customer
    @customer = Customer.find(params.expect(:id))
  end

  def customer_params
    params.expect(customer: %i[name email phone])
  end
end
