// The path in the bar and the button `Parts` (12d), and the words of the
// live region after a new level (12f, "Accessibility").

const TREE_KEY = '{{NAME}}.tree';

// `go(name)` opens a level (null: level 1), `keep()` removes the
// selection; `flash` when a new level came in.
function showPath(node, data, parts, open, actions, flash) {
  if (open === null) {
    node.replaceChildren(element('span', 'path-root', data.repository, { title: 'The top of the repository' }));
    return;
  }
  // The only App of the root folder with the name of the repository is one
  // step with the repository (D429, D436).
  const roots = [...parts.values()].filter((part) => part.parent === null && part.name.endsWith(':.')).length;
  const merged = (part) => roots === 1 && part.parent === null && part.name.endsWith(':.') && part.label === data.repository;
  const chain = [];
  for (let part = parts.get(open); part; part = parts.get(part.parent)) if (!merged(part)) chain.unshift(part);
  const item = (content, title, action) => actionButton('crumb', content, (event) => action(event.detail === 0), title && { title });
  const current = (button) => { button.className = flash ? 'crumb current flash' : 'crumb current'; };
  const top = item(data.repository, 'Go to the top of the repository', (keyboard) => actions.go(null, keyboard));
  if (chain.length === 0) current(top);
  node.replaceChildren(top);
  for (const part of chain) {
    const content = [element('span', 'crumb-kind', part.word), ' ', part.label];
    const last = part.name === open;
    const button = last ? item(content, null, actions.keep) : item(content, `Go to ${part.label}`, (keyboard) => actions.go(part.name, keyboard));
    if (last) {
      current(button);
      button.setAttribute('aria-current', 'location');
    }
    append(node, [element('span', 'crumb-sign', '›', { 'aria-hidden': 'true' }), button]);
  }
}

// The button `Parts` hides or shows the aside (D81). The aside is closed
// while the page follows an address (35a), until a person opens it:
// `hold(on)`; `held()` is the width that it had.
function startPartsButton(button, main, aside, changed) {
  let shown = kept(TREE_KEY) !== 'hidden';
  let held = false;
  let width = 0;
  const apply = () => {
    const on = shown && !held;
    aside.hidden = !on;
    main.classList.toggle('no-aside', !on);
    button.setAttribute('aria-pressed', on);
  };
  button.addEventListener('click', () => {
    shown = held || !shown;
    held = false;
    keep(TREE_KEY, shown ? 'shown' : 'hidden');
    apply();
    changed();
  });
  apply();
  return {
    held: () => (held ? width : 0),
    hold(on) {
      if (on && !held) width = aside.offsetWidth;
      held = on;
      apply();
    },
  };
}

function levelWords(data, parts, level, open) {
  const count = plural(level.data.facts.parts, 'part');
  if (open === null) return `${data.repository}, ${count}`;
  return `${parts.get(open).word} ${parts.get(open).label}, ${count} inside`;
}
