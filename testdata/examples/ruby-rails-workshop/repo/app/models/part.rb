# A part in the stock, with its price.
class Part < ApplicationRecord
  has_many :fitted_parts, dependent: :restrict_with_error

  validates :name, presence: true, uniqueness: true
  validates :price_cents, :in_stock, numericality: { only_integer: true, greater_than_or_equal_to: 0 }
end
