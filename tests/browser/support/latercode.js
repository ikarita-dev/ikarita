// The page before its later work (12g, D1142): the code of the cards, the ways
// and the marks waits for the first picture, or for the first action.

// Keeps the work that waits for the first picture: it comes only when the
// page asks for it itself, or with `window.__rest()`.
function hold() {
  const wait = window.setTimeout;
  window.setTimeout = (act, ms, ...more) => {
    if (ms !== undefined || window.__rest) return wait(act, ms, ...more);
    window.__rest = act;
    return 0;
  };
}

// A tab in the background: the browser gives it no frame before
// `window.__show()`, when the person comes to it.
function background() {
  const frame = window.requestAnimationFrame.bind(window);
  const waiting = [];
  window.requestAnimationFrame = (act) => waiting.push(act);
  window.__show = () => {
    window.requestAnimationFrame = frame;
    waiting.splice(0).forEach((act) => frame(act));
  };
}

// The complete page but its data and the look under the pointer, which the
// browser gives at its own time, and the node with the focus.
const whole = (page) => page.evaluate(() => {
  const copy = document.body.cloneNode(true);
  for (const node of copy.querySelectorAll('script')) node.remove();
  for (const node of copy.querySelectorAll('.lit, .hint, .one-part')) node.classList.remove('lit', 'hint', 'one-part');
  const { tagName, id, className, dataset } = document.activeElement;
  const kinds = String(className.baseVal ?? className).split(' ').filter((name) => !['lit', 'hint'].includes(name));
  return `${copy.innerHTML}\nfocus: ${JSON.stringify([tagName, id, kinds, dataset])}`;
});

module.exports = { hold, background, whole };
