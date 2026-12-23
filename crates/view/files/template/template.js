// The template view (23a; D347 to D360, D391): one section left of the
// card, the live preview in the card, the button and the chip of the
// bar, and Save. Only the local server sends this file, next to the
// page; no delivery of the page holds it (D336). It registers one
// function, which the page calls with its own helpers.

const TPL_NAMES = { file: 'Description file', doc: 'Doc comment', plain: 'Plain comment', custom: 'Custom' };
const TPL_FORMS = { file: 'docs/{{NAME}}/descriptions/…', doc: '/** @file … */', plain: '// …', custom: 'your header' };
const TPL_NONE = 'What this file does, in one sentence.';
const TPL_PLACE = '{description}';
const TPL_JS = /\.([cm]?[jt]sx?|vue|svelte|astro)$/;

// The words in lines of at most 40 characters: the first line starts
// with `first`, each next line with `next`.
function tplWrap(text, first, next) {
  const out = [first];
  let empty = true;
  for (const word of text.split(' ')) {
    if (!empty && out[out.length - 1].length + word.length > 40) {
      out.push(next);
      empty = true;
    }
    out[out.length - 1] += (empty ? '' : ' ') + word;
    empty = false;
  }
  return out;
}

// The language of a part, by the file of its code: its comment form.
function tplLanguage(part) {
  const path = part.code.path;
  return /\.rs$/.test(path) ? 'rust' : /\.go$/.test(path) ? 'go' : /\.rb$/.test(path) ? 'ruby' : 'js';
}

// The comment that the template adds at the top of the file of a part,
// with the text of the description. Rust and Go keep their own form with
// each template (D352), and Ruby a # block above the class (D405).
function tplComment(pick, part, text, custom) {
  const language = tplLanguage(part);
  if (language === 'rust') return tplWrap(text, '//! ', '//! ');
  if (language === 'ruby') return tplWrap(text, '# ', '# ');
  if (language === 'go') return tplWrap(`Package ${part.label} ${text}`, '// ', '// ');
  if (pick === 'doc') return ['/**', ...tplWrap(`@file ${text}`, ' * ', ' * '), ' */'];
  if (pick === 'plain') return tplWrap(text, '// ', '// ');
  return custom.trim().split('\n').flatMap((line) => {
    const at = line.indexOf(TPL_PLACE);
    if (at < 0) return [line];
    const lines = tplWrap(text, line.slice(0, at), /^\s*(\*|\/\/)?\s?/.exec(line)[0]);
    lines[lines.length - 1] += line.slice(at + TPL_PLACE.length);
    return lines;
  });
}

// The first rule of a custom template that the text breaks, or null: the
// rules and the words of the tool (23a, "Custom"; D353, D393).
function tplRule(text) {
  if (text.split(TPL_PLACE).length !== 2) return 'Write {description} exactly one time.';
  const trimmed = text.trim();
  const lines = trimmed.split('\n');
  const block = /^\/\*[\s\S]*\*\/$/.test(trimmed) && trimmed.length >= 4 && !trimmed.slice(2, -2).includes('*/');
  if (!block && !lines.every((line) => line.trim().startsWith('//'))) {
    return 'Write a comment: start with /* and end with */, or start each line with //.';
  }
  if (lines.length > 12 || new TextEncoder().encode(trimmed).length > 600) return 'Use at most 12 lines and 600 bytes.';
  const before = lines.slice(0, lines.findIndex((line) => line.includes(TPL_PLACE)));
  if (before.some((line) => /^\s*(\/\*+|\*|\/\/)?\s*@/.test(line))) return 'Put {description} before each line that starts with @.';
  return null;
}

