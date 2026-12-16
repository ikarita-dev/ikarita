// The unlock of a shared snapshot (14d, "The steps of the view"): the
// steps 1 to 4, in one function that the shared page (14e) and the test
// page of the lock call. Each failure is one error, `wrong-key` (14e):
// the view cannot tell a wrong key from damaged data.

// The magic and version of the layout: `IKS1`, also the additional
// authenticated data.
const LOCK_MAGIC = [0x49, 0x4b, 0x53, 0x31];
// The magic and the nonce; the smallest valid locked item (no
// ciphertext); the largest plain text, 32 MiB.
const LOCK_HEADER = 16;
const LOCK_SMALLEST = 32;
const LOCK_LARGEST_PLAIN = 33554432;
const BASE64URL = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_';

function lockFailure() {
  return new Error('wrong-key');
}

// True when the browser has each feature of the unlock (14d, "What the
// browser needs"). `crypto.subtle` exists only in a secure context (a
// page over TLS, or a page of the local computer).
function lockFeatures() {
  try {
    const subtle = globalThis.crypto && globalThis.crypto.subtle;
    if (!subtle || typeof subtle.importKey !== 'function' || typeof subtle.decrypt !== 'function') return false;
    if (typeof DecompressionStream !== 'function' || typeof TextDecoder !== 'function') return false;
    // An older browser throws for a format that it does not know.
    new DecompressionStream('deflate-raw');
    return true;
  } catch (error) {
    return false;
  }
}

// The bytes of a text of base64url with no padding (RFC 4648, section 5),
// or null for each other text, also when the unused bits of the last
// character are not zero. Its own code: no `Uint8Array.fromBase64` (14d).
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

// The output of a stream of compression or decompression for its input,
// read with its own code: no `Response.bytes()` (14d). It stops with
// `wrong-key` when the output becomes larger than `largest` bytes.
async function throughStream(stream, input, largest) {
  const writer = stream.writable.getWriter();
  // A damaged input makes the write and the close fail; the read below
  // gives that failure.
  writer.write(input).catch(() => {});
  writer.close().catch(() => {});
  const reader = stream.readable.getReader();
  const chunks = [];
  let size = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    size += value.length;
    if (size > largest) {
      reader.cancel().catch(() => {});
      throw lockFailure();
    }
    chunks.push(value);
  }
  const output = new Uint8Array(size);
  let at = 0;
  for (const chunk of chunks) {
    output.set(chunk, at);
    at += chunk.length;
  }
  return output;
}

// Decompresses raw DEFLATE with `DecompressionStream("deflate-raw")`, and
// stops when the output becomes larger than 32 MiB (14d, step 4).
function inflateRaw(compressed) {
  return throughStream(new DecompressionStream('deflate-raw'), compressed, LOCK_LARGEST_PLAIN);
}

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
  } catch (error) {
    throw lockFailure();
  }
}
