[ [ "Brake pad", 1_200, 24 ], [ "Chain", 2_900, 10 ], [ "Inner tube", 700, 40 ] ].each do |name, price_cents, in_stock|
  Part.find_or_create_by!(name: name) do |part|
    part.price_cents = price_cents
    part.in_stock = in_stock
  end
end
