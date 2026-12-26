// The questions of the page to the local server, and its sign of life (23c):
// a server with no terminal stops some time after its last page closed.

const EACH = 60_000;
let gone = null;

// Asks with the key. Fails when there is no answer; `why` then says it.
globalThis.{{NAME}}Ask = async (path) => {
  if (gone) throw new Error(gone);
  let answer;
  try {
    answer = await fetch(path, { cache: 'no-store', headers: { 'X-{{NAME}}-Key': document.querySelector('meta[name="{{NAME}}-key"]').content } });
  } catch (error) {
    gone = 'The map server stopped. Run {{NAME}} open again';
  }
  // Another map has the port now, with another address.
  if (answer?.status === 403) gone = 'This page is from an older map. Run {{NAME}} open again';
  if (gone) throw new Error(gone);
  if (!answer.ok) throw new Error(`The server answered ${answer.status}.`);
  return answer.status === 204 ? null : answer.json();
};

// The sentence for a place that needs the server: null while it answers.
globalThis.{{NAME}}Gone = (what) => gone && `${gone} to ${what}.`;

const sign = () => gone || globalThis.{{NAME}}Ask('/here').catch(() => {});
setInterval(sign, EACH);
// A hidden page can sleep: it asks when the person comes back.
document.addEventListener('visibilitychange', () => document.hidden || sign());
