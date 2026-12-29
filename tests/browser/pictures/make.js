// Makes again the data of the live map and each picture of the map on the
// site (D182): run it after a change of the map, then commit what it
// writes. It needs what the browser tests need: the release build of the
// same commit (`cargo build --release --locked`), `npm ci` here and in
// share-service/, and worker-build.
//
//   node tests/browser/pictures/make.js
//   node tests/browser/pictures/make.js service   (only step 5)
//   node tests/browser/pictures/make.js guide     (only step 6)
//   node tests/browser/pictures/make.js app       (only step 7)
//   node tests/browser/pictures/make.js maps      (only step 1)
//   node tests/browser/pictures/make.js projects  (only step 8)
//
// 1. A scratch copy of each bike workshop (workshops.js) gives the snapshot
//    of the live map of the home page: `open --out --since HEAD~1`, its data
//    block written to share-service/site/example/next.json and rails.json
//    (the name of the tool as {{NAME}}, as in each file of the code).
// 2. The local share service (`wrangler dev`, as in the browser tests)
//    serves the site with these maps; `share` of the tool sends a real
//    share to it, so the picture of a shared page is a real one. No share
//    goes to another service.
// 3. Chromium takes the pictures from the live map, the shared page and
//    the home page, and writes them to share-service/site/img/ as WebP
//    (the preview of a link as PNG). It prints the output of `share`, for
//    the text of the home page.
// 4. The first picture of a CakePHP app, the path of a request (33a), from a
//    page of `open --out` of `php-cakephp-library`.
// 5. The card of the service Stripe of `services-catalog`, with `Used
//    for` (22d, D322), from a page of `open --out`: the view of this
//    build, so a branch can make it before a release.
// 6. Five pictures of the guide and the Docs, with the local server: see guide.js.
// 7. The pictures of one public app on the pages of the guide: see app.js.
//    This step reads the app from GitHub.
// 8. The maps and the pictures of the page Examples: see projects.js. Only
//    with its name: these maps stay as they are until someone makes them
//    again.

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { chromium } = require('@playwright/test');
const { NAME, BINARY, ROOT, ScratchRepo } = require('../support/repo');
const { startService, stop } = require('../support/service');
const { appPictures } = require('./app');
const { guidePictures } = require('./guide');
const { homePictures } = require('./home');
const { projectPictures } = require('./projects');
const { APPS, workshop } = require('./workshops');

const SITE = path.join(ROOT, 'share-service', 'site');
const IMG = path.join(SITE, 'img');
// The width of a close picture of the guide in CSS pixels: the width of the
// text column, so that the page shows it at its own size and the text of
// a box (11 px at 100 %) can be read.
const CLOSE = 768;
// The folder of the services of the workshop in Next.js: the part that the
// guide and the shared page select.
const SERVICES = APPS.next.services;
const DATA_START = `<script type="application/json" id="${NAME}-data">`;

// The snapshot in the data block of a page of `open --out`.
function snapshotOf(page) {
  const text = fs.readFileSync(page, 'utf8');
  const start = text.indexOf(DATA_START);
  if (start < 0) throw new Error(`no data block in ${page}`);
  const rest = text.slice(start + DATA_START.length);
  return rest.slice(0, rest.indexOf('</script>'));
}

// A PNG of the browser as WebP, made by the canvas of Chromium.
async function webp(browser, png, quality) {
  const page = await browser.newPage();
  const data = await page.evaluate(async ({ source, q }) => {
    const image = new Image();
    image.src = source;
    await image.decode();
    const canvas = document.createElement('canvas');
    canvas.width = image.naturalWidth;
    canvas.height = image.naturalHeight;
    canvas.getContext('2d').drawImage(image, 0, 0);
    return canvas.toDataURL('image/webp', q);
  }, { source: `data:image/png;base64,${png.toString('base64')}`, q: quality });
  await page.close();
  return Buffer.from(data.slice(data.indexOf(',') + 1), 'base64');
}

async function save(browser, name, png) {
  const file = path.join(IMG, name);
  const bytes = name.endsWith('.png') ? png : await webp(browser, png, 0.82);
  fs.writeFileSync(file, bytes);
  // The width and the height for the attributes of the page.
  const size = [16, 20].map((at) => png.readUInt32BE(at)).join(' x ');
  console.log(`${path.relative(ROOT, file)}: ${bytes.length} bytes, ${size} device pixels`);
}

// A page of the service with the map on the dark ground, and its tree
// hidden or shown, as a new visitor of the home page sees it.
async function mapPage(browser, origin, size, tree) {
  const context = await browser.newContext({ viewport: size, deviceScaleFactor: size.scale || 2 });
  await context.addInitScript(({ name, shown }) => {
    localStorage.setItem(`${name}.ground`, 'ink');
    localStorage.setItem(`${name}.tree`, shown ? 'shown' : 'hidden');
  }, { name: NAME, shown: tree });
  const page = await context.newPage();
  page.on('pageerror', (error) => { throw error; });
  return page;
}

