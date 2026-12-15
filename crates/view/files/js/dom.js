// The DOM helpers (12a, "What the page is"). Each text of the data enters
// the page as a text node or as the value of an attribute; the script
// never writes HTML, and it sets a size only through the CSSOM.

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

// An HTML element with its class and its content.
function element(tag, className, content) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  append(node, content);
  return node;
}

// An SVG element with its attributes and its content.
function svgElement(tag, attributes, content) {
  const node = document.createElementNS(SVG_NAMESPACE, tag);
  for (const [key, value] of Object.entries(attributes || {})) {
    node.setAttribute(key, String(value));
  }
  append(node, content);
  return node;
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
