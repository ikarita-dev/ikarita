# Makes the invoice of a repair and takes its payment.
class InvoicesController < ApplicationController
  before_action :set_invoice, only: %i[show pay paid]

  def index
    @invoices = Invoice.includes(repair: { bike: :customer }).order(created_at: :desc)
  end

  def show
  end

  def create
    repair = Repair.finished.find(params.expect(:repair_id))
    invoice = Invoice.for(repair)
    InvoiceMailer.issued(invoice).deliver_later
    redirect_to invoice, notice: "The invoice is sent."
  end

  def pay
    checkout = TakePayment.new(@invoice).start(
      success_url: paid_invoice_url(@invoice),
      cancel_url: invoice_url(@invoice)
    )
    redirect_to checkout.url, allow_other_host: true, status: :see_other
  end

  def paid
    TakePayment.new(@invoice).confirm
    redirect_to @invoice
  end

  private

  def set_invoice
    @invoice = Invoice.find(params.expect(:id))
  end
end
