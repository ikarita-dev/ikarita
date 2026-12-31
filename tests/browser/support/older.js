const fs = require('node:fs');
const path = require('node:path');
const { NAME } = require('./repo');

// A snapshot of version 2 with map data of format 1, as a share of 0.1.0-alpha.2 to alpha.4 holds it
// (02c, "The version field"; D84): each part has its kind, and no role, no
// form and no word. The stable name starts with the kind (02d). It is made
// from a snapshot 20, the last one with the places and the data of a level
// that these views read (14a, "The levels").

function formatOne(text) {
  const snapshot = JSON.parse(text);
  const older = ({ role, form, word, name, ...rest }) => ({ name, kind: name.split(':')[0], ...rest });
  snapshot.snapshot = 2;
  snapshot.now.format = 1;
  snapshot.now.parts = snapshot.now.parts.map(older);
  if (snapshot.change) snapshot.change.removedParts = snapshot.change.removedParts.map(older);
  return `${JSON.stringify(snapshot)}\n`;
}

// A snapshot of version 3 with map data of format 2, as a share of
// 0.1.0-alpha.5 holds it (D263): the live map of example-shop that
// 0.1.0-alpha.5 made for its site, kept as it was. A snapshot 3 has no
// folders, and its places have the box of the open part, not a head and a
// path row, so the view of 0.1.0-alpha.6 refuses it and the view of
// 0.1.0-alpha.5 opens it.
function snapshotThree() {
  return keptSnapshot('snapshot-3.json');
}

// A snapshot of version 4 with map data of format 2, as a share of
// 0.1.0-alpha.6 holds it: the live map of example-shop that 0.1.0-alpha.6
// made for its site, kept as it was. A snapshot 4 has folders, but no
// outside services, databases or jobs of the catalog (map data format 3,
// D291), so the view of 0.1.0-alpha.7 refuses it and the view of
// 0.1.0-alpha.6 opens it.
function snapshotFour() {
  return keptSnapshot('snapshot-4.json');
}

// A snapshot of version 5 with map data of format 3, as a share of
// 0.1.0-alpha.7 holds it: the live map of example-shop that 0.1.0-alpha.7
// made for its site, kept as it was. A snapshot 5 has the outside
// services, databases and jobs of the catalog, but no facts `address`,
// `calls` and `host` (map data format 4, D316), so the view of
// 0.1.0-alpha.8 refuses it and the view of 0.1.0-alpha.7 opens it.
function snapshotFive() {
  return keptSnapshot('snapshot-5.json');
}

// A snapshot of version 6 with map data of format 4, as a share of
// 0.1.0-alpha.8 holds it: the live map of example-shop that 0.1.0-alpha.8
// made for its site, kept as it was. 0.1.0-alpha.9 has the same snapshot
// version and format, so its view could open it too; the share still
// opens with the view of 0.1.0-alpha.8, which has no line `Version:` in
// its legend (D84, D345). A share of 0.1.0-alpha.9 holds the same
// snapshot: the live map that 0.1.0-alpha.9 made for its site differs from
// this one only in `made`. 0.1.0-alpha.10 writes a snapshot 7 (D360).
function snapshotSix() {
  return keptSnapshot('snapshot-6.json');
}

// A snapshot of version 7 with map data of format 4, as a share of
// 0.1.0-alpha.10 holds it: the live map of example-shop that
// 0.1.0-alpha.10 made for its site, kept as it was. 0.1.0-alpha.11 writes
// the same snapshot version and format (D368), so its view could open it
// too; the share still opens with the view of 0.1.0-alpha.10, whose legend
// names 0.1.0-alpha.10 (D84, D345). The map of 0.1.0-alpha.11 also has the
// binary part of shop-admin (D366); this one does not.
function snapshotSeven() {
  return keptSnapshot('snapshot-7.json');
}

// A snapshot of version 7 with map data of format 4, as a share of
// 0.1.0-alpha.11 holds it: the live map of example-shop that
// 0.1.0-alpha.11 made for its site, kept as it was. It has the binary part
// of shop-admin (D366). 0.1.0-alpha.12 writes the same snapshot version
// and format, so its view could open it too; the share still opens with
// the view of 0.1.0-alpha.11, whose legend names 0.1.0-alpha.11 (D84,
// D345). A share of 0.1.0-alpha.12 holds the same snapshot: the live map
// that 0.1.0-alpha.12 made for its site differs from this one only in
// `made`. 0.1.0-alpha.13 writes map data of format 5 (D412), so its view
// refuses this snapshot, and the view of 0.1.0-alpha.12 opens it.
function snapshotSevenBinary() {
  return keptSnapshot('snapshot-7-binary.json');
}

