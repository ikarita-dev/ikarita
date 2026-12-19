// Writes a short summary of a call.
import { Controller } from "@hotwired/stimulus";
import { anthropic } from "@ai-sdk/anthropic";

export default class extends Controller {
  model() {
    return anthropic("claude-model");
  }
}