// The view. `tools` holds the helpers of the page; `go(name)` shows a
// part with its card; `refresh()` draws the bar and the card again.
function makeTemplates(tools, data, stage, go, refresh) {
  const { element, levelText } = tools;
  const key = document.querySelector('meta[name="{{NAME}}-key"]').content;
  const words = data.descriptions;
  const state = { open: false, pick: words.template, note: null, custom: words.custom || '/**\n * {description}\n */' };
  const parts = data.now.parts;
  const hasJs = parts.some((part) => TPL_JS.test(part.code.path));
  const languages = [...new Set(parts.map(tplLanguage))].filter((language) => language !== 'js');
  const forms = hasJs ? TPL_FORMS : { file: TPL_FORMS.file, doc: languages.map((language) => ({ go: '// Package <name> …', ruby: '# …' }[language] || '//! …')).join(' · ') };
  const tops = new Map();
  const ask = (path, init) => fetch(path, { ...init, credentials: 'omit', cache: 'no-store', headers: { 'X-{{NAME}}-Key': key, ...(init || {}).headers } });

  const edit = globalThis.{{NAME}}Editor(tools, data, ask, refresh);
  const field = element('textarea', 'tpl-field', null, { rows: 5, spellcheck: 'false', 'aria-label': 'The custom template' });
  field.value = state.custom;
  const rule = element('p', 'tpl-rule');
  const radios = Object.keys(forms).map((name) => element('input', null, null, { type: 'radio', name: 'tpl', value: name }));
  const rows = radios.map((radio) => element('label', 'tpl-row', [radio, element('b', null, TPL_NAMES[radio.value]),
    element('code', null, forms[radio.value]), radio.value === 'custom' ? [field, rule] : null]));
  const save = element('button', 'card-button primary tpl-save', 'Save', { type: 'button' });
  const note = element('p', 'tpl-note', null, { role: 'status' });
  const close = element('button', 'tool tpl-close', '×', { type: 'button', title: 'Close', 'aria-label': 'Close' });
  const section = element('section', 'tpl', [close, element('h2', null, 'Choose where descriptions go'),
    element('p', 'tpl-say', 'Agents will write the description of each part they change here.'), rows, save, note],
  { 'aria-label': 'Where descriptions go' });
  section.hidden = true;
  stage.prepend(section);

  // True when the pick is the saved template, with the same text.
  const saved = () => state.pick === words.template && (state.pick !== 'custom' || state.custom === words.custom);

  // The section after each change of the state.
  function show() {
    const broken = state.pick === 'custom' ? tplRule(state.custom) : null;
    for (const radio of radios) radio.checked = radio.value === state.pick;
    field.hidden = state.pick !== 'custom';
    rule.textContent = broken || '';
    rule.hidden = field.hidden || !broken;
    const same = saved();
    save.disabled = !state.pick || same || Boolean(broken);
    save.hidden = Boolean(state.note) && !state.failed;
    note.replaceChildren(...(state.note || []));
    note.classList.toggle('failed', Boolean(state.failed));
    note.hidden = !state.note;
    section.hidden = !state.open;
    stage.classList.toggle('templating', state.open);
    refresh();
  }
  const change = () => {
    state.note = null;
    state.failed = false;
    show();
  };
  radios.forEach((radio) => radio.addEventListener('change', () => {
    state.pick = radio.value;
    change();
  }));
  field.addEventListener('input', () => {
    state.custom = field.value;
    change();
  });
  close.addEventListener('click', () => {
    state.open = false;
    change();
  });

  // Save: the server writes `<name>.toml` (23b). The answer of a bad
  // text names the rule; no answer means that the server stopped.
  save.addEventListener('click', async () => {
    save.disabled = true;
    const custom = state.pick === 'custom' ? state.custom : null;
    const file = element('code', null, '{{NAME}}.toml');
    try {
      const answer = await ask('/template', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ template: state.pick, custom }) });
      const body = await answer.json().catch(() => null);
      // Another server on the same port does not know the key of this page.
      if (answer.status === 403) throw new Error('The map server started again. Reload the page to save.');
      if (!answer.ok) throw new Error(body && body.error ? body.error.message : `The server answered ${answer.status}.`);
      Object.assign(words, { template: state.pick, custom });
      state.failed = false;
      document.documentElement.classList.add('templated');
      state.note = [element('span', 'tpl-sign', '✓'), ' Saved in ', file, '. Commit it with your next change.'];
    } catch (error) {
      state.note = error instanceof TypeError ? ['The map server stopped. Run ', element('code', null, '{{NAME}} template'), ' again to save.'] : [error.message];
      state.failed = true;
    }
    show();
  });

  // The file of the preview: the file of the part, else, for a folder, its
  // first file with no description in the order of the tree, else its
  // index file (23a).
  const holds = (part) => Boolean(part.folder) || part.word === 'folder' || part.role === 'app';
  function fileOf(part) {
    if (!holds(part)) return part;
    const folder = part.name.slice(part.name.indexOf(':') + 1).replace(/^\.$/, '');
    const inside = parts.filter((item) => !holds(item) && !item.facts.some((fact) => fact.name === 'files') && /\.[a-z]+$/.test(item.code.path) && item.code.path.startsWith(folder ? `${folder}/` : ''))
      .sort((a, b) => (a.code.path < b.code.path ? -1 : 1));
    return inside.find((item) => !item.description) || inside.find((item) => /(^|\/)index\.[^/]+$/.test(item.code.path)) || null;
  }

  // The top of the file, from the server: undefined while it comes, false
  // when the server does not answer.
  function top(part) {
    if (tops.has(part.name)) return tops.get(part.name);
    tops.set(part.name, undefined);
    ask(`/top/${encodeURIComponent(part.name)}`).then((answer) => (answer.ok ? answer.json() : false), () => false)
      .then((found) => {
        tops.set(part.name, found);
        if (state.open) refresh();
      });
    return undefined;
  }

  // The entry as the tool will write it, in green (29b), with the path of
  // its file.
  function entryLines(part) {
    const text = part.description && (part.description.descriptionFile || { text: part.description.summary });
    const { by = '<tool>/<model>', at = '<now>' } = text || {};
    const value = (words) => JSON.stringify(words);
    return [element('p', 'tpl-on', ['In ', element('code', null, edit.fileOf(part)[0])]),
      element('pre', 'tpl-top tpl-entry', [`[${value(part.name)}]`, `text = ${value(text ? text.text : TPL_NONE)}`, `by = ${value(by || 'unknown')}`, `at = ${at || '<now>'}`, 'code = "<the hash of the code>"']
        .map((line) => element('div', 'tpl-add', line)))];
  }

  // The lines of `Top of <path>`: the first lines of the file, with the
  // added lines in green at the place of the description. In a component
  // file that place is in its first script block (`above`, D382); with
  // no script block, an HTML comment or the `---` lines of Astro.
  function topLines(file, pick) {
    if (pick === 'file') return entryLines(file);
    const text = file.description ? file.description.summary : TPL_NONE;
    const found = file.code.line > 1 ? false : top(file);
    const form = found && found.form;
    let comment = pick ? tplComment(pick, file, text, state.custom) : [];
    if (pick && form === 'html') comment = tplWrap(text, '<!-- ', '     ').map((line, at, all) => (at === all.length - 1 ? `${line} -->` : line));
    if (pick && form === 'fence') comment = ['---', ...comment, '---'];
    const above = found ? found.above || 0 : 0;
    const from = found ? found.from || 1 : 1;
    const shown = found ? found.lines.slice(0, Math.max(6, above + 3)) : [];
    // A Ruby block goes directly above its class, with its indent.
    const indent = form === 'ruby' ? /^\s*/.exec(shown[above] || '')[0] : '';
    const added = !pick ? [] : form === 'ruby' ? comment.map((line) => indent + line) : [...comment, ''];
    const row = (line, number, kind) => element('div', kind, [element('i', null, number), line]);
    const lines = from > 1 ? [row('…')] : [];
    shown.forEach((line, at) => {
      if (at === above) added.forEach((add, n) => lines.push(row(add, `+${from + above + n}`, 'tpl-add')));
      lines.push(row(line, `${from + at + (at < above ? 0 : added.length)}`));
    });
    if (shown.length <= above) added.forEach((add, n) => lines.push(row(add, `+${from + above + n}`, 'tpl-add')));
    if (found && found.lines.length > shown.length) lines.push(row('…'));
    return [element('p', 'tpl-on', ['Top of ', element('code', null, file.code.path)]), element('pre', 'tpl-top', lines)];
  }

  return {
    // The texts of a part with Edit (29c); none while the view is open.
    edit: (part, texts) => (state.open ? texts : edit.show(part, texts)),
    // Opens the view on a part, or on the proposed part (D351).
    open(name) {
      state.open = true;
      const chosen = name || words.proposed;
      if (chosen) go(chosen);
      change();
      // On a phone the page is wider than the screen (D359).
      section.scrollIntoView({ block: 'nearest', inline: 'end' });
    },
    // The button of the bar before a template; the chip after it.
    bar() {
      const chosen = words.template;
      const button = chosen
        ? element('button', 'tool tpl-chip', [element('span', 'tpl-sign', '✓'), ` ${TPL_NAMES[chosen]}`], { type: 'button', title: `Description template: ${TPL_NAMES[chosen]}. Click to change it.` })
        : element('button', 'tool tpl-flag', '! No template', { type: 'button', title: 'Choose a description template' });
      button.addEventListener('click', () => this.open(null));
      return button;
    },
    // The button of a card with no description, before a template.
    button(part) {
      if (words.template || state.open) return null;
      const button = element('button', 'card-button tpl-choose', 'Choose a description template', { type: 'button' });
      button.addEventListener('click', () => this.open(part.name));
      return button;
    },
    // "What it does" while the view is open: `content` is the content of
    // the card. Null when the view is closed.
    preview(part, content) {
      if (!state.open) return null;
      // Each part has an entry; only a file has a top.
      const file = state.pick === 'file' ? part : fileOf(part);
      const after = file ? topLines(file, state.pick) : [];
      if (state.pick && saved()) return [content, after];
      const shown = file || part;
      if (!state.pick) return [content, element('p', 'tpl-on', 'On the map'), boxOf(shown, null), after];
      return [element('span', 'tpl-chip', `Preview: ${TPL_NAMES[state.pick]}`), element('p', 'tpl-on', 'On the map'),
        boxOf(shown, shown.description ? shown.description.summary : TPL_NONE), after];
    },
  };

  // The box as it shows on the map, with the text of the preview.
  function boxOf(part, text) {
    const box = element('div', 'tpl-box', levelText(part, null).slice(0, 3));
    if (text !== null) box.lastChild.replaceChildren(text);
    box.lastChild.classList.toggle('quiet', text === TPL_NONE);
    return box;
  }
}

globalThis.{{NAME}}Templates = makeTemplates;
