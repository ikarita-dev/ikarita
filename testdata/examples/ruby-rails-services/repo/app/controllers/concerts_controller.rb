# The concerts: the list, one concert, and a new ticket.
class ConcertsController < ApplicationController
  def index
    @concerts = Concert.all
  end

  def show
    @concert = Concert.find(params[:id])
  end

  def create
    SellTicket.new(Concert.find(params[:concert_id])).call
    redirect_to root_path
  end
end