async function openMap(page, address) {
  await page.goto(address);
  await page.locator('#map .box').first().waitFor();
  await page.mouse.move(2, 2);
  await page.waitForTimeout(400);
}

// The area under the bar: the note and the stage.
async function underBar(page) {
  const bar = await page.locator('header.bar').boundingBox();
  const size = page.viewportSize();
  const top = Math.ceil(bar.y + bar.height);
  return page.screenshot({ clip: { x: 0, y: top, width: size.width, height: size.height - top } });
}

// Moves the picture of the map so that the box of `part` has its top left
// corner at (x, y) of the window. Chromium can divide the steps of the
// wheel by the device scale factor, so it measures again after each move.
async function moveTo(page, part, x, y) {
  const box = page.locator(`#map .box[data-part="${part}"]`);
  await page.mouse.move(600, 400);
  for (let tries = 0; tries < 12; tries += 1) {
    const at = await box.boundingBox();
    if (Math.abs(at.x - x) < 2 && Math.abs(at.y - y) < 2) break;
    await page.mouse.wheel(at.x - x, at.y - y);
    await page.waitForTimeout(150);
  }
  await page.mouse.move(2, 2);
  await page.waitForTimeout(200);
}

// Shows the complete picture beside the card: the button Fit.
async function fitPicture(page) {
  await page.click('#fit');
  await page.mouse.move(2, 2);
  await page.waitForTimeout(400);
}

// Sets the size of the picture, in percent, with the wheel and Ctrl.
async function scaleTo(page, percent) {
  await page.mouse.move(600, 400);
  for (let tries = 0; tries < 20; tries += 1) {
    const now = Number.parseInt(await page.locator('#percent').innerText(), 10);
    if (now === percent) break;
    await page.keyboard.down('Control');
    await page.mouse.wheel(0, -100 * Math.log(percent / now));
    await page.keyboard.up('Control');
    await page.waitForTimeout(150);
  }
}

// Shows the complete picture beside the open card. The card keeps the zoom
// (D331), so the fit can leave boxes under it: the picture gets smaller, as
// a person makes it with the wheel, and starts at the left.
async function besideCard(page, name) {
  await fitPicture(page);
  const card = await page.locator('section.card').boundingBox();
  const sides = () => page.locator('#map .box, #map .frame, #map .line-word, #map .lines path').evaluateAll((all) => {
    // A hidden line has no size.
    const boxes = all.map((e) => e.getBoundingClientRect()).filter((at) => at.width);
    return { left: Math.min(...boxes.map((at) => at.left)), right: Math.max(...boxes.map((at) => at.right)) };
  });
  // The percent of the page is rounded, so the picture can be some pixels wider.
  const room = card.x - 52;
  const at = await sides();
  if (at.right - at.left > room) {
    const now = Number.parseInt(await page.locator('#percent').innerText(), 10);
    await scaleTo(page, Math.floor((now * room) / (at.right - at.left)));
  }
  await page.mouse.move(600, 400);
  for (let tries = 0; tries < 12; tries += 1) {
    const { left, right } = await sides();
    const off = left - (card.x - (right - left)) / 2;
    if (Math.abs(off) < 2) break;
    await page.mouse.wheel(off, 0);
    await page.waitForTimeout(150);
  }
  await page.mouse.move(2, 2);
  await page.waitForTimeout(300);
  const gap = card.x - (await sides()).right;
  if (gap < 16) throw new Error(`${name}: the map ends ${Math.round(gap)} px from the card, not 16 px or more`);
}

async function pictures(browser, origin, link) {
  await homePictures(browser, origin, { mapPage, openMap, scaleTo, save });

  // The guide, the change view, close: the code that answers, the folders
  // that it uses, and their marks. No bar and no cut box.
  const change = await mapPage(browser, origin, { width: 1440, height: 1000 }, false);
  await openMap(change, `${origin}/example#view=change`);
  // The open lib/ is wider than its box: with 94 % the two fit in the column.
  await scaleTo(change, 94);
  await moveTo(change, 'js-folder:app', 100, 250);
  const box = (part) => change.locator(`#map .box[data-part="${part}"]`).boundingBox();
  const [app, lib] = [await box('js-folder:app'), await box(SERVICES)];
  // The words of the lines before app/ and after lib/ stay out.
  const x = Math.round(lib.x + lib.width + 17 - CLOSE);
  if (x > app.x - 8) throw new Error('lib/ does not fit in the picture of the change view');
  await save(browser, 'change.webp', await change.screenshot({ clip: {
    x, y: Math.round(app.y - 12), width: CLOSE, height: Math.round(app.height + 30),
  } }));
  await change.context().close();

  // The guide, after `open`: the left part of the page, with the bar, the
  // tree and the way in of the request.
  const start = await mapPage(browser, origin, { width: 1440, height: 720 }, true);
  await openMap(start, `${origin}/example`);
  await scaleTo(start, 82);
  await moveTo(start, 'js-file:proxy.ts', 280, 190);
  await save(browser, 'start.webp', await start.screenshot({ clip: { x: 0, y: 0, width: CLOSE, height: 505 } }));
  await start.context().close();

  // The guide, for a shared link: the whole shared page, with the line of
  // a shared page, lib/ selected and its card open, at the fit of the page.
  const part = await mapPage(browser, origin, { width: 1240, height: 760 }, false);
  await openMap(part, link);
  await besideCard(part, 'link.webp');
  await save(browser, 'link.webp', await part.screenshot());
  await part.context().close();

  // The shared page of the teammate, as the browser opens it: the whole
  // picture at the fit, with the card of lib/.
  const shared = await mapPage(browser, origin, { width: 1440, height: 720 }, false);
  await openMap(shared, link);
  await besideCard(shared, 'shared.webp');
  await save(browser, 'shared.webp', await shared.screenshot());
  await shared.context().close();

  // The preview of a link to the site: the top of the home page.
  const context = await browser.newContext({ viewport: { width: 1200, height: 630 }, deviceScaleFactor: 1 });
  const home = await context.newPage();
  await home.goto(`${origin}/`);
  await home.evaluate(() => document.fonts.ready);
  await save(browser, 'preview.png', await home.screenshot());
  await context.close();
}

