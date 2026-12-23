#!/usr/bin/env node
// A local service for the test of the two starts of wrangler. It records
// its arguments and the time offsets in the persistent state folder.

const fs = require('node:fs');
const http = require('node:http');
const path = require('node:path');

const args = process.argv.slice(2);
const value = (name) => args[args.indexOf(name) + 1];
const offset = value('--var').split(':')[1];
const scratch = path.dirname(value('--config'));
const failureFile = path.join(scratch, 'failure');
const failure = fs.existsSync(failureFile) ? fs.readFileSync(failureFile, 'utf8') : '';
fs.writeFileSync(path.join(scratch, `pid-${offset}.txt`), String(process.pid));
fs.writeFileSync(path.join(scratch, `args-${offset}.json`), JSON.stringify(args));
fs.appendFileSync(path.join(value('--persist-to'), 'offsets.txt'), `${offset}\n`);

// These failures stop the test before the 90-second start limit.
if (failure === 'exit') {
  console.error('The service stopped');
  process.exit(17);
}
if (failure === 'address') {
  console.error('The socket: Address already in use');
  setTimeout(() => process.exit(18), 3000);
  return;
}

let requests = 0;
const server = http.createServer((request, response) => {
  const status = request.url === '/site/site.css' && requests++ > 0 ? 200 : 503;
  fs.appendFileSync(path.join(scratch, `requests-${offset}.txt`), `${request.url} ${status}\n`);
  response.writeHead(status, { 'Content-Type': 'text/css' });
  response.end('body {}');
});

function ready(port) {
  console.log(`\x1b[32m[wrangler:info]\x1b[0m Ready on \x1b[32mhttp://127.0.0.1:${port}\x1b[0m`);
}

if (failure === 'port' && offset === '172800') {
  // The ready line gives a different port. No socket listens there.
  ready(Number(value('--port')) === 1 ? 2 : 1);
  setTimeout(() => process.exit(19), 3000);
} else {
  server.listen(Number(value('--port')), value('--ip'), () => ready(server.address().port));
}
