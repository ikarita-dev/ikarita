// The layout of a locked snapshot and its stream (14d), common to the
// lock of the button `Share` of a local page (`sendshare.js`) and to the
// unlock of a shared page (`unlock.js`). The page of `open --out` has
// neither, so it does not hold this file (D335).

// The magic and version of the layout: `IKS1`, also the additional
// authenticated data.
const LOCK_MAGIC = [0x49, 0x4b, 0x53, 0x31];
// The magic and the nonce; the largest plain text, 32 MiB.
const LOCK_HEADER = 16;
const LOCK_LARGEST_PLAIN = 33554432;
const BASE64URL = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_';

// The route of the locked bytes of a share (14b).
const SHARES_ROUTE = '/api/v1/shares/';

function lockFailure() {
  return new Error('wrong-key');
}

// The output of a (de)compression stream (14d); `wrong-key` over
// `largest` bytes.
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
