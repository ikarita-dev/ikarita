# Tells a customer that the bike is ready, and reminds them to collect it.
class RepairMailer < ApplicationMailer
  def ready(repair)
    @repair = repair
    mail to: repair.customer.email, subject: "Your bike is ready"
  end

  def reminder(repair)
    @repair = repair
    mail to: repair.customer.email, subject: "Your bike waits for you"
  end
end
