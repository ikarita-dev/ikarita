// What lies over the picture and under the bar (12a): the title of level
// 1, the line of facts, and the note with the line of a snapshot.

// The title of level 1; inside an open part there is no title.
function showTitle(node, data, level) {
  node.replaceChildren();
  node.hidden = level.data.open !== null;
  if (node.hidden) return;
  const count = level.data.facts.parts;
  append(node, [
    element('span', 'repository', data.repository),
    element('span', 'level', `level 1 · ${plural(count, 'part', 'parts')}`),
  ]);
}

// The line of facts: the counts of now of the level, and what the map did
// not look for (D46, D52).
function showFacts(node, data, level, parts) {
  const facts = level.data.facts;
  const items = [
    plural(facts.parts, 'part', 'parts'),
    plural(facts.relations, 'relation', 'relations'),
  ];
  if (facts.outside > 0) {
    items.push(plural(facts.outside, 'related part outside', 'related parts outside'));
  }
  let earth = null;
  if (facts.noDescription > 0) {
    const code = level.data.parts.filter((name) => {
      const part = parts.get(name);
      return part && !isDataStore(part);
    }).length;
    earth = code === 1
      ? '1 of 1 part has no description in the code'
      : `${facts.noDescription} of ${code} parts have no description in the code`;
  }
  const texts = [];
  for (const item of data.now.notLookedFor) {
    if (!texts.includes(item.text)) texts.push(item.text);
  }
  const notLooked = texts.length > 0 ? `The map did not look for ${texts.join(', ')}` : null;
  const all = [...items, earth, notLooked].filter((item) => item !== null);
  const text = element('span', 'facts-text');
  all.forEach((item, index) => {
    if (index > 0) append(text, ' · ');
    append(text, item === earth ? element('span', 'earth', item) : item);
  });
  text.title = all.join(' · ');
  node.replaceChildren(text);
  node.hidden = false;
}

// A date and time of a snapshot in UTC, to the minute.
function utcMinute(text) {
  return `${text.slice(0, 10)} ${text.slice(11, 16)} UTC`;
}

// The note under the bar: in the mode `file`, the line of a snapshot
// (14e, D89). It is hidden when it has no item.
function showNote(node, data) {
  node.replaceChildren();
  if (data.mode === 'file') {
    let commit = 'no commit yet';
    if (data.commit) {
      commit = `commit ${data.commit.id.slice(0, 7)}`;
      if (data.uncommitted) commit += ', with changes that are not committed';
    }
    append(node, element('span', 'snapshot', [
      element('strong', null, 'Snapshot'),
      ` · ${commit} · made ${utcMinute(data.made)}`,
    ]));
  }
  node.hidden = node.childNodes.length === 0;
}
