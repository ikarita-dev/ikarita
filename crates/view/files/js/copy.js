// The button `Copy position` and its tip (12f, "Copy position"). The tip
// hides after 6 seconds: the one timer of the page.

function startCopy(button, tip, mode, position) {
  let timer = null;
  const show = (lines) => {
    tip.replaceChildren(...lines);
    tip.hidden = false;
    clearTimeout(timer);
    timer = setTimeout(() => { tip.hidden = true; }, 6000);
  };
  const code = (words) => element('code', 'tip-command', words);
  button.addEventListener('click', () => {
    const text = position();
    let copied = text === '' ? 'view=structure' : text;
    let done = [element('strong', null, 'Position copied.')];
    let failed = [element('div', null, 'The browser did not copy the position. Copy it from here.')];
    let rest = ['To share this place:', code(`{{NAME}} share '${copied}'`), 'To open this place again:', code(`{{NAME}} open '${copied}'`)]
      .map((line) => (typeof line === 'string' ? element('div', null, line) : line));
    // The modes `file` and `shared` copy the complete address (12f); in a
    // shared page it has the key (14e, "Copy position").
    const link = mode === 'file' || mode === 'shared';
    if (link) {
      copied = fullAddress(text);
      const who = mode === 'shared'
        ? ' Each person who has this link can open the map.'
        : ' Each person who can open this page opens it at this position.';
      done = [element('strong', null, 'Link copied.'), who];
      failed = [element('div', null, 'The browser did not copy the link. Copy it from here.')];
      rest = [code(copied)];
    }
    const written = navigator.clipboard ? navigator.clipboard.writeText(copied) : Promise.reject();
    written.then(() => show([...done, ...(link ? [] : rest)]), () => show([...failed, ...rest]));
  });
}
