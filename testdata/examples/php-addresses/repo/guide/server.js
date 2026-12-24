// The guide of each town, as a small web server.
import http from 'node:http';

http.createServer((request, response) => response.end('guide')).listen(4100);
