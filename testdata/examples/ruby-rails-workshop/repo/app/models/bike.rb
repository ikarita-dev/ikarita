# One bike of a customer, known by its frame number.
class Bike < ApplicationRecord
  belongs_to :customer
  has_many :repairs, dependent: :restrict_with_error

  validates :brand, presence: true
  validates :frame_number, presence: true, uniqueness: true

  def label
    [ brand, model ].compact_blank.join(" ")
  end
end
