// What lies over the picture (12a): the title of level 1 and the line of
// facts with the button `Legend`.

// The title of level 1; inside an open part there is no title.
function showTitle(node, data, level) {
  node.replaceChildren();
  node.hidden = level.data.open !== null;
  if (node.hidden) return;
  const count = level.data.facts.parts;
  append(node, [
    element('span', 'repository', data.repository),
    element('span', 'count-of-parts', `· ${plural(count, 'part', 'parts')}`),
  ]);
}

// The line of facts: the counts of now of the level, and the parts with no
// description when there is one (D52). What the map did not look for is
// on the card of a part and in the guide (D186).
function showFacts(node, level, parts, button, notRead) {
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
      return part && isCode(part);
    }).length;
    earth = code === 1
      ? '1 of 1 part has no description in the code'
      : `${facts.noDescription} of ${code} parts have no description in the code`;
  }
  // The languages that no reader reads, on the first picture (D209).
  if (level.data.open === null && notRead.length > 0) {
    items.push(`not read: ${notRead.map((item) => `${item.language} ${plural(item.files, 'file', 'files')}`).join(', ')}`);
  }
  const all = [...items, earth].filter((item) => item !== null);
  const text = element('span', 'facts-text');
  all.forEach((item, index) => {
    if (index > 0) append(text, ' · ');
    append(text, item === earth ? element('span', 'earth', item) : item);
  });
  text.title = all.join(' · ');
  node.replaceChildren(text, button);
  node.hidden = false;
}
