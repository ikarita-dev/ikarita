// The position (12f) as text after `#`: its read, its canonical text,
// and the history.

const VIEWS = ['structure', 'change', 'impact'];

// Decodes each `%XX`, never `+` to a space; null for bytes that are not
// UTF-8.
function decodeValue(text) {
  const bytes = text.split(/(%[0-9A-Fa-f]{2})/).flatMap((piece, at) => (at % 2
    ? [parseInt(piece.slice(1), 16)] : [...new TextEncoder().encode(piece)]));
  try {
    return new TextDecoder('utf-8', { fatal: true }).decode(new Uint8Array(bytes));
  } catch (error) {
    return null;
  }
}

// The first item of each key: unknown keys (also `k` of a shared page),
// items with no `=` and repeats are ignored.
function readText(text) {
  const found = {};
  for (const item of text === '' ? [] : text.split('&')) {
    const at = item.indexOf('=');
    const key = item.slice(0, at);
    if (at < 0 || !['view', 'open', 'sel'].includes(key) || key in found) continue;
    const value = decodeValue(item.slice(at + 1));
    found[key] = { value, shown: value === null ? item.slice(at + 1) : value };
  }
  return found;
}

// The keys in the order `view`, `open`, `sel`, each left out at its
// default; `open=` is level 1 when home has an open part.
function canonical(position, homeOpen) {
  const value = (name) => percent(name, /[A-Za-z0-9\-._~:/@]/);
  return [
    position.view !== 'structure' && `view=${position.view}`,
    position.open !== homeOpen && `open=${position.open === null ? '' : value(position.open)}`,
    position.sel !== null && `sel=${value(position.sel)}`,
  ].filter(Boolean).join('&');
}

// The steps of "From a position to what the page shows" (12f). Gives
// the position and the notices.
function resolvePosition(found, map) {
  const notices = [];
  const absent = (item) => `The position names a part that is not on this map: ${item.shown}.`;
  let view = 'structure';
  if (found.view && VIEWS.includes(found.view.value)) view = found.view.value;
  else if (found.view) notices.push(`The position names a view that does not exist: ${found.view.shown}.`);
  let open = map.homeOpen;
  let sel = null;
  const name = found.open ? found.open.value : undefined;
  if (name === '') open = null;
  else if (name !== undefined && map.isRemoved(name)) {
    ({ open } = map.removedPlace(name));
    if (view === 'change') sel = map.removedPlace(name).box;
    else notices.push(`The position names a part that was removed: ${name}. The page shows the place that contained it.`);
  } else if (name !== undefined && !map.isPart(name)) {
    notices.push(`${absent(found.open)} The page shows home.`);
    return { position: { view: 'structure', open: map.homeOpen, sel: null }, notices };
  } else if (name !== undefined && !map.hasLevel(name)) {
    open = map.levelOf(name);
    sel = name;
  } else if (name !== undefined) open = name;
  const chosen = found.sel && (name === undefined || name === '' || (map.isPart(name) && map.hasLevel(name)))
    ? found.sel.value : undefined;
  if (chosen === null || (chosen !== undefined && !map.isPart(chosen) && !map.isRemoved(chosen))) {
    notices.push(absent(found.sel));
  } else if (chosen !== undefined) {
    // An old link: a part of level 1 that is now in a folder shows on the
    // picture of its folder, with no notice (20a, D256).
    if ((name === undefined || map.inFolder(open, chosen)) && !map.onLevel(open, chosen, view)) {
      open = map.isRemoved(chosen) ? map.removedPlace(chosen).open : map.levelOf(chosen);
    }
    if (map.onLevel(open, chosen, view)) sel = chosen;
    else notices.push(`The position names a part that is not in this picture: ${chosen}.`);
  }
  return { position: { view, open, sel }, notices };
}

// The item `k=<key>` of a shared page (12f, "The address and the
// history"): always first after `#`; '' in the other modes.
let addressKey = '';

function keepAddressKey(keyText) {
  addressKey = `k=${keyText}`;
}

// The text after the first `#`, or null with no `#`; without `k=<key>`
// in a shared page.
function addressText() {
  const href = window.location.href;
  if (!href.includes('#')) return null;
  const text = href.slice(href.indexOf('#') + 1);
  if (addressKey === '' || (text !== addressKey && !text.startsWith(`${addressKey}&`))) return text;
  return text.slice(addressKey.length + 1);
}

// The text after `#` of the address of a position: `k=<key>`, then `&`
// when the position is not empty, then its text, in a shared page.
function addressOf(text) {
  if (addressKey === '') return text;
  return text === '' ? addressKey : `${addressKey}&${text}`;
}

// The complete address of the page at a position.
function fullAddress(text) {
  return `${window.location.href.split('#')[0]}#${addressOf(text)}`;
}

// True when the page is in a frame (12b); the `try` keeps it safe.
function inFrame() {
  try {
    return window.self !== window.top;
  } catch (error) {
    return true;
  }
}

// Writes the canonical text in the history (12f). In a frame home has no
// `#`: an empty fragment scrolls the page around the frame (D169).
function writeAddress(text, push) {
  const href = window.location.href;
  const write = (address) => window.history[push ? 'pushState' : 'replaceState'](null, '', address);
  if (addressOf(text) === '' && inFrame()) {
    if (href.includes('#')) write(href.split('#')[0]);
    return;
  }
  if (href.includes('#') && href.slice(href.indexOf('#') + 1) === addressOf(text)) return;
  write(fullAddress(text));
}
