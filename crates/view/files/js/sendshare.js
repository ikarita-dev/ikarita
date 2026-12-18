// The button `Share` of a local page (12f, 14c; D192 to D195): one click
// locks the snapshot (14d), sends only the locked bytes, copies the link
// and offers the delete. The key is only in the link. No request before
// the click (12g). Only the local page holds this file; the other pages
// have `copy.js` in its place (D335).

// The largest locked share (14b), the days of a share (14c), the time
// that the page waits for the service, and the key of the kept tokens.
const SEND_LARGEST = 2097152;
const SEND_DAYS = 30;
const SEND_WAIT = 60000;
const SEND_RECORD = '{{NAME}}.shares';
const SEND_ID = /^[A-Za-z0-9_-]{22}$/;
const SEND_TOKEN = /^[A-Za-z0-9_-]{43}$/;
const SEND_TIME = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$/;

// The address of the share service of the page: each local page names
// it in a `<meta>` (D192).
function sendService() {
  return document.querySelector('meta[name="{{NAME}}-share-service"]').content;
}

// A failure of a share, by the name of its reason (`sendReason`).
function sendFailure(name, detail) {
  const error = new Error(name);
  error.detail = detail;
  return error;
}

// Bytes as base64url with no padding (RFC 4648, section 5).
function base64urlText(bytes) {
  let text = '';
  for (let at = 0; at < bytes.length; at += 3) {
    const n = (bytes[at] << 16) | ((bytes[at + 1] || 0) << 8) | (bytes[at + 2] || 0);
    const count = Math.ceil((Math.min(3, bytes.length - at) * 8) / 6);
    for (let c = 0; c < count; c += 1) text += BASE64URL[(n >> (18 - 6 * c)) & 63];
  }
  return text;
}

// The snapshot of a share (14c, step 3): the data block with the mode
// `shared`. Only the head changes, and it is checked.
function sharedSnapshot(position) {
  const block = document.getElementById('{{NAME}}-data').textContent;
  const text = block.replace(/\\\\|\\u003c/g, (found) => (found === '\\u003c' ? '<' : found));
  const data = JSON.parse(text);
  const head = (mode, start) => JSON.stringify({
    snapshot: data.snapshot, made: data.made, mode, repository: data.repository,
    commit: data.commit, uncommitted: data.uncommitted, start,
  }).slice(0, -1);
  const local = head(data.mode, data.start);
  if (!text.startsWith(local)) throw sendFailure('page');
  return `${head('shared', position)}${text.slice(local.length)}`;
}

// The steps 4 and 5 of the lock (14d): AES-256-GCM with the data `IKS1`,
// then magic + nonce + ciphertext + tag.
async function sealShare(compressed, key, nonce) {
  const magic = new Uint8Array(LOCK_MAGIC);
  const aesKey = await crypto.subtle.importKey('raw', key, 'AES-GCM', false, ['encrypt']);
  const sealed = new Uint8Array(await crypto.subtle.encrypt(
    { name: 'AES-GCM', iv: nonce, additionalData: magic, tagLength: 128 }, aesKey, compressed,
  ));
  const locked = new Uint8Array(LOCK_HEADER + sealed.length);
  locked.set(magic);
  locked.set(nonce, magic.length);
  locked.set(sealed, LOCK_HEADER);
  return locked;
}

// The steps 1 to 6 of the lock (14d) with a new key and nonce, and raw
// DEFLATE with `CompressionStream`; the limits before any request.
async function lockShare(plain) {
  if (plain.length > LOCK_LARGEST_PLAIN) throw sendFailure('too-large');
  const key = crypto.getRandomValues(new Uint8Array(32));
  const nonce = crypto.getRandomValues(new Uint8Array(12));
  const compressed = await throughStream(new CompressionStream('deflate-raw'), plain, Infinity);
  const locked = await sealShare(compressed, key, nonce);
  if (locked.length > SEND_LARGEST) throw sendFailure('too-large');
  return { key, locked };
}

