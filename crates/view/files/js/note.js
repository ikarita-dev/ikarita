// The note under the bar (12a): the snapshot line, the summary of the
// change view, and the impact help. Hidden with no item.

function utcMinute(text) {
  return `${text.slice(0, 10)} ${text.slice(11, 16)} UTC`;
}

// In a shared page with the stop date from the service (14e, D89).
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

// Four counts, then the words of the compared point (12c, D99).
function changeSummary(data, levelChange) {
  const words = element('span', 'compared', comparedWords(data.compared, data.uncommitted));
  const title = comparedTitle(data.compared);
  if (title) words.title = title;
  if (!levelChange) return element('span', 'summary-line', words);
  const counts = element('span', 'tallies', SUMMARY.map((key) => countNode(levelChange.counts, key, levelChange.counts[key] ? 'tally ' : 'tally zero ')));
  counts.title = 'The parts in this picture, by mark';
  return element('span', 'summary-line', [counts, words]);
}

// The sentence of the impact view (12c, D187).
function impactLine(label, { usedBy, uses, inside }, routes) {
  const sign = (cls, text) => element('span', `impact-sign ${cls}`, text, { 'aria-hidden': 'true' });
  const name = element('strong', null, label);
  const [users, needs] = [usedBy, uses].map((walk) => {
    const depths = [...walk].filter(([name]) => !inside(name)).map(([, depth]) => depth);
    const direct = depths.filter((depth) => depth === 1).length;
    return { direct, more: depths.length - direct };
  });
  return element('span', 'impact-line', [
    users.direct ? [sign('i-usedby', '▲'), ' If you change ', name, `, ${plural(users.direct, 'part that uses it', 'parts that use it')} may break${users.more ? `, and ${users.more} more through them` : ''}.`]
      // The routes reach a file of templates or SQL, and no part does.
      : routes ? [sign('i-usedby', '▲'), ` ${routes.replace(/approximate$/, '$& routes')} can use a file of `, name, '.'] : ['Nothing on the map uses ', name, '.'],
    needs.direct ? [' ', sign('i-uses', '▼'), ` It uses ${plural(needs.direct, 'part')}.`] : ' It uses no other part on the map.',
  ]);
}

// With the files not read (D1013) and the notices (12f).
function showNote(node, data, change, state, notices, impact, label, routes) {
  const { view, sel } = state;
  const help = (text) => element('span', 'help', text);
  node.replaceChildren();
  append(node, [
    data.mode !== 'local' && snapshotLine(data),
    view === 'change' && changeSummary(data, change ? change.level(state.open) : null),
    view === 'impact' && sel === null && help('Select a part to see what can break if you change it.'),
    view === 'impact' && impact && impactLine(label, impact, routes),
    view !== 'impact' && byId('map').matches('.many-lines') && help('Select a part to see its lines.'),
    // An agent opened it, and no server sends the list of commits (23c).
    view === 'change' && data.mode === 'local' && !data.served && help('This page has no list of commits. Run {{NAME}} open in a terminal to see it.'),
    notices.concat(data.unread?.[view] || []).map((text) => element('span', 'notice', text)),
  ]);
  node.hidden = !node.firstChild;
}
