// The rule of the first picture with a slower CPU (12g, "The size and the
// speed"): what the times of the loads say about the page. It loads no
// page, so `specs/speed-rule.spec.js` proves it with fixed numbers.

const { expect } = require('@playwright/test');
const { LIMIT } = require('./speed');

// The time of the reference page on the normal machine, in ms: a slow
// runner of GitHub with the CPU 4 times slower. The page took 227, 249 and
// 287 ms there in December 2026, and the reference page takes about 3 %
// more than that page (D712).
const REFERENCE = 260;

// How often the test measures when its own control fails (D1169). The control
// works 40 % longer, and at least half of it must show.
const TRIES = 3;
const SHOWN = 1.2;

// Another process, or a wait for a frame, only makes a load longer. So the
// fastest third of the loads shows the work of a page, and the others show
// what else the machine did (D1169). The limit of this rule: a page that is
// slow only in some of its loads does not show in it. The log has the median
// and each load, so a person can see that.
const quiet = (times) => {
  const fastest = [...times].sort((a, b) => a - b).slice(0, Math.ceil(times.length / 3));
  return fastest.reduce((sum, time) => sum + time, 0) / fastest.length;
};

// The page and the slower page as the normal machine shows them: the
// reference page takes `REFERENCE` ms there. The three load in turn, so a
// slow machine changes them all.
const onNormalMachine = ({ reference, page, slow }) => ({
  real: (quiet(page) / quiet(reference)) * REFERENCE,
  slow: (quiet(slow) / quiet(reference)) * REFERENCE,
});

// A page that is too slow is red at once, with no second try (D1143). The
// control is the same page with 40 % more work, and it must be over the
// limit. When it is not, the measurement cannot find a slower page, so it says
// nothing about this one either: only then the test measures again.
async function judge(measure, log = console.log) {
  for (let tried = 1; tried <= TRIES; tried += 1) {
    const { real, slow } = await measure();
    log(`first picture on the normal machine: ${real.toFixed(0)} ms; 40 % slower: ${slow.toFixed(0)} ms`);
    expect(real, 'the first picture on the normal machine, in ms').toBeLessThan(LIMIT);
    if (slow > LIMIT && slow > real * SHOWN) return;
    log(`this measurement is not valid: 40 % more work shows as ${((slow / real - 1) * 100).toFixed(0)} %, ${slow.toFixed(0)} ms (try ${tried} of ${TRIES})`);
  }
  throw new Error(`no valid measurement in ${TRIES} tries: a page with 40 % more work must be over ${LIMIT} ms`);
}

module.exports = { TRIES, quiet, onNormalMachine, judge };
