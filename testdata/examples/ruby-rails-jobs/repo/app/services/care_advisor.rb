# Asks an AI model how to care for a plant.
class CareAdvisor
  API_URL = "https://api.openai.com/v1/responses".freeze

  def advise(plant)
    request = Net::HTTP::Post.new(URI(API_URL))
    request.body = { input: plant.to_s }.to_json
    request
  end
end
