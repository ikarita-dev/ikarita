export async function local() {
  await fetch("http://localhost:8025/api");
  await fetch("http://10.0.0.5/x");
  await fetch("http://mailpit:8025");
}
