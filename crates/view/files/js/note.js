// The note under the bar (12a, "The note"): the line of a snapshot in
// the modes `file` and `shared`, the summary of the change view with the words of the
// compared point, and the help or the sentence of the impact view. It is
// hidden when it has no item.

// A date and time of a snapshot in UTC, to the minute.
function utcMinute(text) {
  return `${text.slice(0, 10)} ${text.slice(11, 16)} UTC`;
}

// The line of a snapshot (14e, D89): in a shared page with the stop date
// of the answer of the service.
function snapshotLine(data) {
  let commit = 'no commit yet';
  if (data.commit) {
    commit = `commit ${data.commit.id.slice(0, 7)}`;
    if (data.uncommitted) commit += ', with changes that are not committed';
  }
  const shared = data.mode === 'shared';
  const stops = shared && data.stops ? ` · this link stops on ${utcMinute(data.stops)}` : '';
  return element('span', 'snapshot', [
    element('strong', null, shared ? 'Shared snapshot' : 'Snapshot'),
    ` · ${commit} · made ${utcMinute(data.made)}${stops}`,
  ]);
}

// The summary of the change view (12c, D99): four counts of the level,
// then the words of the compared point. With no change data, only the
// words that say why.
function changeSummary(data, levelChange) {
  const words = element('span', 'compared', comparedWords(data.compared, data.uncommitted));
  const title = comparedTitle(data.compared);
  if (title) words.title = title;
  if (!levelChange) return element('span', 'summary-line', words);
  const counts = element('span', 'tallies', SUMMARY.map(([key, cls, sign, word]) => {
    const n = levelChange.counts[key];
    return element('span', n === 0 ? `tally ${cls} zero` : `tally ${cls}`, `${sign}${n} ${word}`);
  }));
  counts.title = 'The parts in this picture, by mark';
  return element('span', 'summary-line', [counts, words]);
}

// The sentence of the impact view (12c, D187).
function impactLine(label, { usedBy, uses }) {
  const sign = (cls, text) => element('span', `impact-sign ${cls}`, text, { 'aria-hidden': 'true' });
  const name = element('strong', null, label);
  return element('span', 'impact-line', [
    usedBy ? [sign('i-usedby', '▲'), ' If you change ', name, `, ${plural(usedBy, 'part that uses it', 'parts that use it')} may break.`]
      : ['Nothing on the map uses ', name, '.'],
    uses ? [' ', sign('i-uses', '▼'), ` It needs ${plural(uses, 'part', 'parts')}.`] : ' It needs no other part on the map.',
  ]);
}

// Draws the note for the view, the level and the selected part, with the
// notices of a position that the page changed (12f), and the walk of the
// impact view or null.
function showNote(node, data, change, state, notices, impact, label) {
  node.replaceChildren();
  if (data.mode === 'file' || data.mode === 'shared') append(node, snapshotLine(data));
  if (state.view === 'change') {
    append(node, changeSummary(data, change ? change.level(state.open) : null));
  }
  if (state.view === 'impact' && state.sel === null) {
    append(node, element('span', 'help', 'Select a part to see what can break if you change it.'));
  }
  if (state.view === 'impact' && impact) append(node, impactLine(label, impact));
  for (const text of notices) append(node, element('span', 'notice', text));
  node.hidden = node.childNodes.length === 0;
}
