# When and how a patient wants a reminder of an appointment.
class AppointmentReminderPreference < ApplicationRecord
  belongs_to :appointment
end
