// The path in the bar and the button `Parts` (12d), and the words of the
// live region after a new level (12f, "Accessibility").

const TREE_KEY = '{{NAME}}.tree';

// `go(name)` opens a level (null: level 1), `keep()` removes the
// selection; `flash` when a new level came in.
function showPath(node, data, parts, open, root, actions, flash) {
  // The App whose picture is the one of the repository is one step with it;
  // else the step of the repository says what it is (D1085).
  const name = [root === null && element('span', 'crumb-kind', 'repository'), ' ', data.repository];
  const chain = [];
  for (let part = parts.get(open); part; part = parts.get(part.parent)) if (part.name !== root) chain.unshift(part);
  const item = (content, title, action) => actionButton('crumb', content, (event) => action(event.detail === 0), title && { title });
  const current = (button) => { button.className = flash ? 'crumb current flash' : 'crumb current'; };
  const top = item(name, 'Go to the top of the repository', (keyboard) => actions.go(null, keyboard));
  if (chain.length === 0) current(top);
  node.replaceChildren(top);
  for (const part of chain) {
    const content = [element('span', 'crumb-kind', part.word), ' ', part.label];
    const last = part.name === open;
    const button = last ? item(content, null, actions.keep) : item(content, `Go to ${part.label}`, (keyboard) => actions.go(part.name, keyboard));
    if (last) {
      current(button);
      put(button, 'aria-current', 'location');
    }
    append(node, [element('span', 'crumb-sign', '›', { 'aria-hidden': 'true' }), button]);
  }
}

// The button `Parts` hides or shows the aside (D81). The aside is closed
// while the page follows an address (35a), until a person opens it:
// `hold(on)`.
function startPartsButton(button, main, aside, changed) {
  let shown = (kept(TREE_KEY) || (matchMedia('(max-width: 760px)').matches && 'hidden')) !== 'hidden';
  let held = false;
  const apply = () => {
    const on = shown && !held;
    aside.hidden = !on;
    main.classList.toggle('no-aside', !on);
    put(button, 'aria-pressed', on);
  };
  on(button, 'click', () => {
    shown = held || !shown;
    held = false;
    keep(TREE_KEY, shown ? 'shown' : 'hidden');
    apply();
    changed();
  });
  apply();
  return {
    hold(on) {
      held = on;
      apply();
    },
  };
}

function levelWords(data, parts, level, open) {
  const count = plural(level.facts.parts, 'part');
  if (open === null) return `${data.repository}, ${count}`;
  return `${parts.get(open).word} ${parts.get(open).label}, ${count} inside`;
}
