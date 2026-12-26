// The ages of the descriptions in the page of the local server (13b). The
// page starts without the ones that git must still give: the card asks for
// the one of its part, and the button Share asks for all.

// After this time, the page says that it waits.
const WAIT_WORDS = 700;
const key = () => document.querySelector('meta[name="{{NAME}}-key"]').content;
const ask = (path) => fetch(path, { headers: { 'X-{{NAME}}-Key': key() } });
const asked = new Map();

// The age of one part, asked one time: null for a part with no age, and
// `unknown` when the server stopped.
function ageOf(name, ages) {
  if (!asked.has(name)) {
    asked.set(name, ask(`/age/${encodeURIComponent(name)}`).then((answer) => (answer.ok ? answer.json() : null)).then((age) => {
      if (age) ages.set(name, age);
      return age;
    }).catch(() => {
      asked.delete(name);
      return { state: 'unknown' };
    }));
  }
  return asked.get(name);
}

// The place of the line in the card; `line` makes the line from an age.
globalThis.{{NAME}}Age = ({ name, description }, ages, line) => {
  // Only a text of the code has an age.
  if (description.descriptionFile || !(description.docComment || description.manifestDescription)) return null;
  const node = document.createElement('p');
  node.className = 'age age-waits';
  const wait = setTimeout(() => { node.textContent = 'Asking git when this description last changed…'; }, WAIT_WORDS);
  ageOf(name, ages).then((age) => {
    clearTimeout(wait);
    if (age) node.replaceWith(line(age));
    else node.remove();
  });
  return node;
};

// All ages, for a shared map; `show` writes the message of the button.
globalThis.{{NAME}}Ages = async (show) => {
  const wait = setTimeout(() => show(['Asking git when each description last changed. A large map can take a minute…']), WAIT_WORDS);
  try {
    const answer = await ask('/ages');
    if (!answer.ok) throw new Error('stopped');
    return await answer.json();
  } catch (error) {
    // The button has the words for a server that stopped.
    throw new Error('stopped');
  } finally {
    clearTimeout(wait);
  }
};
