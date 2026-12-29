// What happened between a click in the list and the text of the file, for a
// failure that comes only sometimes (34a): the mouse events with their row,
// the requests to /read, the titles, and the times when the page was busy.

// The time from the start of the trace, in milliseconds.
async function trace(page) {
  const start = Date.now();
  const asked = [];
  const asks = (own) => new URL(own.url()).pathname === '/read';
  const note = (what) => (request) => {
    if (asks(request)) asked.push(`${Date.now() - start} ${what} ${request.postData()}`);
  };
  page.on('request', note('request'));
  page.on('response', (answer) => { if (asks(answer)) asked.push(`${Date.now() - start} answer ${answer.status()} ${answer.request().postData()}`); });
  page.on('requestfinished', note('complete'));
  page.on('requestfailed', note('failed'));
  await page.evaluate((from) => {
    const own = { mouse: [], titles: [], busy: [] };
    window.__trace = own;
    const now = () => Date.now() - from;
    for (const type of ['mousedown', 'mouseup', 'click']) {
      window.addEventListener(type, (event) => {
        const row = event.target.closest?.('.row');
        own.mouse.push(`${now()} ${type} detail ${event.detail} on ${row ? row.dataset.key : `no row, but ${event.target.nodeName} ${event.target.className}`}`);
      }, true);
    }
    const title = document.querySelector('#read-title');
    new MutationObserver(() => own.titles.push(`${now()} ${title.textContent}`)).observe(title, { childList: true });
    // A script or a layout that holds the page makes this timer late.
    let last = now();
    setInterval(() => {
      if (now() - last > 300) own.busy.push(`${last} to ${now()}`);
      last = now();
    }, 50);
  }, start);

  // The text of all of it. A page that does not answer says so too.
  const report = async () => {
    const asking = page.evaluate((from) => ({
      ...window.__trace,
      // The browser says when it connected, sent the request and got the answer.
      net: performance.getEntriesByType('resource').filter((own) => own.name.endsWith('/read')).slice(-4).map((own) => {
        const at = (time) => (time ? Math.round(performance.timeOrigin + time - from) : 'never');
        return `start ${at(own.startTime)}, connect ${at(own.connectStart)} to ${at(own.connectEnd)}, sent ${at(own.requestStart)}, answer ${at(own.responseStart)} to ${at(own.responseEnd)}`;
      }),
      title: document.querySelector('#read-title').textContent,
      parts: [...document.querySelector('.read-body').children].map((own) => own.className),
      state: JSON.stringify(window.history.state),
    }), start).catch((error) => ({ error: error.message }));
    let timer;
    const late = new Promise((next) => { timer = setTimeout(next, 10_000, { error: 'the page gave no answer in 10 s' }); });
    const own = await Promise.race([asking, late]);
    clearTimeout(timer);
    // Does the server still answer a request that is not from the page?
    const from = Date.now();
    const server = await fetch(new URL('/read.css', page.url()), { signal: AbortSignal.timeout(5_000) })
      .then((answer) => `status ${answer.status} in ${Date.now() - from} ms`, (error) => `no answer: ${error.message}`);
    const list = (name, all = []) => `${name}:\n${all.map((line) => `    ${line}`).join('\n') || '    none'}`;
    return [
      `now: ${Date.now() - start} ms after the start of the trace`,
      own.error ? `the page: ${own.error}` : `the title: ${own.title} | the parts: ${own.parts.join(', ')} | history.state: ${own.state}`,
      `the server, asked by the test: ${server}`,
      list('mouse', own.mouse), list('requests', asked), list('the last requests, as the page measured them', own.net), list('titles', own.titles), list('the page was busy', own.busy),
    ].join('\n  ');
  };
  return { report };
}

module.exports = { trace };
