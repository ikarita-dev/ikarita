/* ikarita 0.1.0-alpha.66 (https://github.com/ikarita-dev/ikarita): the site of ikarita. Its text, its script and its style have the licence MIT OR Apache-2.0; its two fonts have the licence OFL-1.1 (/site/fonts/). */
// The script of the site (D180). Each page works without it; it adds the
// Copy buttons, the tabs of the live map, and the start place of a picture
// that moves sideways on a phone. It writes no HTML (14e, "Safety").

// With this class the page shows the live map and the switch of the example
// apps. Without the script it shows a picture of the first map.
document.documentElement.classList.add('js');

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

// The live map starts on the dark ground with its tree hidden. The map reads
// both from the storage of this origin, which the shared maps of this
// visitor also read; so the script sets them only until the frame has
// loaded, then gives back the values of the visitor.
function loadMap(frame, address) {
  const keys = { 'ikarita.ground': 'ink', 'ikarita.tree': 'hidden' };
  const kept = {};
  try {
    for (const [key, value] of Object.entries(keys)) {
      kept[key] = localStorage.getItem(key);
      localStorage.setItem(key, value);
    }
  } catch (error) {
    // A private window: the map takes its own start.
  }
  frame.addEventListener('load', () => {
    try {
      for (const [key, value] of Object.entries(kept)) {
        if (value === null) localStorage.removeItem(key);
        else localStorage.setItem(key, value);
      }
    } catch (error) {
      // A private window: nothing was kept.
    }
  }, { once: true });
  // No step in the history: Back leaves the page.
  frame.contentWindow.location.replace(address);
}

// The example apps: the address of the live map of each one.
const APPS = { next: ['/example', 'Next.js'], rails: ['/example/rails', 'Rails'] };

// The arrow keys, Home and End move between the tabs of one list.
function arrowKeys(tabs, choose) {
  tabs.forEach((own, at) => own.addEventListener('keydown', (event) => {
    const step = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
    const to = { Home: 0, End: tabs.length - 1 }[event.key];
    if (step === undefined && to === undefined) return;
    event.preventDefault();
    const next = tabs[to === undefined ? (at + step + tabs.length) % tabs.length : to];
    choose(next);
    next.focus();
  }));
}

// The page Start: the two ways to install, one open at a time. A link to a
// place inside a way, for example #terminal, opens it. Without the script
// the page shows both.
function wireWays() {
  const tabs = [...document.querySelectorAll('.ways [role="tab"]')];
  if (!tabs.length) return;
  const way = (tab) => document.getElementById(tab.getAttribute('aria-controls'));
  const show = (tab) => tabs.forEach((other) => {
    other.setAttribute('aria-selected', String(other === tab));
    other.tabIndex = other === tab ? 0 : -1;
    way(other).hidden = other !== tab;
  });
  const follow = () => {
    const name = location.hash.slice(1);
    const place = name && document.getElementById(name);
    const tab = place && tabs.find((one) => way(one).contains(place));
    if (!tab) return;
    show(tab);
    (place.offsetParent ? place : way(tab)).scrollIntoView();
  };
  tabs.forEach((tab) => tab.addEventListener('click', () => show(tab)));
  arrowKeys(tabs, show);
  addEventListener('hashchange', follow);
  show(tabs[0]);
  follow();
}

// The home page: the tabs say what the map shows, and the switch says in
// which app. One live map is loaded at a time, and none in a narrow window,
// which shows a picture of the same view.
function wireMap() {
  const tabs = [...document.querySelectorAll('[role="tab"][data-next]')];
  const frame = document.querySelector('.frame iframe');
  if (!tabs.length || !frame) return;
  const wide = matchMedia('(min-width: 1080px)');
  const caption = document.querySelector('.caption');
  const title = frame.title.replace(APPS.next[1], '');
  let [app, tab, loaded] = ['next', tabs[0], null];
  const show = () => {
    for (const other of tabs) {
      const on = other === tab;
      other.setAttribute('aria-selected', String(on));
      other.tabIndex = on ? 0 : -1;
      document.getElementById(other.getAttribute('aria-controls')).hidden = !on;
    }
    for (const shot of document.querySelectorAll('.map .small')) {
      shot.hidden = shot.dataset.app !== app || shot.dataset.tab !== tab.id;
      if (!shot.hidden) panStart(shot.parentNode);
    }
    const [address, name] = APPS[app];
    caption.querySelector('.app-name').textContent = name;
    caption.querySelector('a').href = address;
    // The code of the other app is in no repository of its own.
    caption.querySelector('.code').hidden = app !== 'next';
    frame.title = title + name;
    if (!wide.matches) return;
    const position = tab.dataset[app];
    if (loaded !== app) {
      loadMap(frame, `${address}#${position}`);
      loaded = app;
      return;
    }
    // The map moves to show a selected box beside its card, and then it does
    // not fit the next view by itself (D171): so each tab first fits it.
    const fit = frame.contentDocument && frame.contentDocument.getElementById('fit');
    if (fit) fit.click();
    // No step in the history. An empty position would scroll the page to
    // the frame, so each tab names its view.
    frame.contentWindow.location.replace(`${address}#${position}`);
  };
  const choose = (own) => { tab = own; show(); };
  tabs.forEach((own) => own.addEventListener('click', () => choose(own)));
  arrowKeys(tabs, choose);
  for (const choice of document.querySelectorAll('.same-app input')) {
    // Firefox keeps a choice after a reload.
    if (choice.checked) app = choice.value;
    choice.addEventListener('change', () => { app = choice.value; show(); });
  }
  // WebKit drops the ring of the focus when an arrow key changes the choice.
  const group = document.querySelector('.same-app');
  group.addEventListener('keydown', () => { group.dataset.keys = ''; });
  group.addEventListener('pointerdown', () => { delete group.dataset.keys; });
  wide.addEventListener('change', show);
  show();
}

// The menu of the Docs can be higher than the window: it starts at the
// place of its page.
function showPlace() {
  const here = document.querySelector('.g-menu-docs [aria-current="page"]');
  if (!here) return;
  const menu = here.closest('.g-menu-docs');
  menu.addEventListener('scroll', () => menu.classList.toggle('is-moved', menu.scrollTop > 0));
  const [own, frame] = [here.getBoundingClientRect(), menu.getBoundingClientRect()];
  const seen = Math.min(frame.bottom, window.innerHeight);
  if (own.bottom > seen - 64) menu.scrollTop = own.top - (frame.top + seen) / 2;
}

// The menu of a narrow window closes with Escape, with a tap outside, and
// with a link, because some links lead to a place of the same page.
function wireMenu() {
  const menu = document.querySelector('.menu');
  if (!menu) return;
  const summary = menu.querySelector('summary');
  document.addEventListener('keydown', (event) => {
    if (event.key !== 'Escape' || !menu.open) return;
    if (menu.contains(document.activeElement)) summary.focus();
    menu.open = false;
  });
  document.addEventListener('click', (event) => {
    if (!menu.contains(event.target) || event.target.closest('li a')) menu.open = false;
  });
}

// A page that moved has a link for each of its old sections: an address
// with a section opens the new place at once.
function openMoved() {
  const id = location.hash.slice(1);
  const link = id && document.querySelector(`.g-moved > #${CSS.escape(id)} > a`);
  if (link) location.replace(link.href);
}

document.addEventListener('DOMContentLoaded', () => {
  openMoved();
  showPlace();
  wireMenu();
  wireCopy();
  wireMap();
  wireWays();
  panStart(document);
});