// A request to the share service: no cookie, cache, redirect or
// referrer; a stop after 60 s. Gives the status and the JSON or null. A
// page of the local server sends it through its server, to `/share`,
// with its key (D349).
async function askService(service, path, init) {
  const signal = typeof AbortSignal.timeout === 'function' ? AbortSignal.timeout(SEND_WAIT) : undefined;
  const key = document.querySelector('meta[name="{{NAME}}-key"]');
  const url = key ? path.replace(SHARES_ROUTE.slice(0, -1), '/share') : `${service}${path}`;
  const headers = key ? { ...init.headers, 'X-{{NAME}}-Key': key.content } : init.headers;
  let response;
  try {
    response = await fetch(url, {
      ...init, headers, credentials: 'omit', cache: 'no-store', redirect: 'error', referrerPolicy: 'no-referrer', signal,
    });
  } catch (error) {
    throw sendFailure(error && error.name === 'TimeoutError' ? 'timeout' : key ? 'stopped' : 'network');
  }
  // The server names a failure of its own request with 502 or 504.
  if (key && [502, 504].includes(response.status)) throw sendFailure(response.status === 504 ? 'timeout' : 'network');
  const body = await response.json().catch(() => null);
  return { status: response.status, body };
}

// The failure of an answer that is not the expected one.
function refusal(status, body) {
  if (status === 429) return sendFailure('too-many');
  const error = body && body.error;
  const message = error && typeof error.message === 'string' ? error.message.slice(0, 300) : '';
  return message ? sendFailure('refused', message) : sendFailure('answer');
}

// The whole share (14c, steps 3 to 9, in the browser): lock, send, keep
// the token. Gives the link with the key and the position.
async function shareMap(service, position) {
  const subtle = globalThis.crypto && crypto.subtle;
  if (!subtle || typeof CompressionStream !== 'function' || typeof fetch !== 'function') throw sendFailure('browser');
  const { key, locked } = await lockShare(new TextEncoder().encode(sharedSnapshot(position)));
  const token = base64urlText(crypto.getRandomValues(new Uint8Array(32)));
  const digest = new Uint8Array(await subtle.digest('SHA-256', new TextEncoder().encode(token)));
  const { status, body } = await askService(service, SHARES_ROUTE.slice(0, -1), {
    method: 'POST',
    headers: {
      'Content-Type': 'application/octet-stream',
      '{{NAME}}-Version': '{{VERSION}}',
      '{{NAME}}-Days': String(SEND_DAYS),
      '{{NAME}}-Delete-Hash': Array.from(digest, (byte) => byte.toString(16).padStart(2, '0')).join(''),
    },
    body: locked,
  });
  if (status !== 201) throw refusal(status, body);
  if (!body || !SEND_ID.test(body.id) || body.url !== `${service}/s/${body.id}` || !SEND_TIME.test(body.expires)) {
    throw sendFailure('answer');
  }
  const kept = keepToken({ id: body.id, service, token, expires: body.expires });
  return { link: `${body.url}#k=${base64urlText(key)}${position === '' ? '' : `&${position}`}`, ...body, token, kept };
}

// The kept delete tokens (D194), never the key. Another local file can
// write this list, so each item is checked.
function keptTokens() {
  let list;
  try {
    list = JSON.parse(localStorage.getItem(SEND_RECORD) || '[]');
  } catch (error) {
    list = [];
  }
  const now = Date.now();
  return (Array.isArray(list) ? list : []).filter((item) => item && SEND_ID.test(item.id)
    && typeof item.service === 'string' && SEND_TOKEN.test(item.token)
    && SEND_TIME.test(item.expires) && Date.parse(item.expires) > now);
}

// Writes the list with one more item, or one item less; false when the
// browser keeps nothing (a private window).
function keepToken(added, removedId) {
  try {
    const list = keptTokens().filter((item) => item.id !== removedId);
    if (added) list.push(added);
    localStorage.setItem(SEND_RECORD, JSON.stringify(list));
    return true;
  } catch (error) {
    return false;
  }
}

// Copies the link in the click itself (a `ClipboardItem` with a
// promise), so Safari and Firefox keep its activation; else `writeText`.
function copyLater(linkPromise) {
  const clipboard = navigator.clipboard;
  try {
    if (clipboard && typeof clipboard.write === 'function' && typeof ClipboardItem === 'function') {
      const blob = linkPromise.then((link) => new Blob([link], { type: 'text/plain' }));
      blob.catch(() => {});
      return clipboard.write([new ClipboardItem({ 'text/plain': blob })]);
    }
  } catch (error) {
    // The fallback below.
  }
  return linkPromise.then((link) => clipboard.writeText(link));
}

