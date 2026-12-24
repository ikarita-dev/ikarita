/* ikarita 0.1.0-alpha.22 (https://github.com/ikarita-dev/ikarita): the site of ikarita. Its text, its script and its style have the licence MIT OR Apache-2.0; its two fonts have the licence OFL-1.1 (/site/fonts/). */
// The script of the site (D180). Each page works without it; it adds the
// Copy buttons, the tabs of the live map, and the start place of a picture
// that moves sideways on a phone. It writes no HTML (14e, "Safety").

// The live map of the home page starts on the dark ground with its tree
// hidden. The map reads both from the storage of this origin, which the
// shared maps of this visitor also read; so the script sets them only
// until the frame has loaded, then gives back the values of the visitor.
// This line runs in <head>, before the frame is read.
(function () {
  if (location.pathname !== '/') return;
  const keys = { 'ikarita.ground': 'ink', 'ikarita.tree': 'hidden' };
  let kept = null;
  try {
    kept = {};
    for (const [key, value] of Object.entries(keys)) {
      kept[key] = localStorage.getItem(key);
      localStorage.setItem(key, value);
    }
  } catch (error) {
    return;
  }
  const giveBack = () => {
    try {
      for (const [key, value] of Object.entries(kept)) {
        if (value === null) localStorage.removeItem(key);
        else localStorage.setItem(key, value);
      }
    } catch (error) {
      // A private window: nothing was kept.
    }
  };
  document.addEventListener('DOMContentLoaded', () => {
    const frame = document.querySelector('.frame iframe');
    if (frame) frame.addEventListener('load', giveBack, { once: true });
    else giveBack();
  });
})();

// On a phone, a picture that moves sideways starts at its part of the map.
function panStart(scope) {
  for (const pan of scope.querySelectorAll('.pan')) {
    const start = Number(pan.dataset.panStart || 0);
    if (pan.scrollWidth > pan.clientWidth) pan.scrollLeft = Math.round(pan.scrollWidth * start);
  }
}

// The Copy buttons: hidden without the script, so a command is plain text.
function wireCopy() {
  for (const button of document.querySelectorAll('.copy')) {
    button.hidden = false;
    let timer = null;
    button.addEventListener('click', () => {
      const done = (words, mark) => {
        button.textContent = words;
        button.toggleAttribute('data-done', mark);
        clearTimeout(timer);
        timer = setTimeout(() => { button.textContent = 'Copy'; button.removeAttribute('data-done'); }, 1800);
      };
      const written = navigator.clipboard ? navigator.clipboard.writeText(button.dataset.copy) : Promise.reject();
      written.then(() => done('Copied', true), () => done('Select it', false));
    });
  }
}

// Shows a position in the live map. The map moves to show a selected box
// beside its card, and then it does not fit the next view by itself (D171).
// So each tab first fits the map, and shows what a new load shows.
function showPosition(frame, position) {
  if (!frame || !frame.contentWindow) return;
  const fit = frame.contentDocument && frame.contentDocument.getElementById('fit');
  if (fit) fit.click();
  frame.contentWindow.location.hash = position;
}

// The tabs of the home page: each sets the position of the live map, and
// on a phone shows the picture of the same view. The arrow keys move
// between the tabs.
function wireTabs() {
  const tabs = [...document.querySelectorAll('[role="tab"][data-position]')];
  if (!tabs.length) return;
  const frame = document.querySelector('.frame iframe');
  const select = (tab, focus) => {
    for (const other of tabs) {
      const on = other === tab;
      other.setAttribute('aria-selected', String(on));
      other.tabIndex = on ? 0 : -1;
      document.getElementById(other.getAttribute('aria-controls')).hidden = !on;
    }
    panStart(document.getElementById(tab.getAttribute('aria-controls')));
    showPosition(frame, tab.dataset.position);
    if (focus) tab.focus();
  };
  tabs.forEach((tab, at) => {
    tab.addEventListener('click', () => select(tab, false));
    tab.addEventListener('keydown', (event) => {
      const step = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
      const to = { Home: 0, End: tabs.length - 1 }[event.key];
      if (step === undefined && to === undefined) return;
      event.preventDefault();
      select(tabs[to === undefined ? (at + step + tabs.length) % tabs.length : to], true);
    });
  });
}

document.addEventListener('DOMContentLoaded', () => {
  wireCopy();
  wireTabs();
  panStart(document);
});
