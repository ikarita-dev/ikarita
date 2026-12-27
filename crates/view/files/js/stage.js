// What lies over the picture (12a): the line of facts with the button
// `Legend`.

// The line of facts: the counts of the level, and the parts with no
// description (D52).
function showFacts(node, level, buttons, notRead, parts) {
  const facts = level.data.facts;
  // The same count as the head and as `N parts`: each box of the frame,
  // a folder and a data store too (D269), not a folder of files (D503).
  const folders = level.data.parts.filter((name) => hasFiles(parts.get(name))).length;
  const items = [...(level.places.flow ? [level.places.flow.summary] : [
    plural(facts.parts, 'part'),
    plural(facts.relations, 'relation'),
    facts.outside > 0 && plural(facts.outside, 'related part outside', 'related parts outside'),
    facts.noDescription > 0 && `${facts.noDescription} of ${plural(facts.parts - folders, 'part')} ${facts.noDescription === 1 ? 'has' : 'have'} no description`,
  ]),
    // The languages that no reader reads, on the first picture (D209).
    notRead.length > 0 && `not read: ${notRead.map((item) => `${item.language} ${plural(item.files, 'file')}`).join(', ')}`,
  ].filter(Boolean).join(' · ');
  const text = element('span', 'facts-text', items, { title: items });
  node.replaceChildren(text, ...buttons);
  node.hidden = false;
}
