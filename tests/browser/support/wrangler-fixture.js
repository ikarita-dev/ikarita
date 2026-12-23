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
fs.writeFileSync(path.join(scratch, `args-${offset}.json`), JSON.stringify(args));
fs.appendFileSync(path.join(value('--persist-to'), 'offsets.txt'), `${offset}\n`);

let requests = 0;
const server = http.createServer((request, response) => {
  const status = request.url === '/site/site.css' && requests++ > 0 ? 200 : 503;
  fs.appendFileSync(path.join(scratch, `requests-${offset}.txt`), `${request.url} ${status}\n`);
  response.writeHead(status, { 'Content-Type': 'text/css' });
  response.end('body {}');
});
server.listen(Number(value('--port')), value('--ip'), () => {
  console.log(`Ready on http://127.0.0.1:${server.address().port}`);
});
