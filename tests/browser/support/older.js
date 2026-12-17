// A snapshot of version 2 with map data of format 1, as a share of 0.1.0-alpha.2 to alpha.4 holds it
// (02c, "The version field"; D84): each part has its kind, and no role, no
// form and no word. The stable name starts with the kind (02d).

function formatOne(text) {
  const snapshot = JSON.parse(text);
  const older = ({ role, form, word, name, ...rest }) => ({ name, kind: name.split(':')[0], ...rest });
  snapshot.snapshot = 2;
  snapshot.now.format = 1;
  snapshot.now.parts = snapshot.now.parts.map(older);
  if (snapshot.change) snapshot.change.removedParts = snapshot.change.removedParts.map(older);
  return `${JSON.stringify(snapshot)}\n`;
}

module.exports = { formatOne };
