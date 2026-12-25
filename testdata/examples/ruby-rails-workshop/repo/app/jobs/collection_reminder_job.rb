# Each morning, writes to the customers whose bike has been ready for a week.
class CollectionReminderJob < ApplicationJob
  queue_as :default

  def perform
    Repair.waiting_since(1.week.ago).find_each do |repair|
      RepairMailer.reminder(repair).deliver_later
    end
  end
end
