# A concert of the choir, with its poster.
class Concert < ApplicationRecord
  has_one_attached :poster
end
