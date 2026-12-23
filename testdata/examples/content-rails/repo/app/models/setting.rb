# The settings of the app: a file of the configuration, no content.
class Setting
  def self.all
    YAML.load_file(Rails.root.join("config", "settings.yml"))
  end
end
