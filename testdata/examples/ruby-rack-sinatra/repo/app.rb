require "sinatra/base"
require "prices"

# The routes of the price list.
class PriceApi < Sinatra::Base
  get "/prices" do
    Prices.all.to_json
  end
end
