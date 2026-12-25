# The base of each job that runs outside a request.
class ApplicationJob < ActiveJob::Base
  discard_on ActiveJob::DeserializationError
end