// The short line of the reason of a failure.
function sendReason(error, service) {
  const reasons = {
    network: `The page could not reach the share service at ${service}.`,
    timeout: `The share service at ${service} did not answer in 60 seconds.`,
    'too-many': 'The share service got too many requests from this address. Wait 60 seconds, then try again.',
    refused: `The share service refused it: ${error.detail}`,
    answer: `The share service at ${service} did not give a correct answer.`,
    'too-large': 'The map is too large to share: the locked map is larger than 2 MiB.',
    browser: 'This browser cannot lock the map: it needs the Web Crypto API and CompressionStream.',
    stopped: 'The map server stopped. Run {{NAME}} open again to share.',
  };
  return reasons[error && error.message] || 'The page could not read its map.';
}

// The command that shares the map at the position (14c).
function shareCommand(service, position) {
  const where = position === '' ? '' : ` '${position}'`;
  return `{{NAME}} share${where}${service === 'https://{{NAME}}.dev' ? '' : ` --service ${service}`}`;
}

// The button and its message under the bar.
function startShare(button, tip, position) {
  const service = sendService();
  button.lastChild.nodeValue = 'Share';
  button.title = `Share a link to this map at this position: the page locks the map and sends only the locked map to ${service}`;
  let busy = false;
  const show = (lines) => {
    tip.replaceChildren(...lines);
    tip.hidden = false;
  };
  const action = (words, act) => {
    const node = element('button', 'tool', words, { type: 'button' });
    node.addEventListener('click', act);
    return node;
  };
  const actions = (...buttons) => element('div', 'tip-actions', [...buttons, action('Close', () => { tip.hidden = true; })]);
  const line = (words) => element('div', 'tip-line', words);

  async function remove(shared, node) {
    node.disabled = true;
    try {
      const { status, body } = await askService(service, `${SHARES_ROUTE}${shared.id}`, {
        method: 'DELETE', headers: { '{{NAME}}-Delete-Token': shared.token },
      });
      // A share that stopped or is gone is deleted too (14c, `unshare`).
      if (![204, 404, 410].includes(status)) throw refusal(status, body);
      keepToken(null, shared.id);
      show([element('strong', null, 'Link deleted.'), ' Nobody can open the map with it now.', actions()]);
    } catch (error) {
      show([element('strong', null, 'The link was not deleted.'), ' ', sendReason(error, service), deleteActions(shared)]);
    }
  }
  const deleteActions = (shared) => {
    const node = action('Delete link', () => remove(shared, node));
    return actions(node);
  };

  function showShared(shared, copied) {
    const field = element('input', 'tip-field', null, { type: 'text', readonly: '', 'aria-label': 'The link' });
    field.value = shared.link;
    show([
      ...(copied
        ? [element('strong', null, 'Link copied.'), ' Each person who has this link can open the map.']
        : [element('div', null, 'The browser did not copy the link. Copy it from here.'), field]),
      line(`The link stops on ${shared.expires.slice(0, 10)} ${shared.expires.slice(11, 16)} UTC.`),
      shared.kept ? null : line('This browser did not keep the delete key: only this message can delete the link.'),
      deleteActions(shared),
    ].filter(Boolean));
    if (!copied) {
      field.focus();
      field.select();
    }
  }

  button.addEventListener('click', () => {
    if (busy) return;
    busy = true;
    button.setAttribute('aria-busy', 'true');
    const text = position();
    const sharing = shareMap(service, text);
    const copied = copyLater(sharing.then((shared) => shared.link)).then(() => true, () => false);
    show([`Locking the map and sending it to ${service}…`]);
    sharing.then(async (shared) => showShared(shared, await copied), (error) => show([
      element('strong', null, 'The map was not shared.'), ' ', sendReason(error, service),
      line('To share it, run:'), element('code', 'tip-command', shareCommand(service, text)), actions(),
    ])).finally(() => {
      busy = false;
      button.removeAttribute('aria-busy');
    });
  });
}
