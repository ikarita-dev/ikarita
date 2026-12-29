// The DOM helpers (12a): a text of the data is a text node or an
// attribute value; the script never writes HTML.

// What only the page of the local server can do: `server.js` sets it.
let atServer = null;

// The namespace of SVG elements: a name, not an address to load.
const SVG_NAMESPACE = 'http://www.w3.org/2000/svg';

// Appends text, nodes and lists of them; null, undefined and false add
// nothing.
function append(node, content) {
  if (Array.isArray(content)) for (const item of content) append(node, item);
  else if (content !== undefined && content !== null && content !== false) node.append(content);
  return node;
}

function filled(node, attributes, content) {
  for (const [key, value] of Object.entries(attributes || {})) put(node, key, String(value));
  return append(node, content);
}

function element(tag, className, content, attributes) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  return filled(node, attributes, content);
}
// The elements that most of the page is made of.
const [span, div, para, li, ul] = ['span', 'div', 'p', 'li', 'ul'].map((tag) => (...rest) => element(tag, ...rest));
const [strong, coded] = ['strong', 'code'].map((tag) => (content) => element(tag, null, content));

// True when one of the places is the one of the part.
const hasPlace = (places, name) => places?.some((place) => place.part === name);

// A path or a route that breaks only after a `/` (D444).
function breakable(text, after = /(?<=\/)/) {
  return text.split(after).map((piece, at) => [at > 0 && element('wbr'), piece]);
}

// The words that are there, in one line.
const dotted = (words) => words.filter(Boolean).join(' · ');

// Adds an item to the list of its key.
const addTo = (all, key, item) => all.set(key, [...(all.get(key) || []), item]);

const svgNode = (tag, attributes, content) => filled(document.createElementNS(SVG_NAMESPACE, tag), attributes, content);

const pathNode = (cls, d) => svgNode('path', { class: cls, d });
const titleNode = (words) => svgNode('title', null, words);

// The words of a list with nothing in it, and a sign that no screen reader
// says.
const noneHere = (words) => para('none-here', words);
const UNSAID = { 'aria-hidden': 'true' };

function actionButton(className, content, act, attributes) {
  const node = element('button', className, content, { type: 'button', ...attributes });
  on(node, 'click', act);
  return node;
}

// What `make` gives, made the first time that something asks for it: the
// first picture does not wait for work that it does not show (12g).
function once(make) {
  let made;
  return () => (made ??= make());
}

const byId = (id) => document.getElementById(id);

// The first node in `root` of a selector, an attribute, the place of a node
// in the window, and each node of a selector.
const pick = (root, selector) => root.querySelector(selector);
const put = (node, name, value) => node.setAttribute(name, value);
const rectOf = (node) => node.getBoundingClientRect();

// Gives a node a class, or takes it away.
const flag = (node, name, is = true) => node.classList.toggle(name, is);

const nodes = (root, selector) => [...root.querySelectorAll(selector)];

// The work that the first picture leaves for after it (12g), done one time:
// `finish` does it before each action that can need it. First it starts the
// code that no first picture needs, which waits as text in a page of the tool:
// the policy allows no script from a text, but it allows this block to move.
let later = null;
// The later code sets it with its last line.
let isWhole = false;
function finish() {
  const work = later;
  later = null;
  const code = byId('later');
  if (code) {
    code.id = code.type = '';
    document.body.append(code);
    // Nothing may be half dead with no word: the act of the person stops here.
    if (!isWhole) {
      showError('Part of this page did not start. Load it again.');
      throw new Error('later');
    }
  }
  work?.();
}

// What `act` does at an event, after the rest of the first picture.
const on = (node, type, act, options) => node.addEventListener(type, (event) => {
  finish();
  act(event);
}, options);

// A choice that the browser keeps when it can: a private window keeps
// none: `keep` is then false, and the value null.
function keep(key, value) {
  try {
    localStorage.setItem(key, value);
    return true;
  } catch {
    return false;
  }
}

function kept(key) {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}

// `light(true)` for the pointer over or the focus in a node, `light(false)`
// when it goes out.
function onHover(node, light) {
  ['mouseover', 'mouseout', 'focusin', 'focusout'].forEach((type, at) => on(node, type, light(at % 2 === 0)));
}

// `1 part`, `2 parts`; `many` only for words that take more than an `s`.
const plural = (count, one, many = `${one}s`) => count === 1 ? `1 ${one}` : `${count} ${many}`;

// A text with each part between two backticks in the code style, without
// the backticks (12b, "The text of a box of the level").
function withCode(text) {
  const pieces = String(text).split('`');
  if (pieces.length % 2 === 0) return [String(text)];
  return pieces.map((piece, index) => (index % 2 === 1 ? coded(piece) : piece))
    .filter((piece) => piece !== '');
}

// The byte order of two texts: the order of their UTF-8 bytes, which is
// the order of their code points (the order of the stable names, 02c).
function codeOrder(a, b) {
  const [x, y] = [[...a], [...b]];
  const at = x.findIndex((c, i) => c !== y[i]);
  return at === -1 || at >= y.length ? x.length - y.length : x[at].codePointAt(0) - y[at].codePointAt(0);
}
const byLabel = (a, b) => codeOrder(a.label, b.label);
