// The page: the state (the view, the open part and the selected part),
// the actions of the reader, and the start. The card, the tree, the path
// and the position come in later files; the state is the seam for them.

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
  const change = readChange(data);
  // The parts that a box can show: the parts of now and the removed parts.
  const drawn = new Map(parts);
  for (const part of change ? change.removedParts : []) drawn.set(part.name, part);
  const levels = new Map();
  for (const level of data.levels) levels.set(level.open === null ? '' : level.open, level);
  const stage = document.getElementById('stage');
  const svg = document.getElementById('map');
  const title = document.getElementById('title');
  const facts = document.getElementById('facts');
  const note = document.getElementById('note');
  const legend = document.getElementById('legend');
  const legendButton = makeLegendButton(legend, () => showLegendFor());
  const camera = makeCamera(stage, svg, document.getElementById('percent'));
  const state = { view: 'structure', open: data.homeOpen, sel: null };

  const levelOf = (open) => levels.get(open === null ? '' : open);

  function showLegendFor() {
    if (!legend.hidden) showLegend(legend, data, state.view, state.open !== null);
  }

  // The marks that depend on the selected part: the impact view, the look
  // of the selection and the note.
  function showSelected() {
    if (state.view === 'impact') {
      paintImpact(svg, state.sel === null ? null : impactMarks(levelOf(state.open), state.sel));
    }
    showSelection(svg, state.sel, state.view !== 'impact');
    showNote(note, data, change, state);
  }

  function select(name) {
    state.sel = name;
    showSelected();
  }

  function draw(entering) {
    const level = levelOf(state.open);
    const focused = document.activeElement && document.activeElement.closest
      ? document.activeElement.closest('.box') : null;
    const focusedPart = focused ? focused.dataset.part : null;
    drawLevel(svg, {
      level, parts: drawn, levels, relations: data.now.relations, view: state.view, open: openPart,
    }, entering);
    // A part that the view does not show is not selected (12f).
    if (state.sel !== null && boxesOf(svg, state.sel).length === 0) state.sel = null;
    if (state.view === 'change') {
      paintChange(svg, changeMarks(change, level, parts, levels), frameOf(level.places, true));
    }
    showTitle(title, data, level);
    showFacts(facts, data, level, parts, legendButton);
    showLegendFor();
    showSelected();
    camera.setPicture(level.places.width, level.places.height);
    if (focusedPart !== null) {
      const again = boxesOf(svg, focusedPart)[0];
      if (again) again.focus();
    }
  }

  // Shows a view: the same places, with the marks of the view (D38).
  function showView(view) {
    if (view === state.view) return;
    state.view = view;
    showTabs(view);
    draw(false);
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

  // Escape: the legend panel goes first, then the selection, then the
  // open part goes up one level, to its parent or to level 1 (12f, "The
  // keys").
  function escape() {
    if (!legend.hidden) {
      legendButton.click();
      return;
    }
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
  // A new size of the window fits the picture again; a new size of the
  // stage alone keeps the scale and the place of the picture (12b).
  window.addEventListener('resize', () => camera.fit());
  new ResizeObserver(() => camera.follow()).observe(stage);

  startTabs(showView);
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
