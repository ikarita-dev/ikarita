function send(method: string, path: string) {
  return { method, path };
}

export function rename() {
  return send("PATCH", "/api/v1/items");
}
