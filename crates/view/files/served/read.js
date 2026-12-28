// The text of a file over the map (34a). The server reads the file at the
// click and sends its text, or a Markdown file as a tree of nodes. Each
// file can be hostile: this script makes elements of a fixed list and text
// nodes, never HTML, and it loads nothing. Only the local server sends this
// file; the page calls its one function with its own helper.

// The nodes that are the element of the same name, with no value.
const PLAIN = new Set(['p', 'h1', 'h2', 'h3', 'h4', 'h5', 'h6', 'blockquote', 'ul', 'li', 'em', 'strong', 'del', 'code', 'br', 'hr', 'thead', 'tr', 'sup']);
const OUTSIDE = /^(https?:\/\/|mailto:)/i;

function makeReader({ element, world, paths, put, codeHref }) {
  const main = document.getElementById('main');
  const stage = document.getElementById('stage');
  const key = document.querySelector('meta[name="{{NAME}}-key"]').content;
  const title = element('h2', 'read-title', null, { id: 'read-title' });
  const body = element('div', 'read-body', null, { tabindex: 0, 'aria-labelledby': 'read-title', role: 'group' });
  const button = (words, act) => {
    const node = element('button', 'tool', words, { type: 'button' });
    node.addEventListener('click', act);
    return node;
  };
  const back = button('Back', () => window.history.back());
  // The same file on GitHub, at the commit of the map.
  const github = element('a', 'read-github', 'On GitHub', { target: '_blank', rel: 'noopener noreferrer' });
  const reader = element('section', 'read', [
    element('div', 'read-head', [title, github, back, button('Close', () => close())]), body], { 'aria-labelledby': 'read-title' });
  reader.hidden = true;
  main.append(reader);

  // The file that shows, the control that opened it, and the headings by
  // their name.
  let shown = null;
  let opener = null;
  let names = new Map();
  // Only the answer to the last click counts.
  let last = 0;
  // Each text has an entry of the history, `{ read: <how many texts from the
  // map>, file, top }`, so Back of the browser goes to the text before, then
  // to the map.
  const entry = () => window.history.state || {};
  let leaving = false;
  if (entry().read) window.history.replaceState(null, '');

  // The one mark of the list. The list draws its rows again when a folder
  // opens.
  const mark = () => {
    const name = shown === null ? undefined : paths.get(shown);
    for (const row of main.querySelectorAll('.tree .row')) row.classList.toggle('shown', row.dataset.key === name);
  };
  const rows = new MutationObserver(mark);

  // `above` is the room over it: a line of code shows the lines before it.
  const scrollTo = (node, above = 16) => {
    body.scrollTop += node.getBoundingClientRect().top - body.getBoundingClientRect().top - above;
  };
  function goTo(name) {
    const node = names.get(name) || names.get(name.toLowerCase());
    if (!node) return;
    scrollTo(node);
    node.focus({ preventScroll: true });
  }

  function link(words, { out, file, at, lost }) {
    if (out && OUTSIDE.test(out)) return element('a', 'read-link', words, { href: out, title: out, target: '_blank', rel: 'noopener noreferrer' });
    if (!file && !at) return element('span', 'read-lost', words, { title: `This link goes to no file of the map: ${lost}` });
    const node = element('a', 'read-link', words, { href: '#', title: file || `#${at}` });
    node.addEventListener('click', (event) => {
      event.preventDefault();
      if (file && file !== shown) load(file, at);
      else if (at) goTo(at);
      else body.scrollTop = 0;
    });
    return node;
  }
  // A wide part scrolls in its own box, also with the keys.
  const wide = (className, words, content) => element('div', className, content, { tabindex: 0, role: 'group', 'aria-label': words });

  function draw(node) {
    if (typeof node === 'string') return node;
    const [name, ...rest] = node;
    const values = rest[0] && typeof rest[0] === 'object' && !Array.isArray(rest[0]) ? rest.shift() : {};
    const inner = rest.map(draw);
    if (PLAIN.has(name)) {
      const made = element(name, null, inner);
      if (values.name && !names.has(values.name)) {
        made.tabIndex = -1;
        names.set(values.name, made);
      }
      return made;
    }
    if (name === 'a') return link(inner, values);
    if (name === 'ol') return element('ol', null, inner, { start: values.start });
    if (name === 'pre') return wide('read-block', 'Code', element('pre', null, inner));
    if (name === 'table') return wide('read-table', 'Table', element('table', null, inner));
    if (name === 'th' || name === 'td') return element(name, values.align || null, inner);
    if (name === 'task') return element('input', null, null, { type: 'checkbox', disabled: '', 'aria-label': values.done ? 'Done' : 'Not done', ...(values.done && { checked: '' }) });
    if (name === 'img') return element('span', 'read-image', ['Image: ', inner, element('span', 'read-address', ` (${values.address.length > 60 ? `${values.address.slice(0, 60)}…` : values.address})`, { title: values.address })]);
    if (name === 'front') return element('details', 'read-front', [element('summary', null, ['Front matter', values.title && ` · ${values.title}`]), element('pre', null, inner)]);
    if (name === 'note') return element('div', 'read-note', inner);
    return inner;
  }

  // The numbers are one text next to the text, so a long file stays fast.
  // The chosen line has a mark over the full width, and the text says it to a
  // screen reader when it gets the focus.
  function lines(text, chosen) {
    const all = text.replace(/\n$/, '').split('\n');
    const count = all.length;
    const numbers = (from, to) => Array.from({ length: Math.max(0, to - from + 1) }, (_, i) => `${from + i}\n`).join('');
    const line = chosen > 0 && chosen <= count ? element('b', null, `${chosen}\n`) : null;
    const side = element('pre', 'read-numbers', line ? [numbers(1, chosen - 1), line, numbers(chosen + 1, count)] : numbers(1, count), { 'aria-hidden': 'true' });
    const from = line && all.slice(0, chosen - 1).join('\n').length + (chosen > 1);
    const own = line && `${all[chosen - 1]}\n`;
    if (line) {
      body.removeAttribute('aria-labelledby');
      put(body, 'aria-label', `${title.textContent}, line ${chosen}: ${own.trim() || 'empty'}`);
    }
    return [element('div', 'read-lines', [side, element('pre', 'read-text', line ? [text.slice(0, from), element('mark', null, own), text.slice(from + own.length)] : text)]), line];
  }

  // `top` is the place in a text of the history, which has its entry.
  function show(found, at, top) {
    if (top === undefined) {
      const { read = 0 } = entry();
      if (read) window.history.replaceState({ ...entry(), top: body.scrollTop }, '');
      window.history.pushState({ read: read + 1, file: found.file }, '');
    }
    const chosen = Number(/^L(\d+)/.exec(at || '')?.[1]) || null;
    // A file that is in no commit has no address.
    const href = world.nodes.get(paths.get(found.file))?.sign !== '?' && codeHref(world.links, { path: found.file, line: chosen });
    github.hidden = !href;
    if (href) {
      put(github, 'href', href);
      github.title = `The file at commit ${href.split('/')[6].slice(0, 7)}, in a new tab`;
    }
    title.textContent = found.file;
    body.removeAttribute('aria-label');
    put(body, 'aria-labelledby', 'read-title');
    names = new Map();
    let line = null;
    let content;
    if (found.message) content = element('p', 'read-say', found.message);
    else if (found.tree) content = element('article', 'read-document', found.tree.map(draw));
    else if (found.text === '') content = element('p', 'read-say', 'This file is empty.');
    else [content, line] = lines(found.text, chosen);
    body.replaceChildren(...[found.note && element('p', 'read-say', found.note), content].filter(Boolean));
    body.classList.toggle('code', Boolean(found.text));
    shown = found.file;
    back.hidden = entry().read < 2;
    if (reader.hidden) {
      reader.hidden = false;
      main.classList.add('reading');
      stage.inert = true;
    }
    mark();
    rows.observe(main.querySelector('.tree'), { childList: true });
    body.scrollTop = top || 0;
    body.scrollLeft = 0;
    body.focus({ preventScroll: true });
    if (line) scrollTo(line, 90);
    else if (at) goTo(at);
  }

  // Asks for the text of now.
  async function load(file, at, top) {
    last += 1;
    const mine = last;
    let found;
    try {
      const answer = await fetch('/read', { method: 'POST', credentials: 'omit', cache: 'no-store', headers: { 'Content-Type': 'application/json', 'X-{{NAME}}-Key': key }, body: JSON.stringify({ file }) });
      if (answer.status === 403) found = { message: 'This page is from an older map. Run {{NAME}} open again to read a file.' };
      else {
        found = await answer.json();
        if (!answer.ok) found = { message: found.error.message };
      }
    } catch (error) {
      found = { message: 'The map server stopped. Run {{NAME}} open again to read a file.' };
    }
    // Back from the text before is not complete yet: its entry goes first.
    if (leaving) await new Promise((next) => { window.addEventListener('popstate', next, { once: true }); });
    if (mine === last) show({ file, ...found }, at, top);
  }

  // Closes the text; the focus goes back to the control that opened it.
  function close(focus = true) {
    last += 1;
    if (reader.hidden) return;
    reader.hidden = true;
    main.classList.remove('reading');
    stage.inert = false;
    body.replaceChildren();
    shown = null;
    rows.disconnect();
    mark();
    // The entries of the texts go, but not the one that is now a position of
    // the map.
    queueMicrotask(() => {
      const { read } = entry();
      if (!read) return;
      leaving = true;
      window.history.go(-read);
    });
    const place = opener && opener.isConnected ? opener : document.querySelector('.tree .row[tabindex="0"]');
    if (focus && place) place.focus({ preventScroll: true });
  }
  window.addEventListener('popstate', () => {
    if (leaving) {
      leaving = false;
      return;
    }
    const { read, file, top } = entry();
    // After the map took its own position of the entry.
    if (read) setTimeout(() => load(file, null, top || 0));
    else close();
  });
  // Before the Escape of the map, which would close the card (12f).
  document.addEventListener('keydown', (event) => {
    if (event.key !== 'Escape' || reader.hidden) return;
    event.preventDefault();
    close();
  }, true);

  // `read(file, line)` from a row, or from a card with its click; `read(null)`
  // when the map goes to another position.
  return (file, line, event) => {
    if (file === null) return close(false);
    const from = event?.currentTarget;
    // The browser opens the link to GitHub in a new tab.
    if (from?.href && (event.metaKey || event.ctrlKey || event.shiftKey)) return undefined;
    event?.preventDefault();
    // Safari gives no focus to a button or a link at a click.
    const active = from || document.activeElement;
    opener = active === document.body ? null : active;
    return load(file, line ? `L${line}` : null);
  };
}

globalThis.{{NAME}}Reader = makeReader;
