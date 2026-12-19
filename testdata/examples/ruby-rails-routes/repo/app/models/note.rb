# A text that a member of the staff writes.
class Note < ApplicationRecord
  belongs_to :notable, polymorphic: true
  belongs_to :patient
end
