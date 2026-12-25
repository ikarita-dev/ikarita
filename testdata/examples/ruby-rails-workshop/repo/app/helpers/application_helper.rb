# Writes amounts of money and dates for the pages.
module ApplicationHelper
  def money(cents)
    number_to_currency(cents / 100.0, unit: "€")
  end

  def day(date)
    date ? l(date.to_date, format: :long) : "not yet"
  end
end
