require "aws-sdk-s3"

# Writes the archive of the orders to S3.
class Export
  def call
    Aws::S3::Client.new.put_object(bucket: ENV["EXPORT_BUCKET"], key: "orders")
    Sequel.connect(ENV[archive_key])
    Stripe::Charge.list
  end
end
