// The frame of the card (12e): the small, the large (D43, D96, D102) and the
// folded card (D1076). Its sections are in `card.js`.

const LARGER = 'M9.5 6.5 13.5 2.5M9.5 2.5h4v4M6.5 9.5 2.5 13.5M2.5 9.5v4h4';
const SMALLER = 'M13.5 2.5 9.5 6.5M9.5 2.5v4h4M2.5 13.5 6.5 9.5M2.5 9.5h4v4';
const FOLD = 'M3 12.5h10';
const UNFOLD = 'M4 6l4 4 4-4';

// A button with only an icon, and the function that gives it its words.
function iconButton(className, act) {
  const icon = svgNode('path');
  const button = actionButton(className, svgNode('svg', { width: 16, height: 16, ...UNSAID }, icon), act);
  return [button, (words, path) => {
    put(button, 'aria-label', words);
    button.title = words;
    put(icon, 'd', path);
  }];
}

// The large card makes `covered` inert; `onSize(large)` runs after the
// button of the size, and `onFold(folded)` after the one of the fold.
function makeCard(stage, covered, onSize, onFold) {
  const [size, saySize] = iconButton('card-size', () => {
    setLarge(!large());
    onSize(large());
  });
  const [fold, sayFold] = iconButton('card-size card-fold', () => {
    setFolded(!folded());
    onFold(folded());
  });
  const content = div('card-content');
  const body = div('card-body', content);
  const card = element('section', 'card', [fold, size, body], { role: 'region' });
  card.hidden = true;
  stage.append(card);
  let shown = null;
  // Where the text was when the card was folded.
  let top = 0;
  const folded = () => card.matches('.folded');
  const large = () => !card.hidden && card.matches('.large');
  function setLarge(on) {
    flag(card, 'large', on);
    for (const node of covered) node.inert = on;
    saySize(on ? 'Make the card smaller' : 'Make the card larger', on ? SMALLER : LARGER);
  }
  // Folded, the style leaves one line of the head: a new part shows there.
  function setFolded(on) {
    if (on) top = body.scrollTop;
    flag(card, 'folded', on);
    put(fold, 'aria-expanded', !on);
    sayFold(on ? 'Show the card' : 'Fold the card', on ? UNFOLD : FOLD);
    // To set it makes the browser place the complete page.
    if (top) body.scrollTop = top;
  }
  const below = () => !large() && !folded() && card.offsetTop > stage.clientHeight / 4;
  setLarge(false);
  setFolded(false);
  function fill(key, label, nodes) {
    card.hidden = false;
    flag(card, 'of-way', false);
    put(card, 'aria-label', label);
    content.replaceChildren();
    append(content, nodes);
    if (shown !== key) body.scrollTop = top = 0;
    shown = key;
  }
  return {
    // No card for null; the next card is small, and not folded.
    show(part, removed, box, world) {
      if (part === null) {
        card.hidden = true;
        setLarge(false);
        setFolded(false);
        shown = null;
        return;
      }
      fill(part.name, `Card of ${part.label}`, [cardHead(part, removed, box, world), cardSections(part, removed, world)]);
    },
    // The card of an address (35a), small at first; `focus` for the keyboard.
    showWay(way, title, world, focus) {
      setLarge(false);
      fill(way, `Card of the address ${title}`, wayCard(way, title, world));
      flag(card, 'of-way');
      if (focus) pick(content, '.card-button').focus();
    },
    // The list of the changes, and one change (`why.js`): it comes when a
    // selection ends, so it is not folded.
    fill(key, label, nodes) {
      if (shown !== key) setFolded(false);
      fill(key, label, nodes);
    },
    isLarge: large,
    makeSmall() {
      setLarge(false);
      onSize(false);
    },
    // The width of the stage right of the small card, 390 px; else 0 (12b).
    room: () => (card.hidden || large() || folded() || below() ? 0 : stage.clientWidth - card.offsetLeft),
    // The height over the card of an address in a narrow window (35a).
    height: () => (below() ? card.offsetTop : Infinity),
  };
}
