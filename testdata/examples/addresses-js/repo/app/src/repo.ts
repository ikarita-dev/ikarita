export function repo(r: string) {
  return fetch(`https://api.github.com/repos/${r}`);
}
