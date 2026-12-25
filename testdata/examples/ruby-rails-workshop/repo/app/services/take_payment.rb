# Takes the payment of an invoice on a page of Stripe, and marks the invoice as paid.
class TakePayment
  def initialize(invoice)
    @invoice = invoice
  end

  def start(success_url:, cancel_url:)
    checkout = Stripe::Checkout::Session.create(
      mode: "payment",
      customer_email: @invoice.customer.email,
      line_items: [ line_item ],
      success_url: success_url,
      cancel_url: cancel_url
    )
    @invoice.update!(checkout_id: checkout.id)
    checkout
  end

  def confirm
    checkout = Stripe::Checkout::Session.retrieve(@invoice.checkout_id)
    @invoice.update!(paid_at: Time.current) if checkout.payment_status == "paid"
  end

  private

  def line_item
    {
      quantity: 1,
      price_data: {
        currency: "eur",
        unit_amount: @invoice.total_cents,
        product_data: { name: "Repair #{@invoice.repair_id}" }
      }
    }
  end
end
