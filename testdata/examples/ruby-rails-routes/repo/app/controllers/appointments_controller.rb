# Books and confirms the appointments of a patient.
class AppointmentsController < ApplicationController
  def index; end

  def show; end

  def create
    AppointmentMailer.reminder(Appointment.new).deliver_later
  end

  def confirm; end

  def calendar; end
end
