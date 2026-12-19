module Billing
  # Gives the money back through Stripe.
  class Refund
    def initialize(order)
      @order = order
    end

    def call
      Stripe::Refund.create(payment_intent: @order.payment_id)
      Order.where(id: @order.id).update_all(state: "refunded")
    end
  end
end
