# Follows a repair from the counter to the day when the bike is ready.
class RepairsController < ApplicationController
  before_action :set_repair, only: %i[show edit update finish collect]

  def index
    @repairs = Repair.unfinished.includes(:mechanic, bike: :customer).order(:due_on)
  end

  def show
  end

  def new
    @repair = Repair.new(bike_id: params[:bike_id], mechanic: current_mechanic)
  end

  def edit
  end

  def create
    @repair = Repair.new(repair_params)

    if @repair.save
      redirect_to @repair, notice: "The repair is planned."
    else
      render :new, status: :unprocessable_entity
    end
  end

  def update
    if @repair.update(repair_params)
      redirect_to @repair, notice: "The repair is changed."
    else
      render :edit, status: :unprocessable_entity
    end
  end

  def finish
    @repair.finish!
    RepairMailer.ready(@repair).deliver_later
    redirect_to @repair, notice: "The customer gets an e-mail."
  end

  def collect
    @repair.update!(collected_at: Time.current)
    redirect_to @repair, notice: "The customer has the bike."
  end

  private

  def set_repair
    @repair = Repair.find(params.expect(:id))
  end

  def repair_params
    params.expect(
      repair: [ :bike_id, :mechanic_id, :work, :hours, :due_on,
                fitted_parts_attributes: [ %i[id part_id quantity _destroy] ] ]
    )
  end
end
