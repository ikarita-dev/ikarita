require "test_helper"

class RepairTest < ActiveSupport::TestCase
  test "the total has the hours and the parts" do
    part = Part.new(name: "Chain", price_cents: 2_900, in_stock: 3)
    repair = Repair.new(hours: 0.5)
    repair.fitted_parts.build(part: part, quantity: 2)

    assert_equal 3_000 + 5_800, repair.total_cents
  end
end