// A snapshot of version 7 with map data of format 5 (D412), as a share of
// 0.1.0-alpha.13 holds it: the live map of example-shop that
// 0.1.0-alpha.13 made for its site, kept as it was. 0.1.0-alpha.14 writes
// the same snapshot version and format (the live map that it made for its
// site differs from this one only in `made`), so its view could open it
// too; the share still opens with the view of 0.1.0-alpha.13, whose legend
// names 0.1.0-alpha.13 (D84, D345). A share of 0.1.0-alpha.14 holds the
// same snapshot: the live map that 0.1.0-alpha.14 made for its site differs
// from this one only in `made`, and it opens with the view of
// 0.1.0-alpha.14. A share of 0.1.0-alpha.15 holds the same snapshot too
// (its live map differs from this one only in `made`), and it opens with
// the view of 0.1.0-alpha.15. The same is true for a share of
// 0.1.0-alpha.16 or 0.1.0-alpha.17. 0.1.0-alpha.18 writes a snapshot 8
// with map data of format 6 (D543), so its view refuses this snapshot, and
// the view of 0.1.0-alpha.17 opens it.
function snapshotSevenFormatFive() {
  return keptSnapshot('snapshot-7-format-5.json');
}

// A snapshot of version 8 with map data of format 6 (D543), as a share of
// 0.1.0-alpha.18 holds it: the live map of example-shop that
// 0.1.0-alpha.18 made for its site, kept as it was. 0.1.0-alpha.19 writes
// a snapshot 9 with map data of format 7 (D548), so its view refuses this
// snapshot, and the view of 0.1.0-alpha.18 opens it.
function snapshotEight() {
  return keptSnapshot('snapshot-8.json');
}

// A snapshot of version 9 with map data of format 7 (D548), as a share of
// 0.1.0-alpha.19 holds it: the live map of example-shop that
// 0.1.0-alpha.19 made for its site, kept as it was. 0.1.0-alpha.20 writes
// a snapshot 10 with map data of format 8 (D575), so its view refuses this
// snapshot, and the view of 0.1.0-alpha.19 opens it.
function snapshotNine() {
  return keptSnapshot('snapshot-9.json');
}

// A snapshot of version 10 with map data of format 8 (D575), as a share of
// 0.1.0-alpha.20 holds it: the live map of example-shop that
// 0.1.0-alpha.20 made for its site, kept as it was. 0.1.0-alpha.21 writes
// the same snapshot version and format, so its view could open it too; the
// share still opens with the view of 0.1.0-alpha.20, whose legend names
// 0.1.0-alpha.20 (D84, D345). A share of 0.1.0-alpha.21 holds the same
// snapshot: the live map that 0.1.0-alpha.21 made for its site differs from
// this one only in `made`, and it opens with the view of 0.1.0-alpha.21.
// The same is true for a share of 0.1.0-alpha.22 to 0.1.0-alpha.26. 0.1.0-alpha.27
// writes a snapshot 12 with map data of format 9 (D770), so its view refuses
// this snapshot, and the view of 0.1.0-alpha.26 opens it.
function snapshotTen() {
  return keptSnapshot('snapshot-10.json');
}

// A snapshot of version 12 with map data of format 9 (D770), as a share of
// 0.1.0-alpha.27 holds it: the live map of example-shop that
// 0.1.0-alpha.27 made for its site, kept as it was. 0.1.0-alpha.28 writes
// a snapshot 13 (D786), so its view refuses this snapshot, and the view of
// 0.1.0-alpha.27 opens it.
function snapshotTwelve() {
  return keptSnapshot('snapshot-12.json');
}

// A snapshot of version 13 with map data of format 9 (D786), as a share of
// 0.1.0-alpha.28 holds it: the live map of example-shop that
// 0.1.0-alpha.28 made for its site, kept as it was. 0.1.0-alpha.29 writes
// a snapshot 14 (D850), so its view refuses this snapshot, and the view of
// 0.1.0-alpha.28 opens it.
function snapshotThirteen() {
  return keptSnapshot('snapshot-13.json');
}

// A snapshot of version 14 with map data of format 9 (D850), as a share of
// 0.1.0-alpha.29 holds it: the live map of example-shop that
// 0.1.0-alpha.29 made for its site, kept as it was. 0.1.0-alpha.30 writes
// a snapshot 15 (D849), so its view refuses this snapshot, and the view of
// 0.1.0-alpha.29 opens it.
function snapshotFourteen() {
  return keptSnapshot('snapshot-14.json');
}

// A snapshot of version 15 with map data of format 9 (D849), as a share of
// 0.1.0-alpha.30 holds it: the live map of example-shop that
// 0.1.0-alpha.30 made for its site, kept as it was. 0.1.0-alpha.31 writes
// a snapshot 16 (D897), so its view refuses this snapshot, and the view of
// 0.1.0-alpha.30 opens it.
function snapshotFifteen() {
  return keptSnapshot('snapshot-15.json');
}

