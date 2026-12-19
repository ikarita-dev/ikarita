module Accounts
  # Mounts the accounts in a Rails app.
  class Engine < ::Rails::Engine
    isolate_namespace Accounts
  end
end
