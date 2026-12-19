// The DOM helpers (12a): a text of the data is a text node or an
// attribute value; the script never writes HTML.

// The namespace of SVG elements: a name, not an address to load.
const SVG_NAMESPACE = 'http://www.w3.org/2000/svg';

// Appends text, nodes and lists of them; null, undefined and false add
// nothing.
function append(node, content) {
  if (content === undefined || content === null || content === false) return;
  if (Array.isArray(content)) {
    for (const item of content) append(node, item);
    return;
  }
  if (typeof content === 'string' || typeof content === 'number') {
    node.appendChild(document.createTextNode(String(content)));
    return;
  }
  node.appendChild(content);
}

// A node with its attributes and its content.
function filled(node, attributes, content) {
  for (const [key, value] of Object.entries(attributes || {})) node.setAttribute(key, String(value));
  append(node, content);
  return node;
}

function element(tag, className, content, attributes) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  return filled(node, attributes, content);
}

function svgElement(tag, attributes, content) {
  return filled(document.createElementNS(SVG_NAMESPACE, tag), attributes, content);
}

// A button that runs `act` on a click.
function actionButton(className, content, act, attributes) {
  const node = element('button', className, content, { type: 'button', ...attributes });
  node.addEventListener('click', act);
  return node;
}

const byId = (id) => document.getElementById(id);

// A choice that the browser keeps when it can: a private window keeps
// none, and its value is then null.
function keep(key, value) {
  try {
    localStorage.setItem(key, value);
  } catch (error) {
    // Not kept.
  }
}

function kept(key) {
  try {
    return localStorage.getItem(key);
  } catch (error) {
    return null;
  }
}

// `light(true)` for the pointer over or the focus in a node, `light(false)`
// when it goes out.
function onHover(node, light) {
  for (const [type, on] of [['mouseover', true], ['mouseout', false], ['focusin', true], ['focusout', false]]) {
    node.addEventListener(type, light(on));
  }
}

// `1 part`, `2 parts`.
function plural(count, one, many) {
  return count === 1 ? `1 ${one}` : `${count} ${many}`;
}

// A text with each part between two backticks in the code style, without
// the backticks (12b, "The text of a box of the level").
function withCode(text) {
  const pieces = String(text).split('`');
  if (pieces.length % 2 === 0) return [String(text)];
  return pieces.map((piece, index) => (index % 2 === 1 ? element('code', null, piece) : piece))
    .filter((piece) => piece !== '');
}

// The byte order of two texts: the order of their UTF-8 bytes, which is
// the order of their code points (the order of the stable names, 02c).
function codeOrder(a, b) {
  const x = Array.from(a, (c) => c.codePointAt(0));
  const y = Array.from(b, (c) => c.codePointAt(0));
  for (let i = 0; i < x.length && i < y.length; i += 1) {
    if (x[i] !== y[i]) return x[i] - y[i];
  }
  return x.length - y.length;
}
