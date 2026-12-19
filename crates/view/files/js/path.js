// The path in the bar and the button `Parts` (12d), and the words of the
// live region after a new level (12f, "Accessibility").

const TREE_KEY = '{{NAME}}.tree';

// The path of the open part: `go(name)` opens a level (null: level 1),
// `keep()` removes the selection; `flash` when a new level came in.
function showPath(node, data, parts, open, actions, flash) {
  if (open === null) {
    node.replaceChildren(element('span', 'path-root', data.repository, { title: 'The top of the repository' }));
    return;
  }
  // An App in the root folder with the name of the repository is one step
  // with the repository when it is the only App there (D429, D436).
  const roots = [...parts.values()].filter((part) => part.parent === null && part.name.endsWith(':.')).length;
  const merged = (part) => roots === 1 && part.parent === null && part.name.endsWith(':.') && part.label === data.repository;
  const chain = [];
  for (let part = parts.get(open); part; part = parts.get(part.parent)) if (!merged(part)) chain.unshift(part);
  const item = (content, title, action) => {
    const button = element('button', 'crumb', content, title ? { type: 'button', title } : { type: 'button' });
    button.addEventListener('click', (event) => action(event.detail === 0));
    return button;
  };
  const top = item(data.repository, 'Go to the top of the repository', (keyboard) => actions.go(null, keyboard));
  if (chain.length === 0) top.className = flash ? 'crumb current flash' : 'crumb current';
  node.replaceChildren(top);
  for (const part of chain) {
    const content = [element('span', 'crumb-kind', part.word), ' ', part.label];
    const last = part.name === open;
    const button = last ? item(content, null, actions.keep) : item(content, `Go to ${part.label}`, (keyboard) => actions.go(part.name, keyboard));
    if (last) {
      button.className = flash ? 'crumb current flash' : 'crumb current';
      button.setAttribute('aria-current', 'location');
    }
    append(node, [element('span', 'crumb-sign', '›', { 'aria-hidden': 'true' }), button]);
  }
}

// The button `Parts` hides or shows the aside; the browser keeps the
// choice when it can (D81).
function startPartsButton(button, main, aside, changed) {
  let shown = true;
  try {
    shown = localStorage.getItem(TREE_KEY) !== 'hidden';
  } catch (error) {
    // The tree shows.
  }
  const apply = () => {
    aside.hidden = !shown;
    main.classList.toggle('no-aside', !shown);
    button.setAttribute('aria-pressed', String(shown));
  };
  button.addEventListener('click', () => {
    shown = !shown;
    try {
      localStorage.setItem(TREE_KEY, shown ? 'shown' : 'hidden');
    } catch (error) {
      // The choice is not kept.
    }
    apply();
    changed();
  });
  apply();
}

function levelWords(data, parts, level, open) {
  const count = plural(level.data.facts.parts, 'part', 'parts');
  if (open === null) return `${data.repository}, ${count}`;
  return `${parts.get(open).word} ${parts.get(open).label}, ${count} inside`;
}
