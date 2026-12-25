# A person of the staff who signs in and repairs bikes.
class Mechanic < ApplicationRecord
  has_secure_password
  has_many :repairs, dependent: :restrict_with_error

  normalizes :email, with: ->(email) { email.strip.downcase }

  validates :name, presence: true
  validates :email, presence: true, uniqueness: true
end
