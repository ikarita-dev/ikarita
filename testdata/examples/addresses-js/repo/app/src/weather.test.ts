import { test } from "vitest";

test("weather", async () => {
  await fetch("https://api.other-weather.dev");
});