// A snapshot of version 16 with map data of format 9 (D897), as a share of
// 0.1.0-alpha.31 holds it: the live map of example-shop that
// 0.1.0-alpha.31 made for its site, kept as it was. 0.1.0-alpha.32 writes
// a snapshot 17 (D900), so its view refuses this snapshot, and the view of
// 0.1.0-alpha.31 opens it.
function snapshotSixteen() {
  return keptSnapshot('snapshot-16.json');
}

// A snapshot of version 17 with map data of format 9 (D900), as a share of
// 0.1.0-alpha.32 holds it: the live map of example-shop that
// 0.1.0-alpha.32 made for its site, kept as it was. 0.1.0-alpha.33 writes
// a snapshot 17 too: its data did not change. The next version writes a
// snapshot 18 (D940), so its view refuses this snapshot.
function snapshotSeventeen() {
  return keptSnapshot('snapshot-17.json');
}

// A snapshot of version 18 with map data of format 10 (D940), as a share of
// 0.1.0-alpha.34 holds it: the map of example-shop with one change, made with
// 0.1.0-alpha.34. 0.1.0-alpha.35 writes a snapshot 18 too: its data did not
// change. 0.1.0-alpha.36 writes a snapshot 19 (D959), so its view refuses this
// snapshot.
function snapshotEighteen() {
  return keptSnapshot('snapshot-18.json');
}

// A snapshot of version 19 with map data of format 10 (D959), as a share of
// 0.1.0-alpha.36 holds it: the map of example-shop with one change, made with
// 0.1.0-alpha.36. 0.1.0-alpha.37 and 0.1.0-alpha.38 write a snapshot 19
// too: their data has the same keys.
function snapshotNineteen() {
  return keptSnapshot('snapshot-19.json');
}

// A snapshot of version 20, as a share of 0.1.0-alpha.39 holds it: a page of
// `open --out` of example-shop that 0.1.0-alpha.39 made. 0.1.0-alpha.40 to 0.1.0-alpha.47
// add only the optional keys `unread` (D1013) and, from 0.1.0-alpha.45, `others` (D1074), so they keep the number.
function snapshotTwenty() {
  return keptSnapshot('snapshot-20.json');
}

// A snapshot of version 21 (D1096), as a share of 0.1.0-alpha.48 holds it: a
// page of `open --out` of example-shop that 0.1.0-alpha.48 made. The data of
// 0.1.0-alpha.49 to 0.1.0-alpha.67 add only the optional key `tableHomes`, so they keep the number.
function snapshotTwentyOne() {
  return keptSnapshot('snapshot-21.json');
}

function keptSnapshot(file) {
  const text = fs.readFileSync(path.join(__dirname, file), 'utf8');
  return text.split('{{NAME}}').join(NAME);
}

