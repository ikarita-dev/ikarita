# A plant of the greenhouse, with its last reading.
class Plant < ApplicationRecord
  def self.archive_dead; end

  def record(value); end
end
