// Calls a customer from the browser.
import { Controller } from "@hotwired/stimulus";
import { Device } from "@twilio/voice-sdk";

export default class extends Controller {
  call() {
    return new Device("token");
  }
}
