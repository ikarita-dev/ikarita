# Writes the receipt of an order to the storage.
class ReceiptJob < ApplicationJob
  def perform(id)
    Aws::S3::Client.new.put_object(bucket: "receipts", key: id.to_s, body: "")
  end
end