// Step 5: the card of an outside service, on the dark ground, with the
// section Used for at its top.
async function servicePicture(browser, scratch) {
  const repo = ScratchRepo.ofExample(scratch, 'services', 'services-catalog', 'shop');
  const file = path.join(scratch, 'services.html');
  repo.run(['open', '--out', file]);
  const page = await mapPage(browser, null, { width: 1040, height: 760 }, false);
  await openMap(page, `${pathToFileURL(file).href}#sel=service:stripe`);
  // The head and Used for, down to the line above Facts.
  const card = await page.locator('section.card').boundingBox();
  const facts = await page.locator('section.card .card-section.about').boundingBox();
  await save(browser, 'service.webp', await page.screenshot({ clip: {
    x: card.x, y: card.y, width: card.width, height: Math.round(facts.y - 14 - card.y),
  } }));
  await page.context().close();
}

// Step 4: the first picture of a CakePHP app: the complete page with no
// list, as wide as the picture of a shared link.
async function requestPicture(browser, scratch) {
  const repo = ScratchRepo.ofExample(scratch, 'request', 'php-cakephp-library', 'library');
  const file = path.join(scratch, 'request.html');
  repo.run(['open', '--out', file]);
  const page = await mapPage(browser, null, { width: 1170, height: 780 }, false);
  await openMap(page, pathToFileURL(file).href);
  await fitPicture(page);
  await save(browser, 'request.webp', await page.screenshot());
  await page.context().close();
}

async function main() {
  if (!fs.existsSync(BINARY)) throw new Error(`No release build at ${BINARY}. Run "cargo build --release --locked" first.`);
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'site-pictures-')));
  let service = null;
  let browser = null;
  const tools = { mapPage, openMap, moveTo, scaleTo, save };
  const alone = {
    service: () => servicePicture(browser, scratch),
    guide: () => guidePictures(browser, scratch, tools),
    app: () => appPictures(browser, scratch, tools),
    projects: () => projectPictures(browser, scratch, { ...tools, snapshotOf, SITE }),
  }[process.argv[2]];
  if (alone) {
    browser = await chromium.launch();
    try {
      await alone();
    } finally {
      await browser.close();
      fs.rmSync(scratch, { recursive: true, force: true });
    }
    return;
  }
  try {
    const repos = Object.fromEntries(Object.keys(APPS).map((app) => [app, workshop(scratch, app)]));
    fs.mkdirSync(path.join(SITE, 'example'), { recursive: true });
    for (const [app, repo] of Object.entries(repos)) {
      const page = path.join(scratch, `${app}.html`);
      repo.run(['open', '--out', page, '--since', 'HEAD~1']);
      const snapshot = snapshotOf(page).split(NAME).join('{{NAME}}');
      fs.writeFileSync(path.join(SITE, 'example', `${app}.json`), `${snapshot}\n`);
      console.log(`share-service/site/example/${app}.json: ${snapshot.length + 1} bytes`);
    }
    if (process.argv[2] === 'maps') return;

    fs.mkdirSync(path.join(scratch, 'service'));
    service = await startService(path.join(scratch, 'service'), {}, {}, (origin) => repos.next.run(['share', `sel=${SERVICES}`, '--service', origin]).stdout);
    const printed = service.tool;
    console.log(`\nThe output of share:\n${printed}`);
    const link = printed.split('\n').find((line) => line.startsWith('http'));
    // The service runs again two days later on the same port: the link
    // still opens.
    browser = await chromium.launch();
    await pictures(browser, service.origin, link.trim());
    await requestPicture(browser, scratch);
    await servicePicture(browser, scratch);
    await guidePictures(browser, scratch, tools);
    await appPictures(browser, scratch, tools);
  } finally {
    if (browser) await browser.close();
    if (service) await stop(service.child);
    fs.rmSync(scratch, { recursive: true, force: true });
  }
}

main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
