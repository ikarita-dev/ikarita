// The view tabs of the bar (12a, "The bar"; 12f, "Accessibility") and the
// button `Legend` of the line of facts (12a, "The line of facts").

// Marks the chosen tab.
function showTabs(view) {
  for (const tab of document.querySelectorAll('#views [role="tab"]')) {
    tab.setAttribute('aria-selected', tab.dataset.view === view ? 'true' : 'false');
  }
}

// Each tab shows its view.
function startTabs(show) {
  for (const tab of document.querySelectorAll('#views [role="tab"]')) {
    tab.addEventListener('click', () => show(tab.dataset.view));
  }
}

// The button `Legend`: it shows or hides the panel; `draw` draws the
// panel when it shows.
function makeLegendButton(panel, draw) {
  const button = element('button', 'tool legend-button', 'Legend');
  button.type = 'button';
  button.setAttribute('aria-controls', panel.id);
  button.setAttribute('aria-expanded', 'false');
  button.addEventListener('click', () => {
    panel.hidden = !panel.hidden;
    button.setAttribute('aria-expanded', panel.hidden ? 'false' : 'true');
    draw();
  });
  return button;
}
