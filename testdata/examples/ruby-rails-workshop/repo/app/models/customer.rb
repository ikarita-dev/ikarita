# A person who brings bikes to the workshop.
class Customer < ApplicationRecord
  has_many :bikes, dependent: :restrict_with_error

  normalizes :email, with: ->(email) { email.strip.downcase }

  validates :name, presence: true
  validates :email, presence: true, uniqueness: true

  scope :search, ->(query) { where("name ILIKE ?", "%#{sanitize_sql_like(query)}%") if query.present? }
end
