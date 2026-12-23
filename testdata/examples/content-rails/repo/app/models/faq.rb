# One question with its answer, from the content folder.
class Faq
  SOURCE = Rails.root.join("content", "faq.yml")

  def self.all
    YAML.load_file(SOURCE)
  end
end
