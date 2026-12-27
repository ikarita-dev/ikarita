// The view tabs of the bar (12a, "The bar"; 12f, "Accessibility") and the
// button `Legend` of the line of facts (12a, "The line of facts").

const tabs = () => nodes(document, '#views [role="tab"]');

function showTabs(view) {
  for (const tab of tabs()) tab.setAttribute('aria-selected', tab.dataset.view === view);
}

function startTabs(show) {
  for (const tab of tabs()) on(tab, 'click', () => show(tab.dataset.view));
}

// `draw` draws the panel when it shows. The focus never stays in a panel that
// does not show.
function makeLegendButton(panel, draw) {
  const button = actionButton('tool legend-button', 'Legend', () => {
    if (panel.contains(document.activeElement)) button.focus();
    panel.hidden = !panel.hidden;
    button.setAttribute('aria-expanded', !panel.hidden);
    draw();
  }, { 'aria-controls': panel.id, 'aria-expanded': 'false' });
  // A small mark when the committed map is older (D497).
  if (olderMap()) {
    button.classList.add('older');
    button.title = 'The map files in docs/{{NAME}}/ are older than {{NAME}} {{VERSION}}';
  }
  return button;
}

// The switch of the ground (12g): `data-ground`, kept when the browser can.
function startGround() {
  const root = document.documentElement;
  const buttons = nodes(document, '#ground button');
  const show = () => buttons.forEach((button) => button.setAttribute('aria-pressed', button.dataset.ground === root.dataset.ground));
  for (const button of buttons) {
    on(button, 'click', () => {
      root.dataset.ground = button.dataset.ground;
      keep('{{NAME}}.ground', button.dataset.ground);
      show();
    });
  }
  show();
}
