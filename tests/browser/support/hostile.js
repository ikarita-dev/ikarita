// A snapshot whose words, labels, descriptions and facts hold HTML (14e,
// "Tests", 2): the shared page must draw each of them as text.

const IMAGE = '<img src=x onerror=alert(1)>';
const SCRIPT = '<script>alert(1)</script>';

// The text of a snapshot with HTML in the word, the label and the summary of the
// description of each part, in the value of each of its facts, and in the
// label of each folder.
function hostileSnapshot(text) {
  const snapshot = JSON.parse(text);
  for (const part of snapshot.now.parts) {
    part.word = `${IMAGE} ${part.word}`;
    part.label = `${IMAGE} ${part.label}`;
    if (part.description) part.description.summary = `${SCRIPT} ${part.description.summary || ''}`;
    part.facts = part.facts.map((fact) => ({ ...fact, value: IMAGE }));
  }
  // The label of a folder (20a) is drawn as text too.
  for (const folder of snapshot.folders) folder.label = `${IMAGE} ${folder.label}`;
  return `${JSON.stringify(snapshot)}\n`;
}

module.exports = { hostileSnapshot, IMAGE, SCRIPT };
