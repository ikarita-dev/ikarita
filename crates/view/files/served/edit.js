// Edit, Save and Commit of a description in the card (29c; D524, D525,
// D526). The page sends the stable name of the part and the revision of
// its description file; the server finds the file. Each text is a text
// node or the value of the field, never HTML. Only the local server sends
// this file; the page calls its one function with its own helpers.

const EDIT_BYTES = 2000;

// The first rule that the text breaks, or null. The server has the last
// word (29a, "The entry").
function editRule(text) {
  if (text.trim() === '') return 'Write at least one sentence.';
  return new TextEncoder().encode(text.trim()).length > EDIT_BYTES ? 'Use at most 2 000 bytes.' : null;
}

// `describe(name, description)` puts the new description on the map;
// `refresh()` draws the card again.
function makeEditor({ element, describe }, data, refresh) {
  const files = data.descriptionFiles;
  const key = document.querySelector('meta[name="{{NAME}}-key"]').content;
  const parents = new Map(data.now.parts.map((part) => [part.name, part]));
  // The edits by part: a draft stays when the person looks at another part.
  const edits = new Map();

  // The description file of a part: [path, revision, git ignores it].
  function fileOf(part) {
    let top = part;
    while (parents.has(top.parent)) top = parents.get(top.parent);
    return files[top.name] && top.role === 'app' ? files[top.name] : files[''];
  }
  const button = (className, words, act, off) => {
    const node = element('button', className, words, { type: 'button', ...(off ? { disabled: '' } : {}) });
    node.addEventListener('click', act);
    return node;
  };
  // Draws the card again, then puts the focus on a control of it.
  const draw = (focus) => {
    refresh();
    const node = document.querySelector(`.edit ${focus}`);
    if (node) node.focus();
  };

  // One request; gives the answer, or fails with the words for the person.
  async function send(path, body) {
    let answer;
    try {
      answer = await fetch(path, { method: 'POST', credentials: 'omit', cache: 'no-store', headers: { 'Content-Type': 'application/json', 'X-{{NAME}}-Key': key }, body: JSON.stringify(body) });
    } catch (error) {
      throw new Error('The map server stopped. Run {{NAME}} open again to save.');
    }
    if (answer.status === 403) throw new Error('This page is from an older map. Run {{NAME}} open again to save.');
    const found = await answer.json().catch(() => ({}));
    if (answer.ok) return found;
    const { message, lines } = found.error || {};
    throw Object.assign(new Error(message || `The server answered ${answer.status}.`), { lines, status: answer.status });
  }

  function start(part) {
    const text = part.description;
    const old = text ? (text.descriptionFile || { text: text.summary }).text : '';
    const field = element('textarea', 'edit-field', null, { 'aria-label': `The description of ${part.label}` });
    field.value = old;
    const edit = { field, old, open: true };
    const grow = () => {
      field.rows = 4;
      while (field.rows < 12 && field.scrollHeight > field.clientHeight) field.rows += 1;
    };
    field.addEventListener('input', () => {
      if (edit.locked !== true) edit.failed = null;
      grow();
      edit.check();
    });
    field.addEventListener('keydown', (event) => {
      if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) save(part, edit);
      else if (event.key === 'Escape') {
        // Never closes the card over a text that is not saved.
        event.preventDefault();
        if (field.value === old) stop(part);
      }
    });
    edits.set(part.name, edit);
    draw('.edit-field');
    grow();
  }
  function stop(part) {
    edits.delete(part.name);
    draw('.edit-open');
  }

  async function save(part, edit) {
    if (edit.busy || edit.locked || editRule(edit.field.value)) return;
    edit.busy = true;
    edit.check();
    const file = fileOf(part);
    try {
      const found = await send('/description', { part: part.name, text: edit.field.value, base: file[1] });
      [file[0], file[1], file[2]] = [found.file, found.revision, found.ignored];
      edits.set(part.name, { saved: found.file, ignored: found.ignored });
      describe(part.name, found.description);
      draw(found.ignored ? '.edit-open' : '.edit-commit');
    } catch (error) {
      // After another change of the file, only a reload can save (409).
      Object.assign(edit, { busy: false, failed: error, locked: error.status === 409 });
      draw('.edit-field');
    }
  }

  async function commit(part, edit) {
    edit.busy = true;
    draw('.edit-commit');
    try {
      edit.done = (await send('/commit', { part: part.name })).message;
      // The commit has each saved text of the file.
      for (const [name, other] of edits) if (other !== edit && other.saved === edit.saved) edits.delete(name);
      edit.failed = null;
    } catch (error) {
      edit.failed = error;
    }
    edit.busy = false;
    draw(edit.done ? '.edit-open' : '.edit-commit');
  }

  const failure = ({ failed }) => failed && [element('p', 'edit-note failed', failed.message),
    failed.lines && element('pre', 'block', failed.lines.join('\n'))];

  function form(part, edit) {
    const rule = element('p', 'edit-rule');
    const primary = button('card-button primary edit-save', 'Save', () => save(part, edit));
    edit.check = () => {
      const broken = editRule(edit.field.value);
      rule.textContent = broken && edit.field.value !== edit.old ? broken : '';
      primary.disabled = Boolean(broken || edit.busy || edit.locked);
    };
    edit.check();
    return element('div', 'edit', [edit.field, rule, failure(edit),
      element('div', 'edit-buttons', [primary, button('card-button', 'Cancel', () => stop(part), edit.busy)])]);
  }

  const good = (words) => element('p', 'edit-note', [element('span', 'edit-sign', '✓'), ' ', words]);
  function after(part, edit) {
    if (!edit) return null;
    if (edit.done) return good(edit.done);
    // A file that git ignores has no commit (29a, D593).
    return [good(['Saved in ', element('code', null, edit.saved), '.']),
      edit.ignored ? element('p', 'edit-say', 'git ignores this file, so there is nothing to commit. The text is only on this computer.')
        : [failure(edit), button('card-button primary edit-commit', 'Commit', () => commit(part, edit), edit.busy)]];
  }

  // The texts of a part with the button, or the field in their place.
  return (part, texts) => {
    const edit = edits.get(part.name);
    if (edit && edit.open) return form(part, edit);
    return [texts, element('div', 'edit', [
      element('p', null, button('edit-open', part.description ? 'Edit' : 'Add a description', () => start(part))), after(part, edit)])];
  };
}

globalThis.{{NAME}}Editor = makeEditor;
