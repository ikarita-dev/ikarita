// The shared page (14e, "What the browser does"): the view of the share
// service has no data block. It checks the features, reads the key after
// `#`, fetches the locked bytes of the identifier of its path, unlocks
// them and draws the snapshot in the mode `shared`; else it shows one of
// the messages of 14e.

// The messages of a shared page (14e, "The messages"). The service writes
// `not-found` and `stopped` with the same words on its own pages.
const SHARE_MESSAGES = {
  'no-key': 'This link is not complete: the key after # is missing, so the map cannot be opened. Ask the person who shared it for the complete link.',
  'wrong-key': 'This link is not correct: its key does not open this map, or the data is damaged. Ask the person who shared it for the complete link.',
  'not-found': 'This shared map does not exist. Its link may have stopped, or the person who shared it deleted it.',
  stopped: 'This shared link stopped on <date> UTC. The person who shared it can share the map again.',
  'no-feature': 'This browser cannot open a shared map. It needs the Web Crypto API and DecompressionStream with deflate-raw: Chrome or Edge 103, Firefox 113, Safari 16.4, or a newer version.',
  'no-network': 'The map could not be loaded. Check the network, then load the page again.',
  'service-error': 'The share service had an error. Load the page again later.',
  'unknown-format': 'This map has a format that this page does not know. Load the page again; if the message stays, report it.',
};

// The route of the locked bytes of a share (14b).
const SHARES_ROUTE = '/api/v1/shares/';

// The value of the first item `k=` after `#`, or null.
function keyOfAddress() {
  const text = addressText();
  if (text === null) return null;
  const item = text.split('&').find((part) => part.startsWith('k='));
  return item === undefined ? null : item.slice(2);
}

// Shows a message of 14e on the page of an error, and stops.
class ShareStop extends Error {}
function stopWith(name, date) {
  const error = new ShareStop(name);
  error.date = date;
  return error;
}

// The date of `expires` of a JSON error `410`, as `YYYY-MM-DD` (UTC).
async function stoppedDate(response) {
  try {
    const body = await response.json();
    const expires = body && body.error && body.error.expires;
    return typeof expires === 'string' && /^\d{4}-\d{2}-\d{2}T/.test(expires) ? expires.slice(0, 10) : null;
  } catch (error) {
    return null;
  }
}

// The steps 2 to 5 of 14e: the snapshot of the link, with the stop date of
// the answer, or a `ShareStop`.
async function loadShare() {
  if (!lockFeatures() || typeof fetch !== 'function') throw stopWith('no-feature');
  const keyText = keyOfAddress();
  if (keyText === null) throw stopWith('no-key');
  const key = keyFromText(keyText);
  if (key === null) throw stopWith('wrong-key');
  const id = window.location.pathname.split('/').pop();
  let response;
  try {
    response = await fetch(`${SHARES_ROUTE}${id}`, { cache: 'no-store', credentials: 'omit' });
  } catch (error) {
    throw stopWith('no-network');
  }
  if (response.status === 404) throw stopWith('not-found');
  if (response.status === 410) {
    const date = await stoppedDate(response);
    throw date === null ? stopWith('service-error') : stopWith('stopped', date);
  }
  if (response.status !== 200) throw stopWith('service-error');
  let locked;
  try {
    locked = new Uint8Array(await response.arrayBuffer());
  } catch (error) {
    throw stopWith('no-network');
  }
  let data;
  try {
    const plain = await unlock(locked, key);
    data = JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(plain));
  } catch (error) {
    throw stopWith('wrong-key');
  }
  if (!knownSnapshot(data)) throw stopWith('unknown-format');
  // The view of the service always uses the mode `shared` (12a).
  data.mode = 'shared';
  data.stops = response.headers.get('{{NAME}}-Expires');
  return { data, keyText };
}

// The start of a shared page.
async function startShared() {
  let loaded;
  try {
    loaded = await loadShare();
  } catch (error) {
    const name = error instanceof ShareStop ? error.message : 'service-error';
    showError(SHARE_MESSAGES[name].replace('<date>', error.date || ''));
    return;
  }
  keepAddressKey(loaded.keyText);
  startMap(loaded.data);
}
