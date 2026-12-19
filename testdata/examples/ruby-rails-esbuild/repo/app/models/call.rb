# One phone call with a customer.
class Call < ApplicationRecord
  def dial(number) = Twilio::REST::Client.new.calls.create(to: number)
end
