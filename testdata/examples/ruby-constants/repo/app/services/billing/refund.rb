module Billing
  class Refund
    class Error < StandardError; end

    def call
      Order.new
      ::Order.new
      Stripe::Refund.create
      Helper.go
    end
  end
end
