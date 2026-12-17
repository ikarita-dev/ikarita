// A snapshot whose words, labels, descriptions and facts hold HTML (14e,
// "Tests", 2): the shared page must draw each of them as text.

const IMAGE = '<img src=x onerror=alert(1)>';
const SCRIPT = '<script>alert(1)</script>';

// The text of a snapshot with HTML in the word, the label and the summary of the
// description of each part, and in the value of each of its facts.
function hostileSnapshot(text) {
  const snapshot = JSON.parse(text);
  for (const part of snapshot.now.parts) {
    part.word = `${IMAGE} ${part.word}`;
    part.label = `${IMAGE} ${part.label}`;
    if (part.description) part.description.summary = `${SCRIPT} ${part.description.summary || ''}`;
    part.facts = part.facts.map((fact) => ({ ...fact, value: IMAGE }));
  }
  return `${JSON.stringify(snapshot)}\n`;
}

module.exports = { hostileSnapshot, IMAGE, SCRIPT };
