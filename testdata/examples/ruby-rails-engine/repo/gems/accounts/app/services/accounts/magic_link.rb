module Accounts
  # Sends a link that signs a person in.
  class MagicLink
    def initialize(email)
      @email = email
    end
  end
end
