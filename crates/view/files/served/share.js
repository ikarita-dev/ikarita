// The button `Share` of the page of the local server (12f, D192): the same
// code as in a local page in a file, `lock.js` and `sendshare.js`, which the
// server sends next to the page. The page gives the functions that it has.

let [element, div, strong, actionButton, keep, dataText, utcMinute] = [];

globalThis.{{NAME}}Share = (page) => {
  ({ element, div, strong, actionButton, keep, dataText, utcMinute } = page);
  // The server sends the request, at `/share`, with its key (D349). It names
  // a failure of its own request with 502 or 504.
  throughServer = (path, { headers }) => ({
    url: path.replace(SHARES_ROUTE.slice(0, -1), '/share'),
    headers: { ...headers, 'X-{{NAME}}-Key': document.querySelector('meta[name="{{NAME}}-key"]').content },
    lost: 'stopped',
    failed: { 502: 'network', 504: 'timeout' },
  });
  return startShare;
};
