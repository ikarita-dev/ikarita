# A doctor or a nurse of the clinic.
class StaffMember < ApplicationRecord
  has_many :appointments, foreign_key: :doctor_id
end
