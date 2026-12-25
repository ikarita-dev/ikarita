// Adds an empty row for one more part to the form of a repair.
import { Controller } from "@hotwired/stimulus"

export default class extends Controller {
  static targets = ["rows", "template"]

  add() {
    const row = this.templateTarget.innerHTML.replaceAll("NEW_ROW", Date.now())
    this.rowsTarget.insertAdjacentHTML("beforeend", row)
  }
}
