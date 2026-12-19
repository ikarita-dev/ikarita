// The view tabs of the bar (12a, "The bar"; 12f, "Accessibility") and the
// button `Legend` of the line of facts (12a, "The line of facts").

const tabs = () => document.querySelectorAll('#views [role="tab"]');

function showTabs(view) {
  for (const tab of tabs()) tab.setAttribute('aria-selected', tab.dataset.view === view ? 'true' : 'false');
}

function startTabs(show) {
  for (const tab of tabs()) tab.addEventListener('click', () => show(tab.dataset.view));
}

// The button `Legend`: it shows or hides the panel; `draw` draws the
// panel when it shows.
function makeLegendButton(panel, draw) {
  const button = actionButton('tool legend-button', 'Legend', () => {
    panel.hidden = !panel.hidden;
    button.setAttribute('aria-expanded', panel.hidden ? 'false' : 'true');
    draw();
  }, { 'aria-controls': panel.id, 'aria-expanded': 'false' });
  return button;
}
