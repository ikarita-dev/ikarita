# Keeps the stock: the parts, their prices and how many are left.
class PartsController < ApplicationController
  before_action :set_part, only: %i[edit update]

  def index
    @parts = Part.order(:name)
  end

  def new
    @part = Part.new
  end

  def edit
  end

  def create
    @part = Part.new(part_params)

    if @part.save
      redirect_to parts_path, notice: "The part is saved."
    else
      render :new, status: :unprocessable_entity
    end
  end

  def update
    if @part.update(part_params)
      redirect_to parts_path, notice: "The part is changed."
    else
      render :edit, status: :unprocessable_entity
    end
  end

  private

  def set_part
    @part = Part.find(params.expect(:id))
  end

  def part_params
    params.expect(part: %i[name price_cents in_stock])
  end
end
