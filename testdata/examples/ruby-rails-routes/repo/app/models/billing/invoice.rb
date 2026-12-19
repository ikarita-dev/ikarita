module Billing
  # The bill of one appointment.
  class Invoice < ApplicationRecord
    belongs_to :appointment
  end
end
