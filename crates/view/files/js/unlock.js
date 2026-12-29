// The unlock of a shared snapshot (14d, steps 1 to 4), only in the view
// of the share service (D335). Each failure is `wrong-key` (14e): a wrong
// key and damaged data look the same. The layout is in `lock.js`.

// The smallest valid locked item: the magic and the nonce, no ciphertext.
const LOCK_SMALLEST = 32;
// The magic and the nonce.
const LOCK_HEADER = 16;
const BASE64URL = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_';

// True when the browser has each feature of the unlock (14d);
// `crypto.subtle` needs a secure context.
function lockFeatures() {
  try {
    const subtle = globalThis.crypto && globalThis.crypto.subtle;
    if (!subtle || typeof subtle.importKey !== 'function' || typeof subtle.decrypt !== 'function') return false;
    if (typeof DecompressionStream !== 'function' || typeof TextDecoder !== 'function') return false;
    // An older browser throws for a format that it does not know.
    new DecompressionStream('deflate-raw');
    return true;
  } catch {
    return false;
  }
}

// The bytes of base64url with no padding (RFC 4648, 5), or null; the
// unused last bits must be zero (14d).
function base64urlBytes(text) {
  if (typeof text !== 'string' || !/^[A-Za-z0-9_-]*$/.test(text) || text.length % 4 === 1) return null;
  const bytes = new Uint8Array(Math.floor((text.length * 6) / 8));
  let value = 0;
  let bits = 0;
  let at = 0;
  for (const c of text) {
    value = (value << 6) | BASE64URL.indexOf(c);
    bits += 6;
    if (bits >= 8) {
      bits -= 8;
      bytes[at] = (value >> bits) & 0xff;
      at += 1;
      value &= (1 << bits) - 1;
    }
  }
  return value === 0 ? bytes : null;
}

// The key of a link: 43 characters of base64url, 32 bytes (14a), or null.
function keyFromText(text) {
  if (typeof text !== 'string' || text.length !== 43) return null;
  return base64urlBytes(text);
}

// Decompresses raw DEFLATE with `DecompressionStream("deflate-raw")`, and
// stops when the output becomes larger than 32 MiB (14d, step 4).
const inflateRaw = (compressed) => throughStream(new DecompressionStream('deflate-raw'), compressed, LOCK_LARGEST_PLAIN);

// The plain text of locked bytes with a key of 32 bytes (both
// `Uint8Array`): the steps 1 to 4 of the view (14d). Throws `wrong-key`.
async function unlock(locked, key) {
  if (!(locked instanceof Uint8Array) || locked.length < LOCK_SMALLEST) throw lockFailure();
  if (LOCK_MAGIC.some((byte, at) => locked[at] !== byte)) throw lockFailure();
  try {
    const aesKey = await crypto.subtle.importKey('raw', key, 'AES-GCM', false, ['decrypt']);
    const compressed = await crypto.subtle.decrypt({
      name: 'AES-GCM',
      iv: locked.slice(LOCK_MAGIC.length, LOCK_HEADER),
      additionalData: locked.slice(0, LOCK_MAGIC.length),
      tagLength: 128,
    }, aesKey, locked.slice(LOCK_HEADER));
    return await inflateRaw(new Uint8Array(compressed));
  } catch {
    throw lockFailure();
  }
}
