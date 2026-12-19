# One visit of a patient at a time with a member of the staff.
class Appointment < ApplicationRecord
  belongs_to :patient
  belongs_to :doctor, class_name: "StaffMember"
  has_one :invoice, class_name: "Billing::Invoice"
end
