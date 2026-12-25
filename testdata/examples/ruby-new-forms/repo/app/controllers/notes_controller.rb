# Gives the notes as JSON.
class NotesController < ActionController::Base
  # Each method has one line and calls with no parentheses.
  def index = render json: Note.all

  def destroy = raise NotImplementedError, "a note stays: #{params[:id]}"
end
