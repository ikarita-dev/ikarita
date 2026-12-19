# Shows an order and refunds it.
class OrdersController < ApplicationController
  def show
    @order = Order.find(params[:id])
  end

  def refund
    Billing::Refund.new(Order.find(params[:id])).call
    ReceiptJob.perform_later(params[:id])
  end
end
