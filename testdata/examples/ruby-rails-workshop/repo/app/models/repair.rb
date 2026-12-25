# The work on one bike: the hours, the fitted parts and the day when it is ready.
class Repair < ApplicationRecord
  HOUR_CENTS = 6_000

  belongs_to :bike
  belongs_to :mechanic
  has_many :fitted_parts, dependent: :destroy
  has_many :parts, through: :fitted_parts
  has_one :invoice, dependent: :restrict_with_error

  accepts_nested_attributes_for :fitted_parts, allow_destroy: true, reject_if: :all_blank

  validates :work, :due_on, presence: true
  validates :hours, numericality: { greater_than_or_equal_to: 0 }

  scope :unfinished, -> { where(finished_at: nil) }
  scope :finished, -> { where.not(finished_at: nil) }
  scope :waiting_since, ->(day) { where(finished_at: day.all_day, collected_at: nil) }

  delegate :customer, to: :bike

  def finish!
    transaction do
      fitted_parts.each(&:take_from_stock!)
      update!(finished_at: Time.current)
    end
  end

  def total_cents
    (hours * HOUR_CENTS).to_i + fitted_parts.sum(&:price_cents)
  end
end
