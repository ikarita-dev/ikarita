# Sends the receipt of an order.
class ReceiptJob
  include Sidekiq::Job

  def perform(id) = ENV.fetch("RECEIPT_FROM")
end
