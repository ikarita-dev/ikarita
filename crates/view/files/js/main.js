// The page: the state (the open part and the selected part), the actions
// of the reader, and the start. The views of the change and of the
// impact, the card, the tree, the path and the position come in later
// files; the state is the seam for them.

const STORAGE_KEY = '{{NAME}}.ground';

// The switch of the ground (12g): it sets `data-ground` and keeps the
// choice; a browser with no `localStorage` still switches.
function startGround() {
  const root = document.documentElement;
  const buttons = [...document.querySelectorAll('#ground button')];
  const show = () => {
    for (const button of buttons) {
      button.setAttribute('aria-pressed', button.dataset.ground === root.dataset.ground ? 'true' : 'false');
    }
  };
  for (const button of buttons) {
    button.addEventListener('click', () => {
      root.dataset.ground = button.dataset.ground;
      try {
        localStorage.setItem(STORAGE_KEY, button.dataset.ground);
      } catch (error) {
        // A private window: the choice is not kept.
      }
      show();
    });
  }
  show();
}

function startMap(data) {
  document.title = `{{NAME}} — ${data.repository}`;
  const parts = new Map();
  for (const part of data.now.parts) parts.set(part.name, part);
  const levels = new Map();
  for (const level of data.levels) levels.set(level.open === null ? '' : level.open, level);
  const stage = document.getElementById('stage');
  const svg = document.getElementById('map');
  const title = document.getElementById('title');
  const facts = document.getElementById('facts');
  const camera = makeCamera(stage, svg, document.getElementById('percent'));
  const state = { open: data.homeOpen, sel: null };

  const levelOf = (open) => levels.get(open === null ? '' : open);

  function select(name) {
    state.sel = name;
    showSelection(svg, name);
  }

  function draw(entering) {
    const level = levelOf(state.open);
    const focused = document.activeElement && document.activeElement.closest
      ? document.activeElement.closest('.box') : null;
    const focusedPart = focused ? focused.dataset.part : null;
    drawLevel(svg, { level, parts, levels, open: openPart }, entering);
    showTitle(title, data, level);
    showFacts(facts, data, level, parts);
    showSelection(svg, state.sel);
    camera.setPicture(level.places.width, level.places.height);
    if (focusedPart !== null) {
      const again = boxesOf(svg, focusedPart)[0];
      if (again) again.focus();
    }
  }

  // Opens a part that has a level: the new level comes in and is fitted.
  function openPart(name) {
    const open = name === undefined ? null : name;
    if (!levelOf(open)) return;
    state.open = open;
    state.sel = null;
    draw(true);
    camera.fit();
  }

  function home() {
    openPart(data.homeOpen);
  }

  // Escape: the selection goes first, then the open part goes up one
  // level, to its parent or to level 1 (12f, "The keys").
  function escape() {
    if (state.sel !== null) {
      select(null);
      return;
    }
    if (state.open === null) return;
    const open = parts.get(state.open);
    const parent = open ? open.parent : null;
    const before = state.open;
    openPart(parent !== null && levelOf(parent) ? parent : null);
    const again = boxesOf(svg, before)[0];
    if (again) again.focus();
  }

  svg.addEventListener('click', (event) => {
    const box = event.target.closest('.box');
    if (box) select(state.sel === box.dataset.part ? null : box.dataset.part);
  });
  svg.addEventListener('keydown', (event) => {
    const box = event.target.closest('.box');
    if (box && (event.key === 'Enter' || event.key === ' ')) {
      event.preventDefault();
      select(state.sel === box.dataset.part ? null : box.dataset.part);
    }
  });
  const light = (on) => (event) => {
    const box = event.target.closest && event.target.closest('.box');
    if (box && !(event.relatedTarget && box.contains(event.relatedTarget))) {
      lightPart(svg, box.dataset.part, on);
    }
  };
  svg.addEventListener('mouseover', light(true));
  svg.addEventListener('mouseout', light(false));
  svg.addEventListener('focusin', light(true));
  svg.addEventListener('focusout', light(false));
  followDrag(svg, camera, () => select(null));
  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape') escape();
  });
  document.getElementById('home').addEventListener('click', (event) => {
    event.preventDefault();
    home();
  });
  document.getElementById('smaller').addEventListener('click', () => camera.scaleAtCentre(0.8));
  document.getElementById('larger').addEventListener('click', () => camera.scaleAtCentre(1.25));
  document.getElementById('fit').addEventListener('click', () => camera.fit());
  new ResizeObserver(() => camera.fit()).observe(stage);

  showNote(document.getElementById('note'), data);
  svg.hidden = false;
  document.getElementById('size').hidden = false;
  draw(false);
  camera.fit();
}

startGround();
const data = readData();
if (data === null) {
  showError('The data in this page cannot be read. Run "{{NAME}} open" again.');
} else {
  startMap(data);
}