// The form of the snapshot of a share of each older version: a snapshot 2
// up to 0.1.0-alpha.4, a snapshot 3 in 0.1.0-alpha.5, a snapshot 4 in
// 0.1.0-alpha.6, a snapshot 5 in 0.1.0-alpha.7, a snapshot 6 in
// 0.1.0-alpha.8 and 0.1.0-alpha.9, a snapshot 7 in 0.1.0-alpha.10, and a
// snapshot 7 with a binary part in 0.1.0-alpha.11 and 0.1.0-alpha.12, and a
// snapshot 7 with map data of format 5 in 0.1.0-alpha.13, 0.1.0-alpha.14,
// 0.1.0-alpha.15, 0.1.0-alpha.16 and 0.1.0-alpha.17, a snapshot 8 in
// 0.1.0-alpha.18, a snapshot 9 in 0.1.0-alpha.19, a snapshot 10 in
// 0.1.0-alpha.20 to 0.1.0-alpha.26, a snapshot 12 in 0.1.0-alpha.27, a
// snapshot 13 in 0.1.0-alpha.28, a snapshot 14 in 0.1.0-alpha.29, a
// snapshot 15 in 0.1.0-alpha.30, a snapshot 16 in 0.1.0-alpha.31, a snapshot 17 in
// 0.1.0-alpha.32 and 0.1.0-alpha.33, a snapshot 18 in 0.1.0-alpha.34 and
// 0.1.0-alpha.35, a snapshot 19 in 0.1.0-alpha.36 to 0.1.0-alpha.38, and a snapshot 20 in
// 0.1.0-alpha.39 to 0.1.0-alpha.47, and a snapshot 21 in 0.1.0-alpha.48 to 0.1.0-alpha.66 (0.1.0-alpha.56 was never published, and 0.1.0-alpha.59 too). A release that adds
// a view to share-service/assets/v/ adds the form of its shares here.
const OLDER_FORMS = {
  '0.1.0-alpha.2': 'older',
  '0.1.0-alpha.3': 'older',
  '0.1.0-alpha.4': 'older',
  '0.1.0-alpha.5': 'older-three',
  '0.1.0-alpha.6': 'older-four',
  '0.1.0-alpha.7': 'older-five',
  '0.1.0-alpha.8': 'older-six',
  '0.1.0-alpha.9': 'older-six',
  '0.1.0-alpha.10': 'older-seven',
  '0.1.0-alpha.11': 'older-seven-binary',
  '0.1.0-alpha.12': 'older-seven-binary',
  '0.1.0-alpha.13': 'older-seven-five',
  '0.1.0-alpha.14': 'older-seven-five',
  '0.1.0-alpha.15': 'older-seven-five',
  '0.1.0-alpha.16': 'older-seven-five',
  '0.1.0-alpha.17': 'older-seven-five',
  '0.1.0-alpha.18': 'older-eight',
  '0.1.0-alpha.19': 'older-nine',
  '0.1.0-alpha.20': 'older-ten',
  '0.1.0-alpha.21': 'older-ten',
  '0.1.0-alpha.22': 'older-ten',
  '0.1.0-alpha.23': 'older-ten',
  '0.1.0-alpha.24': 'older-ten',
  '0.1.0-alpha.25': 'older-ten',
  '0.1.0-alpha.26': 'older-ten',
  '0.1.0-alpha.27': 'older-twelve',
  '0.1.0-alpha.28': 'older-thirteen',
  '0.1.0-alpha.29': 'older-fourteen',
  '0.1.0-alpha.30': 'older-fifteen',
  '0.1.0-alpha.31': 'older-sixteen',
  '0.1.0-alpha.32': 'older-seventeen',
  '0.1.0-alpha.33': 'older-seventeen',
  '0.1.0-alpha.34': 'older-eighteen',
  '0.1.0-alpha.35': 'older-eighteen',
  '0.1.0-alpha.36': 'older-nineteen',
  '0.1.0-alpha.37': 'older-nineteen',
  '0.1.0-alpha.38': 'older-nineteen',
  '0.1.0-alpha.39': 'older-twenty',
  '0.1.0-alpha.40': 'older-twenty',
  '0.1.0-alpha.41': 'older-twenty',
  '0.1.0-alpha.42': 'older-twenty',
  '0.1.0-alpha.43': 'older-twenty',
  '0.1.0-alpha.44': 'older-twenty',
  '0.1.0-alpha.45': 'older-twenty',
  '0.1.0-alpha.46': 'older-twenty',
  '0.1.0-alpha.47': 'older-twenty',
  '0.1.0-alpha.48': 'older-twenty-one',
  '0.1.0-alpha.49': 'older-twenty-one',
  '0.1.0-alpha.50': 'older-twenty-one',
  '0.1.0-alpha.51': 'older-twenty-one',
  '0.1.0-alpha.52': 'older-twenty-one',
  '0.1.0-alpha.53': 'older-twenty-one',
  '0.1.0-alpha.54': 'older-twenty-one',
  '0.1.0-alpha.55': 'older-twenty-one',
  '0.1.0-alpha.57': 'older-twenty-one',
  '0.1.0-alpha.58': 'older-twenty-one',
  '0.1.0-alpha.60': 'older-twenty-one',
  '0.1.0-alpha.61': 'older-twenty-one',
  '0.1.0-alpha.62': 'older-twenty-one',
  '0.1.0-alpha.63': 'older-twenty-one',
  '0.1.0-alpha.64': 'older-twenty-one',
  '0.1.0-alpha.65': 'older-twenty-one',
  '0.1.0-alpha.66': 'older-twenty-one',
};

function olderForm(version) {
  const form = OLDER_FORMS[version];
  if (!form) throw new Error(`no form of a share of ${version}: add it to OLDER_FORMS (D263)`);
  return form;
}

// The views up to 0.1.0-alpha.8 have no line `Version:` in the legend; the
// view of each later version has it (D345).
const NO_VERSION_LINE = new Set(['0.1.0-alpha.2', '0.1.0-alpha.3', '0.1.0-alpha.4', '0.1.0-alpha.5', '0.1.0-alpha.6', '0.1.0-alpha.7', '0.1.0-alpha.8']);

function hasVersionLine(version) {
  return !NO_VERSION_LINE.has(version);
}

module.exports = { formatOne, snapshotThree, snapshotFour, snapshotFive, snapshotSix, snapshotSeven, snapshotSevenBinary, snapshotSevenFormatFive, snapshotEight, snapshotNine, snapshotTen, snapshotTwelve, snapshotThirteen, snapshotFourteen, snapshotFifteen, snapshotSixteen, snapshotSeventeen, snapshotEighteen, snapshotNineteen, snapshotTwenty, snapshotTwentyOne, olderForm, hasVersionLine };
