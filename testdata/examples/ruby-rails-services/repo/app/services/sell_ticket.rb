# Takes the money for a ticket.
class SellTicket
  def initialize(concert) = @concert = concert

  def call
    Stripe::PaymentIntent.create(amount: 2000, currency: "eur")
  end
end
