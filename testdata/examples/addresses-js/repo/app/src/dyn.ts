export function regional(region: string) {
  return fetch(`https://${region}.api.acme.dev/x`);
}
