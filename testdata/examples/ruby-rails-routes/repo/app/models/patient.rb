# A person who visits the clinic.
class Patient < ApplicationRecord
  has_many :appointments, dependent: :destroy
  has_many :notes
end
