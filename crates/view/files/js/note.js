// The note under the bar (12a): the snapshot line, the summary of the
// change view, and the impact help. Hidden with no item. The lines of the
// two views are in `paint.js`.

const utcMinute = (text) => `${text.slice(0, 10)} ${text.slice(11, 16)} UTC`;

// In a shared page with the stop date from the service (14e, D89).
function snapshotLine(data) {
  let commit = 'no commit yet';
  if (data.commit) {
    commit = `commit ${data.commit.id.slice(0, 7)}`;
    if (data.uncommitted) commit += ', with changes that are not committed';
  }
  const shared = data.mode === 'shared';
  const stops = shared && data.stops ? ` · this link stops on ${utcMinute(data.stops)}` : '';
  return span('snapshot', [
    strong(shared ? 'Shared snapshot' : 'Snapshot'),
    ` · ${commit} · made ${utcMinute(data.made)}${stops}`,
  ]);
}

// With the files not read (D1013) and the notices (12f).
function showNote(node, data, change, state, notices, impact, label, routes) {
  const { view, sel } = state;
  const help = (text) => span('help', text);
  node.replaceChildren();
  append(node, [
    data.mode !== 'local' && snapshotLine(data),
    view === 'change' && changeSummary(data, change?.level(state.open)),
    view === 'impact' && sel === null && help('Select a part to see what can break if you change it.'),
    view === 'impact' && impact && impactLine(label, impact, routes),
    view !== 'impact' && byId('map').matches('.many-lines') && help('Select a part to see its lines.'),
    // An agent opened it, and no server sends the list of commits (23c).
    view === 'change' && data.mode === 'local' && !data.served && help('This page has no list of commits. Run {{NAME}} open in a terminal to see it.'),
    notices.concat(data.unread?.[view] || []).map((text) => span('notice', text)),
  ]);
  node.hidden = !node.firstChild;
}
