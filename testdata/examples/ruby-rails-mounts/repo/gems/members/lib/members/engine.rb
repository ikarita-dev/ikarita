module Members
  # The pages of the members, for the app that mounts them.
  class Engine < ::Rails::Engine
    isolate_namespace Members
  end
end
