module Billing
  class Caller
    def call
      raise Billing::Refund::Error
    end
  end
end
