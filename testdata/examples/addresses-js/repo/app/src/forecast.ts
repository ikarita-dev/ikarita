export async function picture(day: string) {
  const url = `https://api.nasa.gov/planetary/apod?date=${day}`;
  return await fetch(url);
}
