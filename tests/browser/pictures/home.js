// The pictures of the four tabs of the home page for a phone and for a
// page with no script, of each example app (make.js, step 3): three times
// the map alone, as in the frame of a wide window, and the card.

const { APPS } = require('./workshops');

// The size of the map, so that its words can be read on a phone.
const PERCENT = 72;
const EDGE = 14;

// The place of the map in the window: the boxes, the frame, the lines and
// their words.
function drawn() {
  const all = [...document.querySelectorAll('#map .box:not(.path-box) .shape, #map .frame, #map .line-word, #map .lines path')]
    .map((e) => e.getBoundingClientRect()).filter((at) => at.width);
  const stage = document.getElementById('stage').getBoundingClientRect();
  return {
    left: Math.min(...all.map((at) => at.left)), top: Math.min(...all.map((at) => at.top)),
    right: Math.max(...all.map((at) => at.right)), bottom: Math.max(...all.map((at) => at.bottom)),
    stage: { top: stage.top, bottom: stage.bottom },
  };
}

async function homePictures(browser, origin, { mapPage, openMap, scaleTo, save }) {
  for (const [app, { services, address }] of Object.entries(APPS)) {
    const views = { structure: '', change: 'view=change', impact: `view=impact&sel=${services}` };
    for (const [name, position] of Object.entries(views)) {
      const page = await mapPage(browser, origin, { width: 1900, height: 1100 }, false);
      await openMap(page, `${origin}${address}#${position}`);
      await scaleTo(page, PERCENT);
      await page.mouse.move(2, 2);
      await page.waitForTimeout(300);
      // The content policy lets no style in, so the elements get it.
      await page.evaluate(() => { for (const e of document.querySelectorAll('section.card, #facts, .path-box, .contains')) e.style.visibility = 'hidden'; });
      const at = await page.evaluate(drawn);
      const [x, y] = [Math.floor(at.left - EDGE), Math.floor(at.top - EDGE)];
      const clip = { x, y, width: Math.ceil(at.right + EDGE) - x, height: Math.ceil(at.bottom + EDGE) - y };
      if (x < 0 || y < at.stage.top || clip.y + clip.height > at.stage.bottom) throw new Error(`${app}-${name}: the map is not complete in the window`);
      await save(browser, `${app}-${name}.webp`, await page.screenshot({ clip }));
      await page.context().close();
    }
    const page = await mapPage(browser, origin, { width: 1040, height: 760 }, false);
    await openMap(page, `${origin}${address}#sel=${services}`);
    const card = page.locator('section.card');
    await save(browser, `${app}-card.webp`, await card.screenshot());
    await page.context().close();
  }
}

module.exports = { drawn, homePictures };
