# Sends an invoice to the customer.
class InvoiceMailer < ApplicationMailer
  def issued(invoice)
    @invoice = invoice
    mail to: invoice.customer.email, subject: "Invoice #{invoice.id}"
  end
end
