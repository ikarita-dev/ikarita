// The button `Share position` and its tip in the modes `file` and
// `shared` (12f, "Share position"; D168): it copies the complete address,
// which in a shared page has the key (14e, "Share position"). A local page
// has the button `Share` (sendshare.js). The tip hides after 6 seconds:
// the one timer of the page.

function startCopy(button, tip, mode, position) {
  let timer = null;
  const show = (lines) => {
    tip.replaceChildren(...lines);
    tip.hidden = false;
    clearTimeout(timer);
    timer = setTimeout(() => { tip.hidden = true; }, 6000);
  };
  button.addEventListener('click', () => {
    const copied = fullAddress(position());
    const who = mode === 'shared'
      ? ' Each person who has this link can open the map.'
      : ' Each person who can open this page opens it at this position.';
    const done = [element('strong', null, 'Link copied.'), who];
    const failed = [element('div', null, 'The browser did not copy the link. Copy it from here.'), element('code', 'tip-command', copied)];
    const written = navigator.clipboard ? navigator.clipboard.writeText(copied) : Promise.reject();
    written.then(() => show(done), () => show(failed));
  });
}
