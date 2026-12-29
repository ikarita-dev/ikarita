// What the tests of the site share (D180; 14e, "Tests", 6): the pages,
// the record of each problem of a page, and the contrast of its texts.

const service = () => JSON.parse(process.env.PAGE_TESTS_SERVICE);

const GUIDE = ['/guide/', ...['the-architecture-now', 'what-each-part-does', 'see-a-change', 'what-a-change-impacts',
  'share-with-your-team', 'use-it-with-your-agent'].map((name) => `/guide/${name}`)];
const DOCS = ['/docs/', ...['install', 'first-map', 'keep-it-current', 'agents', 'update-and-remove', 'boxes-and-lines', 'cards-and-files', 'descriptions', 'changes', 'impact', 'services-and-folders', 'how-it-works', 'frameworks', 'javascript', 'ruby', 'php', 'python', 'rust', 'go', 'commands', 'settings', 'json', 'shared-links', 'pull-request-comment', 'your-own-service', 'not-on-the-map', 'problems', 'limits'].map((name) => `/docs/${name}`)];
// The pages of the older reference that stay as a list of links.
const MOVED = ['install-and-set-up', 'marks-and-words', 'languages-and-frameworks', 'keep-it-current', 'agents-and-json', 'limits', 'read-the-map'].map((name) => `/guide/${name}`);
const PAGES = ['/', '/privacy', '/examples', ...GUIDE, ...DOCS, ...MOVED];

// Records each error, each message of the console, each violation of the
// content policy and each request to another origin.
async function watch(page) {
  const problems = [];
  const { origin } = service();
  page.on('pageerror', (error) => problems.push(`error: ${error.message}`));
  page.on('console', (message) => problems.push(`console ${message.type()}: ${message.text()}`));
  page.on('request', (request) => {
    if (!request.url().startsWith(`${origin}/`)) problems.push(`request to ${request.url()}`);
  });
  page.on('response', (response) => {
    if (response.status() >= 400) problems.push(`${response.status()} ${response.url()}`);
  });
  return problems;
}

// The texts of the page whose contrast with their background is below AA
// (4.5, or 3 for a large text). It runs in the page. The canvas turns each
// colour into sRGB; a background with an alpha is laid on the one below.
function lowContrast() {
  const context = document.createElement('canvas').getContext('2d', { willReadFrequently: true });
  const read = (color) => {
    context.clearRect(0, 0, 1, 1);
    context.fillStyle = color;
    context.fillRect(0, 0, 1, 1);
    const [r, g, b, a] = context.getImageData(0, 0, 1, 1).data;
    return [r, g, b, a / 255];
  };
  const over = (top, under) => [0, 1, 2].map((i) => top[i] * top[3] + under[i] * (1 - top[3]));
  const light = (rgb) => {
    const [r, g, b] = rgb.map((v) => (v / 255 <= 0.04045 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const background = (element) => {
    const layers = [];
    for (let at = element; at; at = at.parentElement) {
      const color = read(getComputedStyle(at).backgroundColor);
      if (color[3] > 0) layers.push(color);
      if (color[3] === 1) break;
    }
    return layers.reverse().reduce((under, top) => over(top, under), [0, 0, 0]);
  };
  const low = [];
  let count = 0;
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (walker.nextNode()) {
    const element = walker.currentNode.parentElement;
    if (!walker.currentNode.textContent.trim() || !element.checkVisibility() || element.closest('script, style')) continue;
    count += 1;
    const style = getComputedStyle(element);
    const under = background(element);
    const [a, b] = [light(over(read(style.color), under)), light(under)].sort((x, y) => y - x);
    const size = Number.parseFloat(style.fontSize);
    const large = size >= 24 || (size >= 18.66 && Number(style.fontWeight) >= 700);
    const ratio = (a + 0.05) / (b + 0.05);
    if (ratio < (large ? 3 : 4.5)) low.push(`${ratio.toFixed(2)} ${walker.currentNode.textContent.trim().slice(0, 40)}`);
  }
  return { count, low };
}

module.exports = { service, PAGES, GUIDE, DOCS, MOVED, watch, lowContrast };
