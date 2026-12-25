# The number of one part that a repair uses.
class FittedPart < ApplicationRecord
  belongs_to :repair
  belongs_to :part

  validates :quantity, numericality: { only_integer: true, greater_than: 0 }

  def price_cents
    part.price_cents * quantity
  end

  def take_from_stock!
    part.with_lock { part.update!(in_stock: part.in_stock - quantity) }
  end
end
