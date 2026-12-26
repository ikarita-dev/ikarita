// Where and why (36a): the commits since the compared point, in the words
// of their messages. Others wrote these texts: each one is a text node,
// never HTML. Only the local server sends this file and the messages, so
// no shared page and no page in a file has them.

const FIRST_ROWS = 40;
// With more addresses, only the way to the marked boxes is bright.
const FEW_ADDRESSES = 10;
// The addresses on the card, so that the places show too.
const CARD_ADDRESSES = 6;
// The files that are in no commit: the key of the position, and its row.
const NOW = 'now';
const NO_LINE = 'no line here';
const NO_REASON = 'The commit gives no reason.';
// Rows of the list "Parts" whose files run in no request.
const QUIET_WORDS = /^(documents|test code|CI)$/;
// A document or a test in a folder of code.
const QUIET_FILE = /\.(md|mdx|rst|adoc|txt)$|_test\.go$|\.(test|spec)\.\w+$|(^|\/)(tests?|__tests__)\//;

function makeWhy(page) {
  const { element, append, actionButton, section, plural, moreRows, holdsPath, routeNumbers, svgElement, arrowHead, markBox, clearMarks, markRows, paintReach, checkSection, nearestApp, isFollowed, NO_ADDRESSES, docText, svg, world, paths, move } = page;
  let commits = [];
  let unread = null;
  const [about, live] = ['note', 'live'].map((id) => document.getElementById(id));
  const key = document.querySelector('meta[name="{{NAME}}-key"]').content;
  const differs = globalThis.{{NAME}}Differs({ ...page, key });
  const keyOf = (item) => item.commit.slice(0, 10);
  const chosen = () => commits.find((item) => keyOf(item) === world.commit) || null;
  fetch('/reasons', { headers: { 'X-{{NAME}}-Key': key } }).then((answer) => answer.json()).then((all) => {
    ({ commits, unread } = all);
    if (all.notCommitted.length > 0) commits.unshift({ commit: NOW, day: 'Now', subject: 'Not committed yet', body: '', files: all.notCommitted });
    // A short hash that a person wrote is enough.
    const same = world.commit && commits.find((item) => item.commit.startsWith(world.commit));
    const notices = world.commit && !same ? [`The position names a commit that is not in this list of changes: ${world.commit}.`] : [];
    if (world.view === 'change' || world.commit) move({ commit: same ? keyOf(same) : null }, { replace: true, redraw: true, notices });
  }).catch(() => {});

  // The name of a box as the picture has it: `telephony/`, `public_assets.rs`.
  const nameOf = ({ box, part }) => box.querySelector('.label')?.textContent || part.label;
  // The boxes of this picture that can hold a file, one time for each draw:
  // a list of 200 commits asks each box.
  let boxes = [];
  const readBoxes = () => {
    boxes = [...svg.querySelectorAll('.box:not(.path-box, .open-folder)')].map((box) => ({ box, part: world.parts.get(box.dataset.part) }))
      .filter(({ part }) => part && part.role !== 'data' && part.role !== 'outside')
      .map((place) => ({ ...place, name: nameOf(place), holds: holdsPath(place.part, world), quiet: QUIET_WORDS.test(place.part.quiet?.why || '') }));
  };
  // The ones that hold a file of the commit, with these files.
  const placesOf = ({ files }) => boxes.map((place) => ({ ...place, paths: files.filter(place.holds) })).filter(({ paths }) => paths.length > 0)
    .map((place) => ({ ...place, quiet: place.quiet || place.paths.every((path) => QUIET_FILE.test(path)) })).sort((a, b) => a.quiet - b.quiet);
  // The App that holds a file, by the row of the file in the list "Parts".
  function appOf(path) {
    let at = path;
    while (!paths.has(at) && at !== '') at = at.slice(0, Math.max(0, at.lastIndexOf('/')));
    for (let node = world.nodes.get(paths.get(at) ?? ''); node; node = world.nodes.get(node.parent)) {
      const part = node.part || world.parts.get(node.carries);
      if (part) return nearestApp(part, world.parts);
    }
    return undefined;
  }
  // True when the map follows the requests of an App, false when it does not
  // yet, and null for a program that answers none. The code of a library is
  // followed from the Apps of its language that "can" reach it (33c).
  const followed = new Map();
  function follows(app) {
    if (!app || followed.has(app)) return followed.get(app) ?? null;
    const { reach, parts } = world;
    const mine = reach.routes.map(({ owner }) => nearestApp(owner, parts) === app);
    const kind = (name) => name.split(':')[0];
    let is = null;
    if (mine.includes(true)) is = isFollowed(mine, reach);
    else if (app.outputs.includes('website')) is = false;
    else if (app.outputs.includes('library') && [...reach.can].some((name) => kind(name) === kind(app.name))) is = true;
    followed.set(app, is);
    return is;
  }
  // The same world, in which only the files of the commit changed.
  const only = ({ files }) => Object.create(world, { reach: { value: { ...world.reach, changed: new Set(files), signs: new Set() } } });

  // The focus goes with the choice: to the card, and back to the row.
  function choose(commit) {
    const before = world.commit;
    move({ commit: commit && keyOf(commit), sel: null }, {});
    live.textContent = commit ? `Only this change is marked: ${commit.subject}` : 'The list of the changes';
    (commit ? document.querySelector('.card .card-button') : document.querySelector(`.why-row[data-commit="${before}"]`) || document.querySelector('.why-row'))?.focus();
  }
  // `feat(voice): ` is for programs: it stays, but quiet.
  function subject(text) {
    const [, kind, words] = /^([a-z]+(?:\([^)]*\))?!?: )?(.*)$/s.exec(text);
    return [kind && element('span', 'why-kind', kind), words];
  }
  const placeWords = (names) => names.slice(0, 3).join(' · ') + (names.length > 3 ? ` +${names.length - 3}` : '');
  // The files with no box here, by their folder: a file of the top folder
  // (`Cargo.lock`) by its name.
  function otherFolders({ files }, places) {
    const folders = new Map();
    for (const path of files) {
      if (places.some(({ holds }) => holds(path))) continue;
      const steps = path.split('/');
      const name = steps.length === 1 ? path : `${steps.slice(0, Math.min(2, steps.length - 1)).join('/')}/`;
      folders.set(name, [...(folders.get(name) || []), path]);
    }
    return [...folders].map(([name, paths]) => ({ name, paths, quiet: !name.endsWith('/') || paths.every((path) => QUIET_FILE.test(path)) }));
  }

  // The open folders that hold one of these files: a line can start at one.
  const framesOf = (paths) => [...svg.querySelectorAll('.open-folder')].map(({ dataset }) => world.parts.get(dataset.part))
    .filter((part) => part && paths.some(holdsPath(part, world)));

  // The marked boxes of the picture of a request that no bright line
  // touches: the reader looks for their way, and must know why there is none.
  // Not in an App with no lines, because the map does not follow it.
  let alone = [];
  // The lines that the picture hides, from the code that answers to a part
  // of the change. One shows when no other line goes to this part.
  let hiddenLines = [];
  function readAlone(places) {
    alone = [];
    if (!svg.querySelector('.request')) return;
    const names = new Set([...svg.querySelectorAll('.line.why-near')].flatMap(({ dataset }) => [dataset.from, dataset.to]));
    // The start and the tip of each drawn way: `M<x> <y>H..V..H<x>`.
    const ends = [...svg.querySelectorAll('.why-path')].map((node) => node.getAttribute('d').match(/[\d.]+/g).slice(0, 2).map(Number));
    const tips = [...svg.querySelectorAll('.why-way > .head, .head.why-near')].map(tipOf);
    alone = places.filter(({ box, part, quiet }) => {
      const at = placeOf(box);
      const inside = framesOf([part.code.path]).some(({ name }) => names.has(name));
      return !quiet && !inside && follows(nearestApp(part, world.parts)) && !names.has(part.name) && !tips.some((tip) => startsAt(at, tip)) && !ends.some((end) => endsAt(at, end));
    }).filter(({ part }) => {
      const own = hiddenLines.filter(({ dataset }) => dataset.to === part.name);
      for (const line of own) line.classList.add('why-near');
      return own.length === 0;
    });
    for (const { box } of alone) {
      box.querySelector('title').textContent += `: ${NO_LINE}`;
      const line = box.querySelector('.item-line');
      if (!line) box.querySelector('.mark-word').textContent = `~ ${NO_LINE}`;
      else {
        line.querySelector('.item-text')?.remove();
        line.append(element('span', 'item-text why-alone', NO_LINE));
      }
    }
  }

  // The boxes with the code that answers the addresses of these files.
  function answersOf(reach, holds) {
    const numbers = [...routeNumbers(null, { ...world, reach }, true, holds).keys()];
    // Without the code of an address, the map knows the part that has it.
    const paths = numbers.map((number) => (world.ways.code.get(number) || reach.routes[number].owner.code).path);
    return { numbers, paths, boxes: boxes.filter((place) => paths.some(place.holds)) };
  }

  // From the request through the routes to the places of the commit that an
  // address reaches, as when a person follows one address. Up to
  // `FEW_ADDRESSES`, the code that answers them is on the way too.
  function paintPath(commit) {
    const { reach } = only(commit);
    hiddenLines = [];
    const all = answersOf(reach);
    const shared = [...svg.querySelectorAll('.request.shared')];
    const folders = [...svg.querySelectorAll('.open-folder')].map((box) => ({ box, part: world.parts.get(box.dataset.part) })).filter(({ part }) => part).map((place) => ({ ...place, holds: holdsPath(place.part, world) }));
    const [first, ...others] = all.numbers.length === 0 ? [] : arrivalsOf(svg, boxes, folders, all.paths);
    if (!first) return;
    const { line: request, place: routes } = first;
    const few = all.numbers.length <= FEW_ADDRESSES;
    const reached = reach.files.map(([path]) => path).filter((path) => reach.changed.has(path));
    const at = new Map([...boxes, routes].map((place) => [place, placeOf(place.box)]));
    const starts = (place, tip) => startsAt(at.get(place), tip);
    const ends = (place, end) => endsAt(at.get(place), end);
    for (const { line } of [first, ...others]) line.classList.add('why-way');
    const marked = boxes.filter(({ holds }) => reached.some(holds));
    const way = new Set([routes, ...others.map(({ place }) => place), ...marked, ...(few ? all.boxes : [])]);
    // The pairs of boxes with a bright line, from the last column back.
    const lines = shared.map(sharedLine).filter(Boolean).reverse();
    const next = new Set(way);
    for (const { group, middle, from, heads } of lines) {
      for (const { node, tip: to } of heads) {
        const target = [...next].find((place) => starts(place, to));
        if (!target) continue;
        const callers = from.length === 1 ? [routes] : answersOf(reach, target.holds).boxes.filter((place) => place !== target);
        for (const point of from.filter((own) => callers.some((place) => ends(place, own)))) {
          node.before(svgElement('path', { class: 'why-path', d: `M${point.join(' ')}H${middle}V${to[1]}H${to[0] - 6}` }));
          node.classList.add('why-near');
          group.querySelector('.line-word').classList.add('why-near');
          next.add(callers.find((place) => ends(place, point)));
        }
      }
    }
    // A line with only two ends, as in a Rails app: from the code that answers
    // to a part with a changed file that its addresses use.
    const direct = [...svg.querySelectorAll('.line')].filter((line) => {
      const part = world.parts.get(line.dataset.to);
      if (!part?.code) return false;
      const holds = holdsPath(part, world);
      return reached.some(holds) && answersOf(reach, holds).boxes.some((place) => place.part.name === line.dataset.from);
    });
    const names = new Set([...way].map(({ part }) => part).concat(framesOf(all.paths)).map(({ name }) => name)
      .concat(direct.flatMap(({ dataset }) => [dataset.from, dataset.to])));
    for (const line of svg.querySelectorAll('.line:not(.quiet-line), .line-word[data-to]')) line.classList.toggle('why-near', names.has(line.dataset.from) && names.has(line.dataset.to));
    hiddenLines = direct.filter((line) => line.matches('.quiet-line'));
    for (const { box } of way) if (!box.matches('.marked')) box.classList.add('why-near');
    // The code that answers, when it is behind the row `+n more`: a line of
    // the routes goes to this row.
    const hidden = (few ? all.paths : reached.filter((path) => all.paths.includes(path))).filter((path) => !boxes.some(({ holds }) => holds(path)));
    const rows = [...svg.querySelectorAll('.more-row')].map((node) => ({ node, holds: holdsPath(world.parts.get(node.dataset.part) || { name: '', code: {} }, world) }))
      .filter(({ holds }) => hidden.some(holds)).slice(-1);
    for (const { node } of rows) {
      const { x, y, height } = node.parentNode;
      const { right, y: top, end } = at.get(routes);
      const [left, middle] = [x.baseVal.value, y.baseVal.value + height.baseVal.value / 2];
      const frame = [...svg.querySelectorAll('.open-folder')].find((box) => box.dataset.part === node.dataset.part);
      const turn = frame ? placeOf(frame).x - 9 : right + 14;
      request.append(svgElement('path', { class: 'why-path', d: `M${right} ${(top + end) / 2 + 12}H${turn}V${middle}H${left - 7}` }), svgElement('path', { class: 'head', d: arrowHead({ x: left - 1, y: middle }) }));
      node.classList.add('why-near');
      for (const word of svg.querySelectorAll('.line-word[data-from]')) if (word.dataset.from === routes.part.name && word.textContent === 'runs') word.classList.add('why-near');
    }
  }

  function row(commit) {
    const places = placesOf(commit);
    const all = [...places, ...otherFolders(commit, places)];
    const code = all.filter(({ quiet }) => !quiet);
    const isQuiet = code.length === 0;
    return element('li', null, actionButton(isQuiet ? 'why-row quiet' : 'why-row', [
      element('span', 'why-subject', subject(commit.subject)),
      !isQuiet && commit.commit !== NOW && element('span', commit.body ? 'why-reason' : 'why-reason none', commit.body.split(/\n\s*\n/)[0] || NO_REASON),
      element('span', 'why-places', placeWords((isQuiet ? all : code).map(({ name }) => name))),
    ], () => choose(commit), { 'data-commit': keyOf(commit) }));
  }

  // Newest first, under the day of each commit.
  function rowsOf(list) {
    const days = new Map();
    for (const commit of list) days.set(commit.day, [...(days.get(commit.day) || []), commit]);
    return [...days].map(([day, own]) => [element('h4', 'why-day', day), element('ul', 'why-list', own.map(row))]);
  }

  // The older ones are made when the reader opens them.
  let isOlderOpen = false;
  function olderRows() {
    const rows = element('div');
    const more = moreRows(`and ${commits.length - FIRST_ROWS} older`, rows);
    const fill = () => rows.firstChild || append(rows, rowsOf(commits.slice(FIRST_ROWS)));
    more.open = isOlderOpen;
    if (isOlderOpen) fill();
    more.addEventListener('toggle', () => {
      isOlderOpen = more.open;
      fill();
    });
    return more;
  }

  const listCard = () => [
    element('div', 'card-head', element('h2', 'card-label', plural(commits.length, 'change'))),
    element('p', 'why-hint', 'Newest first. The words come from the commit messages: {{NAME}} writes none of them. Select a change to see where it is.'),
    rowsOf(commits.slice(0, FIRST_ROWS)),
    commits.length > FIRST_ROWS && olderRows(),
  ];

  // The reason, and who says it: a person can ask if a program wrote it.
  function reason({ commit, body, author }) {
    if (commit === NOW) return element('p', 'none-here', 'This work is not committed yet, so it has no reason yet.');
    if (!body) return element('p', 'none-here', NO_REASON);
    return [element('p', 'why-source', ['From the commit message', author && ` · ${author}`]), docText(body)];
  }

  const codeOf = (all) => all.filter(({ quiet }) => !quiet).flatMap((own) => own.paths).filter((path) => !QUIET_FILE.test(path));
  // The addresses that use the code of the change, and what the map cannot
  // say: with two Apps, by the name of the App. Null for a change of only
  // documents, tests or files of the top folder.
  function toCheck(commit, all) {
    const code = codeOf(all);
    if (code.length === 0) return null;
    const list = checkSection(only(commit), CARD_ADDRESSES);
    const apps = [...new Set(code.map(appOf))].filter((app) => follows(app) !== null);
    const word = (app) => (follows(app) ? !list && !unread && 'The map found no address that uses this change.' : NO_ADDRESSES);
    const lines = apps.filter(word).map((app) => element('p', 'none-here', `${apps.length > 1 ? `${app.label}: ` : ''}${word(app)}`));
    // An App can be gone from the map, so its name is on no line.
    if (unread && (list || apps.length > 0)) lines.push(element('p', 'none-here', `{{NAME}} cannot read ${unread}, so it does not know all addresses.`));
    return list ? append(list, lines) : (lines.length > 0 && section('to-check', 'Addresses to check', null, lines));
  }

  function commitCard(commit) {
    const at = commits.indexOf(commit);
    const places = placesOf(commit);
    const all = [...places, ...otherFolders(commit, places)].sort((a, b) => a.quiet - b.quiet);
    // The files of documents and tests stay closed.
    const place = (name, quiet, paths) => {
      const files = paths.map((path) => element('div', 'why-file', path));
      return quiet ? element('details', 'why-place quiet', [element('summary', null, `${name} · ${plural(paths.length, 'file')}`), files])
        : element('div', 'why-place', [element('b', null, name), alone.some((own) => own.name === name) && element('span', 'why-alone', NO_LINE), files]);
    };
    const step = (words, to) => to && actionButton('card-button', words, () => choose(to));
    return [
      element('div', 'card-head', [
        element('h2', 'card-label', subject(commit.subject)),
        element('p', 'why-day', [commit.day, commit.commit !== NOW && commit.commit.slice(0, 7), `${at + 1} of ${commits.length}`].filter(Boolean).join(' · ')),
        element('div', 'card-buttons', [actionButton('card-button', 'All changes', () => choose(null)), step('Newer', commits[at - 1]), step('Older', commits[at + 1])]),
      ]),
      section('why', 'Why', null, reason(commit)),
      // The App of a file that cannot be read is gone from the map.
      codeOf(all).map(appOf).some((app) => follows(app) && (unread || differs.has(app))) && differs.section(commit.commit),
      toCheck(commit, all),
      section('where', 'Where', plural(commit.files.length, 'file'), all.map(({ name, quiet, paths }) => place(name, quiet, paths))),
    ];
  }

  const sayOnly = (own) => about.querySelector('.summary-line')?.replaceChildren(element('span', 'compared', `Only this change is marked: ${own.subject}`));
  return {
    ready: () => commits.length > 0,
    choose,
    // The address on the picture, inside the change or not (36b).
    follow(number, way) {
      const own = world.view === 'change' && chosen();
      if (own) sayOnly(own);
      differs.follow(number, way, own?.commit);
    },
    // Marks the places of the selected commit; false with none.
    paint() {
      const commit = chosen();
      if (commit === null) return false;
      readBoxes();
      const places = placesOf(commit);
      clearMarks(svg);
      svg.classList.add('shows-commit');
      for (const { box, quiet } of places) markBox(box, { classes: quiet ? ['m-changed', 'why-quiet'] : ['m-changed'], word: '~ changed', quiet });
      // The row `+n more` speaks of this change only.
      for (const more of svg.querySelectorAll('.more-row')) {
        const holds = holdsPath(world.parts.get(more.dataset.part) || { name: '', code: {} }, world);
        const inside = commit.files.some((path) => holds(path) && !places.some((place) => place.holds(path)));
        more.textContent = more.textContent.replace(/, \d+ changed$/, '') + (inside ? ', changed inside' : '');
        more.classList.toggle('why-inside', inside);
      }
      markRows(svg, only(commit).reach);
      paintReach(svg, only(commit), null);
      paintPath(commit);
      readAlone(places);
      return true;
    },
    show(card) {
      readBoxes();
      const commit = chosen();
      if (commit === null) return card.fill('why', 'The changes, newest first', listCard());
      card.fill(commit.commit, `The change ${commit.subject}`, commitCard(commit));
      return sayOnly(commit);
    },
  };
}

globalThis.{{NAME}}Why = makeWhy;
