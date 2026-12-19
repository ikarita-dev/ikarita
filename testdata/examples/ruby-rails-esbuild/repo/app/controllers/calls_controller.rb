# Starts and lists the calls.
class CallsController < ApplicationController
  def index = Call.all
end
