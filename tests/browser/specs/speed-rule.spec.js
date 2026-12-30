// The rule of the speed test (12g, "The size and the speed"; D1169), with fixed
// numbers and no page load: a page that is too slow is red at once, and
// only a measurement that is not valid runs again.

const { test, expect } = require('../support/test');
const { quiet, onNormalMachine, judge } = require('../support/speed-rule');

test.skip(({ browserName }) => browserName !== 'chromium', 'The rule is the same in each browser: one run is enough.');

// `judge` with one result after the other: how often it measured, what it
// logged and its error.
async function judged(...results) {
  const [log, left] = [[], [...results]];
  const error = await judge(async () => left.shift(), (line) => log.push(line)).then(() => null, (thrown) => thrown);
  return { measured: results.length - left.length, invalid: log.filter((line) => line.includes('not valid')), error };
}

const GOOD = { real: 252, slow: 350 };
const INVALID = { real: 265, slow: 286 };

test('a good page with a control over the limit is green at the first try', async () => {
  expect(await judged(GOOD, GOOD, GOOD)).toEqual({ measured: 1, invalid: [], error: null });
});

test('a page that is too slow is red at the first try', async () => {
  for (const slow of [420, 301]) {
    const { measured, error } = await judged({ real: 300, slow }, GOOD, GOOD);
    expect(measured).toBe(1);
    expect(error.message).toContain('the first picture on the normal machine');
  }
});

test('a control that always fails is red after 3 tries, and the log says each one', async () => {
  const { measured, invalid, error } = await judged(INVALID, INVALID, INVALID, GOOD);
  expect(measured).toBe(3);
  expect(invalid).toHaveLength(3);
  expect(invalid[0]).toContain('40 % more work shows as 8 %, 286 ms (try 1 of 3)');
  expect(error.message).toContain('no valid measurement in 3 tries');
});

test('a control that fails one time runs again, and a slow page is red then too', async () => {
  expect(await judged(INVALID, GOOD, GOOD)).toMatchObject({ measured: 2, error: null });
  const { measured, error } = await judged(INVALID, { real: 310, slow: 430 }, GOOD);
  expect(measured).toBe(2);
  expect(error.message).toContain('the first picture on the normal machine');
});

test('a control over the limit that shows less than half of its work is not valid', async () => {
  expect(await judged({ real: 290, slow: 310 }, GOOD)).toMatchObject({ measured: 2, error: null });
});

test('disturbed loads do not move the result, and a page that is always slower does', () => {
  const reference = [200, 200, 200, 200, 200, 200, 200, 200, 200];
  const page = reference.map((time) => time * 0.97);
  const slow = page.map((time) => time * 1.4);
  const disturbed = (times) => times.map((time, run) => (run % 3 === 0 ? time : time * 1.5));
  const calm = onNormalMachine({ reference, page, slow });
  expect(calm.real).toBeCloseTo(252.2);
  expect(calm.slow).toBeCloseTo(353.1, 0);
  expect(onNormalMachine({ reference, page: disturbed(page), slow }).real).toBeCloseTo(calm.real);
  expect(onNormalMachine({ reference: disturbed(reference), page, slow }).real).toBeCloseTo(calm.real);
  expect(onNormalMachine({ reference, page: page.map((time) => time * 1.2), slow }).real).toBeGreaterThan(300);
  expect(quiet([9, 1, 2, 8, 3, 7])).toBe(1.5);
});
