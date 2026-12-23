# The questions, from the content of all Apps.
class Faq
  def self.all
    YAML.load_file(File.join(__dir__, "../../../../content/faq.yml"))
  end
end
