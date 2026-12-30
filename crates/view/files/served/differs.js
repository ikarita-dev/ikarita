// What each address does now that it did not do before, for one change
// (36b), and the place where a table is made. The server compares two maps
// when a person selects a change: the rest of the card shows first.

const USE_WORDS = {
  reads: ['It can now read ', 'It no longer reads '],
  writes: ['It can now write ', 'It no longer writes '],
  calls: ['It can now call ', 'It no longer calls '],
  shows: ['It can now show ', 'It no longer shows '],
  open: ['It can now ask a table that the map cannot name'],
};
const SAME_WAY = 'It uses the same tables, services and pages. A rule in this code can be different.';
// The rows that show before `+n more`.
const FIRST = 4;
const COLUMNS = 12;
// The arrow keys can pass many changes: only the one that stays is asked.
const PAUSE = 150;

// The page has these too; its script has a limit, and they are short.
const breakable = (text, after = /(?<=\/)/) => text.split(after).map((piece, at) => [at > 0 && document.createElement('wbr'), piece]);
const pageName = (path) => path.replace(/^.*?\b(templates|views)\//, '');
const holds = (runs, number) => runs.some((first, at) => at % 2 === 0 && first <= number && number <= runs[at + 1]);
const sureOf = ([sure, unsure], number) => holds(sure, number) || (holds(unsure, number) ? false : null);
// `writes loans`; with no room for the names, only their number.
function tableWords(word, names) {
  const text = `${word} ${names.join(', ')}`;
  return names.length === 1 || (names.length < 4 && text.length <= 24) ? text : `${word} ${names.length} ${word === 'calls' ? 'services' : word === 'shows' ? 'pages' : 'tables'}`;
}

function makeDiffers({ element, append, actionButton, section, plural, moreRows, placeNode, nameNode: fileNode, noneHere, nearestApp, holdsPath, svg, world }) {
  const get = globalThis.{{NAME}}Ask;
  const answers = new Map();
  const ask = (commit) => {
    if (!answers.has(commit)) answers.set(commit, get(`/differs/${commit}`));
    return answers.get(commit);
  };
  let made = new Map();
  get('/tables').then((all) => { made = new Map(all.map((own) => [own.table, own])); }).catch(() => {});

  const pathIn = ({ label }) => label.slice(label.indexOf(' ') + 1);
  const byPath = (a, b) => pathIn(a).localeCompare(pathIn(b));
  const firstRows = (rows, first, one, many) => [rows.slice(0, first), rows.length > first && moreRows(`+${plural(rows.length - first, one, many)}`, rows.slice(first))];
  const appOf = (number) => nearestApp(world.reach.routes[number].owner, world.parts).name;
  const labelOf = (number) => world.reach.routes[number].item.label;
  // The number of an address in the map of now: an older change can have one
  // that is not in it any more.
  const numberOf = ({ app, label }) => world.reach.routes.findIndex(({ item }, number) => item.label === label && world.ways.routes.has(number) && appOf(number) === app);
  function addressRow(label, number, isSure = true) {
    const words = [element('span', 'route-url', breakable(label)), !isSure && element('span', 'route-method', ' perhaps')];
    return number < 0 ? element('div', 'route', words)
      : actionButton('route', element('span', null, words), (event) => world.follow(number, event.detail === 0), { title: 'Follow this address' });
  }
  const addressRows = (items) => firstRows([...items].sort(byPath).map((item) => addressRow(item.label, numberOf(item))), FIRST, 'more address', 'more addresses');

  // The columns of now, and the query with them. The map never asks a
  // database: the person puts the query in their own program.
  function columnRows({ list, open, query }) {
    const note = open && noneHere(list.length > 0 ? 'The list of columns can be incomplete.' : 'The map cannot read the columns of this table.');
    const copy = query && actionButton('table-copy', 'Copy query', () => {
      const written = navigator.clipboard ? navigator.clipboard.writeText(query) : Promise.reject();
      written.then(() => {
        copy.textContent = 'Copied';
        setTimeout(() => { copy.textContent = 'Copy query'; }, 2000);
      }, () => copy.replaceWith(element('pre', 'table-query', query)));
    }, { title: query });
    const rows = list.map(({ name, type }) => element('div', 'table-column', [element('b', null, breakable(name, /(?<=_)/)), element('span', null, type)]));
    return element('div', 'table-columns', [element('h4', 'table-title', ['Columns', list.length > 0 && element('span', 'count-chip', list.length), copy]), firstRows(rows, COLUMNS, 'more column', 'more columns'), note]);
  }

  // The tables that a foreign key joins with this one (36c).
  function keyLines(name, { to, from, open, joins }) {
    if (to.length + from.length === 0 && !open) return null;
    const names = (all) => all.map((own, at) => [at > 0 && ', ', own === name ? 'itself' : tableButton(own)]);
    const few = (all) => [names(all.slice(0, FIRST)), all.length > FIRST && element('details', 'differs-more', [element('summary', null, `+${all.length - FIRST} more`), names(all.slice(FIRST))])];
    return element('div', 'table-keys', [
      joins ? element('div', 'table-made', ['It joins ', tableButton(to[0]), to[1] ? [' and ', tableButton(to[1])] : ' with itself'])
        : to.length > 0 && element('div', 'table-made', ['Points to ', few([...to].sort((a, b) => (a === name) - (b === name)))]),
      from.length > 0 && element('div', 'table-made', from.length === 1 ? [names(from), ' points to it'] : [`${from.length} tables point to it: `, few(from)]),
      open && !joins && noneHere('The list of the tables that it points to, or that point to it, can be incomplete.'),
    ]);
  }

  // The card of a table: under the line with its name, one at a time.
  function tableCard(name) {
    const users = { reads: [], writes: [] };
    const uses = world.ways.ways.flatMap(([, , functions]) => functions.flatMap(([, , , items]) => items)).filter(([, kind, own]) => users[kind] && own === name);
    for (const { item: { label }, number } of [...world.reach.routes].sort((a, b) => byPath(a.item, b.item))) {
      for (const kind of Object.keys(users)) {
        const all = uses.filter(([, own]) => own === kind).map(([, , , ...runs]) => sureOf(runs, number));
        if (all.some((sure) => sure !== null)) users[kind].push(addressRow(label, number, all.includes(true)));
      }
    }
    const list = (title, rows) => element('div', 'table-users', [element('h4', 'table-title', [title, element('span', 'count-chip', rows.length)]), rows.length > 0 ? firstRows(rows, FIRST, 'more address', 'more addresses') : noneHere('The map found none.')]);
    const link = (place) => element('span', 'way-place', placeNode(world, place));
    const { places = [], words, was, columns, foreignKeys } = made.get(name) || {};
    return element('div', 'table-card', [
      element('b', 'table-name', breakable(name, /(?<=_)/)),
      // First what the table is for, in the words of its author.
      words ? element('div', 'table-words', [element('p', null, words.text), element('p', 'why-source', words.inDatabase || words.inClass ? [`From the ${words.inClass ? 'text of its class' : 'comment in the database'}, `, link(words.place)] : 'From the comment above it')])
        : places.length > 0 && !foreignKeys?.joins && noneHere('The map found no comment about this table.'),
      foreignKeys && keyLines(name, foreignKeys),
      places.length === 0 ? noneHere('The map does not know where this table is made.')
        : element('p', 'table-made', [`Made in${places.length > 1 ? ' one of' : ''} `, places.map((place, at) => [at > 0 && element('br'), link(place)]), was && `, with the name ${was}`]),
      columns && columnRows(columns),
      list('Addresses that write it', users.writes), list('Addresses that read it', users.reads),
    ]);
  }
  function tableButton(name, words = name) {
    return actionButton('table-link', words, ({ currentTarget: own }) => {
      // A name in the card of a table: this card takes its place.
      const inside = own.closest('.table-card');
      if (inside) {
        const next = tableCard(name);
        next.tabIndex = -1;
        inside.replaceWith(next);
        next.focus();
        return;
      }
      const isOpen = own.getAttribute('aria-expanded') === 'true';
      for (const other of document.querySelectorAll('.table-link[aria-expanded=true]')) other.setAttribute('aria-expanded', 'false');
      document.querySelector('.table-card')?.remove();
      own.setAttribute('aria-expanded', String(!isOpen));
      if (isOpen) return;
      const row = own.closest('.differs-line, li, .perhaps, .way-words');
      if (row.matches('li')) row.append(tableCard(name));
      else row.after(tableCard(name));
    }, { 'aria-expanded': 'false', title: 'Show this table' });
  }

  // `+ It can now write loans.`: one line for each kind of use.
  const wordOf = ({ kind, name, label }) => (kind === 'calls' ? label || name : kind === 'shows' ? pageName(name) : name);
  function nameNode(use) {
    return use.kind === 'reads' || use.kind === 'writes' ? tableButton(use.name) : element('b', null, use.kind === 'shows' ? fileNode(world, use.name, wordOf(use)) : breakable(wordOf(use)));
  }
  const line = (cls, sign, words) => element('div', `differs-line ${cls}`, [element('span', 'differs-sign', sign), element('span', null, words)]);
  function useLines(uses, at) {
    const [cls, sign] = [['m-new', '+'], ['m-removed', '−']][at];
    return [true, false].flatMap((sure) => Object.keys(USE_WORDS).map((kind) => {
      const own = uses.filter((use) => use.kind === kind && use.sure === sure);
      if (own.length === 0 || !USE_WORDS[kind][at]) return null;
      const start = USE_WORDS[kind][at];
      const isLong = own.length > FIRST + 1;
      const shown = isLong ? own.slice(0, FIRST) : own;
      // The sign after a name never starts a line.
      const names = (list, end) => list.map((use, index) => [element('span', wordOf(use).length < 32 && 'differs-name', [nameNode(use), index < list.length - 1 ? ',' : end]), ' ']);
      const more = isLong && element('details', 'differs-more', [element('summary', null, `+${own.length - FIRST} more`), names(own.slice(FIRST), '.')]);
      return line(cls, sign, [sure || at > 0 ? start : `Perhaps it${start.slice(2)}`, kind === 'open' ? '.' : names(shown, more ? '' : '.'), more]);
    }));
  }
  const usesOf = (item) => [useLines(item.new, 0), useLines(item.noLonger, 1)];
  const functionLine = ({ functions }) => line('m-changed', '~', [functions.slice(0, FIRST).map(({ name }, at) => [at > 0 && ', ', element('b', null, breakable(name, /(?<=::)/))]), functions.length > FIRST && ` +${functions.length - FIRST} more`]);

  // The addresses with the same difference are together, the most first.
  function groups(items, keyOf, lines) {
    const all = new Map();
    for (const item of items) all.set(keyOf(item), [...(all.get(keyOf(item)) || []), item]);
    return [...all.values()].sort((a, b) => b.length - a.length).map((own) => element('div', 'differs-group', [addressRows(own), lines(own[0])]));
  }
  // The page keeps the code of its start: an agent can change it after that.
  const timeLine = ({ made: time }) => time && element('p', 'route-hint', `This is the code of ${new Date(time * 1000).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}, when the map was made.`);
  // A file that one of the two maps could not read hides addresses and
  // tables: the map says so, and never that they are gone or new.
  function unreadLine({ unread: { before, after } }) {
    const words = [before && `${before} before this change`, after && `${after} after this change`].filter(Boolean);
    return words.length > 0 && element('p', 'none-here differs-unread', `{{NAME}} could not read ${words.join(', and ')}. So it does not know all differences here.`);
  }
  // The Apps with addresses: the map compares some, and not the others, for
  // example the ones of a Next.js App, whose page only asks (35c).
  function appsOf(isCompared) {
    const all = new Set(world.reach.routes.map(({ owner }) => nearestApp(owner, world.parts)));
    const names = [...all].filter((app) => app && has(app) === isCompared).map(({ label }) => label);
    return names.length > 2 ? [`${names.length} apps`] : names;
  }
  const notCompared = () => appsOf(false).length > 0 && noneHere(`The map does not compare the addresses of ${appsOf(false).join(' and ')} yet.`);
  // With an App that is not compared, nobody may say that no address is
  // different, and the card is not silent.
  function sameLines() {
    const compared = appsOf(true);
    if (!notCompared()) return noneHere('No address uses another table, service or page. A rule can be different.');
    return [compared.length > 0 && noneHere(`The map compared the addresses of ${compared.join(' and ')}: none uses another table, service or page. A rule can be different.`), notCompared()];
  }
  function sections(all) {
    const { follows, changed, sameWay, new: fresh, notFound } = all;
    const unread = unreadLine(all);
    if (!follows && !unread) return [];
    const uses = (list) => list.map(({ kind, name, sure }) => `${kind} ${name} ${sure}`);
    const isSame = changed.length + sameWay.length + fresh.length + notFound.length === 0;
    const said = [
      changed.length > 0 && section('differs', 'Different now', changed.length, groups(changed, (item) => JSON.stringify([uses(item.new), uses(item.noLonger)]), usesOf)),
      fresh.length > 0 && section('differs-new', 'New on the map', fresh.length, addressRows(fresh)),
      notFound.length > 0 && section('differs-lost', 'The map no longer finds', notFound.length, notFound.map(({ label }) => element('div', 'route', breakable(label)))),
      sameWay.length > 0 && section('differs-same', 'Changed, same way', sameWay.length, [!unread && element('p', 'route-hint', 'The same tables, services and pages. A rule can be different.'),
        firstRows(groups(sameWay, (item) => item.functions.map(({ name }) => name).join(), functionLine), FIRST, 'more group')]),
      isSame && unread && section('differs', 'Different now', null, [unread, notCompared()]),
      isSame && !unread && section('differs', 'Different now', null, sameLines()),
    ].filter(Boolean);
    if (unread && !isSame) said[0].querySelector('h3').after(unread);
    if (said.length > 0) append(said[0], timeLine(all));
    return said;
  }
  const waiting = () => section('differs waits', 'Different now', null, noneHere('The map compares the addresses …'));
  const failed = () => section('differs', 'Different now', null, noneHere(globalThis.{{NAME}}Gone('see what is different') || 'The map cannot compare this change.'));
  // `make` gives the nodes for the place of `node` when the answer is there.
  function fill(node, commit, make) {
    const act = (all) => node.isConnected && node.replaceWith(...make(all));
    setTimeout(() => {
      if (node.isConnected || answers.has(commit)) ask(commit).then(act, () => act(null));
    }, answers.has(commit) ? 0 : PAUSE);
    return node;
  }

  // The part of the card of an address, and its words when the picture of
  // now cannot show the difference.
  function ofAddress(item, all, uses, number) {
    const isLater = item && (item.new.some((use) => !uses(use)) || item.noLonger.some(uses));
    const isNew = all.new.some(({ label, app }) => label === labelOf(number) && app === appOf(number));
    return section('differs', 'Different now', null, [
      isNew ? line('m-new', '+', 'This address is new on the map.') : item && item.new.length + item.noLonger.length > 0 ? usesOf(item)
        : [item && functionLine(item), unreadLine(all) || noneHere(SAME_WAY)],
      isLater && noneHere('A later change is different again. The picture shows the code of now.'),
    ]);
  }

  // The signs in the boxes of the picture of an address.
  function paint(item, uses) {
    const boxes = [...svg.querySelectorAll('.box:not(.path-box, .open-folder)')].map((box) => ({ box, part: world.parts.get(box.dataset.part) })).filter(({ part }) => part);
    const isCode = ({ part }) => part.role !== 'data' && part.role !== 'outside';
    const boxOf = (path, own) => own.filter((place) => isCode(place) && holdsPath(place.part, world)(path)).sort((a, b) => b.part.name.length - a.part.name.length)[0];
    const rows = new Map();
    const add = (place, cls, text) => place && rows.set(place.box, new Map([...(rows.get(place.box) || []), [text, cls]]));
    function say(all, sign, cls, own) {
      const said = new Map();
      const put = (place, kind, name) => {
        if (!place) return;
        if (!said.has(place)) said.set(place, {});
        (said.get(place)[kind] ||= new Set()).add(name);
      };
      for (const use of all.filter(({ kind }) => kind !== 'open')) {
        if (use.kind === 'calls') add(own.find(({ part }) => part.name === use.name), cls, sign === '+' ? '+ called now' : '− no longer called');
        if (use.kind === 'reads' || use.kind === 'writes') for (const place of own.filter(({ part }) => part.role === 'data')) put(place, use.kind, use.name);
        for (const path of use.paths) put(boxOf(path, own), use.kind, wordOf(use));
      }
      for (const [place, kinds] of said) for (const [kind, names] of Object.entries(kinds)) add(place, cls, `${sign} ${tableWords(kind, [...names])}`);
    }
    const onWay = boxes.filter(({ box }) => box.matches('.on-way'));
    say(item.new.filter(uses), '+', 'm-new', onWay);
    // A thing that is gone can be in a box that is not on the way any more.
    say(item.noLonger.filter((use) => !uses(use)), '−', 'm-removed', boxes);
    for (const { path, name } of item.functions) add(boxOf(path, onWay), 'm-changed', `~ ${name.split('::').pop()}`);
    for (const [box, all] of rows) paintBox(box, [...all]);
  }
  function paintBox(box, all) {
    const isLeft = !box.matches('.on-way');
    box.classList.add('marked', isLeft ? 'm-removed' : 'm-changed', isLeft ? 'differs-left' : 'differs-box');
    const [small, label] = [box.querySelector('.item-line'), box.querySelector('.l2, .label')];
    if (small) {
      small.querySelector('.item-text')?.remove();
      small.append(element('span', `item-text differs-row ${all[0][1]}`, all[0][0]));
      return;
    }
    if (isLeft) for (const old of box.querySelectorAll('.summary, .fact-line')) old.remove();
    let lines = box.querySelector('.way-lines');
    if (!lines) label.after(lines = element('div', 'summary way-lines'));
    lines.prepend(...all.map(([text, cls]) => element('div', `differs-row ${cls}`, text)));
    // A box keeps its size: first the other words go, then the line over the
    // name takes one sign.
    const text = box.querySelector('.text');
    const isFull = () => lines.offsetTop + lines.offsetHeight > text.offsetTop + text.offsetHeight;
    while (lines.children.length > all.length && isFull()) lines.lastChild.remove();
    const top = box.querySelector('.l1');
    if (!isFull() || !top) return;
    for (const old of [...top.children].slice(1)) old.remove();
    top.append(lines.firstChild);
    while (lines.children.length > 0 && isFull()) lines.lastChild.remove();
  }

  // The names of the tables in the steps open their card.
  function linkTables(items) {
    const rows = document.querySelectorAll('.card .way-step');
    items.forEach(({ kind, names = [], number }) => {
      if (kind !== 'reads' && kind !== 'writes') return;
      for (const node of rows[number - 1].querySelectorAll('.way-words b')) {
        if (!names.some(({ name }) => name === node.textContent)) continue;
        // The sign after the name stays on its line.
        const sign = node.nextSibling;
        const own = element('span', 'table-word', tableButton(node.textContent, [...node.childNodes]));
        node.replaceWith(own);
        if (!/^[.,]/.test(sign?.data)) continue;
        sign.splitText(1);
        own.append(sign);
      }
    });
  }

  const language = (name) => name.split(':')[0];
  const has = (app) => [...world.ways.limits.keys()].some((name) => language(name) === language(app.name) && !world.ways.starts.has(name));
  return {
    // True when the map has the way of an address for the Apps of this
    // language (35a): not yet for Rails and Go, and not for an App whose
    // address only shows a page (35c): its tables are in the asked code.
    has,
    // For the card of a change, before the addresses to check.
    section: (commit) => fill(waiting(), commit, (all) => (all ? sections(all) : [failed()])),
    // For the picture and the card of an address; no `commit` out of a
    // change.
    follow(number, { items, owner }, commit) {
      linkTables(items);
      if (!commit || !has(nearestApp(owner, world.parts))) return;
      const kinds = new Map(items.map((step) => [step.kind === 'page' ? 'shows' : step.kind, step]));
      const uses = ({ kind, name }) => kind === 'open' ? kinds.has(kind) : Boolean(kinds.get(kind)?.uses.some((use) => (kind === 'shows' ? use.path : use.name) === name));
      const node = waiting();
      document.querySelector('.card .card-head').after(node);
      fill(node, commit, (all) => {
        if (!all) return [failed()];
        const item = [...all.changed, ...all.sameWay].find((own) => numberOf(own) === number);
        if (item) paint(item, uses);
        return [ofAddress(item, all, uses, number)];
      });
    },
  };
}

globalThis.{{NAME}}Differs = makeDiffers;
