// The button `Share position` and its tip (12f, "Share position"; D168).
// The tip hides after 6 seconds: the one timer of the page.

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
    // The mode `local` copies the position, and the tip says how to send
    // a link: `share` with the position, or with none at home (12f).
    let done = [element('strong', null, 'Position copied.'), ' This is not a link: only this position is copied.'];
    let failed = [element('div', null, 'The browser did not copy the position. Copy it from here.'), code(copied)];
    let rest = [element('div', 'tip-line', 'To send a link, run:'), code(text === '' ? '{{NAME}} share' : `{{NAME}} share '${text}'`)];
    // The modes `file` and `shared` copy the complete address (12f); in a
    // shared page it has the key (14e, "Share position").
    const link = mode === 'file' || mode === 'shared';
    if (link) {
      copied = fullAddress(text);
      const who = mode === 'shared'
        ? ' Each person who has this link can open the map.'
        : ' Each person who can open this page opens it at this position.';
      done = [element('strong', null, 'Link copied.'), who];
      failed = [element('div', null, 'The browser did not copy the link. Copy it from here.'), code(copied)];
      rest = [];
    }
    const written = navigator.clipboard ? navigator.clipboard.writeText(copied) : Promise.reject();
    written.then(() => show([...done, ...rest]), () => show([...failed, ...rest]));
  });
}
