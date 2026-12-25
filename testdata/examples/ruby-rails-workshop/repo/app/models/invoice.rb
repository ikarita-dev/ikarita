# What a customer pays for one repair.
class Invoice < ApplicationRecord
  belongs_to :repair

  validates :total_cents, numericality: { only_integer: true, greater_than_or_equal_to: 0 }

  delegate :customer, to: :repair

  def self.for(repair)
    create_with(total_cents: repair.total_cents).find_or_create_by!(repair: repair)
  end

  def paid?
    paid_at.present?
  end
end
