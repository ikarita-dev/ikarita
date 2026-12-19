// Sends the reading of a sensor and shows the plant.
export default class ReadingController {
  async send(value) {
    await fetch("/api/readings", { method: "POST", body: JSON.stringify({ value }) });
  }

  async show(id) {
    return fetch(`/plants/${id}`);
  }
}
