# Shows the questions and their answers.
class FaqsController < ApplicationController
  def index
    @faqs = Faq.all
  end
end
