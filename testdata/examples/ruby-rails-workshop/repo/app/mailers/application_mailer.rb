# The sender and the layout of each e-mail.
class ApplicationMailer < ActionMailer::Base
  helper ApplicationHelper
  default from: "workshop@example.com"
  layout "mailer"
end
