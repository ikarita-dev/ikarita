// What lies over the picture (12a): the line of facts with the button
// `Legend`.

// The line of facts: the counts of the level, and the parts with no
// description (D52).
function showFacts(node, level, buttons, notRead, parts) {
  const facts = level.data.facts;
  const items = [
    plural(facts.parts, 'part', 'parts'),
    plural(facts.relations, 'relation', 'relations'),
  ];
  if (facts.outside > 0) {
    items.push(plural(facts.outside, 'related part outside', 'related parts outside'));
  }
  let earth = null;
  // The same count as the head and as `N parts`: each box of the frame,
  // a folder and a data store too (D269), but no folder of files (D503).
  if (facts.noDescription > 0) {
    const folders = level.data.parts.filter((name) => parts.has(name) && hasFiles(parts.get(name))).length;
    earth = `${facts.noDescription} of ${plural(facts.parts - folders, 'part', 'parts')} ${facts.noDescription === 1 ? 'has' : 'have'} no description in the code`;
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
  node.replaceChildren(text, ...buttons.filter(Boolean));
  node.hidden = false;
}
