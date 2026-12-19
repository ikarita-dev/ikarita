# frozen_string_literal: true

# One purchase of a customer: its lines, its total and its state.
class Order < ApplicationRecord
  include Priceable

  belongs_to :customer

  def tax
    TaxTable.rate_for(country) * total
  end
end
