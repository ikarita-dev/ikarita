// The button `Share` of the page of the local server (12f, D192): the same
// code as in a local page in a file, `lock.js` and `sendshare.js`, which the
// server sends next to the page. The page gives the functions that it has.

let [element, actionButton, keep, dataText] = [];

globalThis.{{NAME}}Share = (page) => {
  ({ element, actionButton, keep, dataText } = page);
  return startShare;
};
