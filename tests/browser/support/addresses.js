// The pages of 0.1.0-alpha.8 (22a to 22d): the addresses of `addresses-js`,
// the line from a website to its API of `website-api-calls`, the pages of
// `js-pattern-next`, and a Next.js App with 35 pages for the first 30
// items of the card (D314).

const fs = require('node:fs');
const path = require('node:path');
const { ScratchRepo } = require('./repo');

// The number of pages of the large App: more than the 30 of the card.
const NEXT_PAGES = 35;

function nextFiles() {
  const files = {
    'package.json': '{ "name": "catalog", "description": "The catalog on Next.js.", "dependencies": { "next": "^15.0.0", "react": "^19.0.0" } }\n',
    'app/layout.tsx': '// The frame of each page.\n\nexport default function Layout({ children }) { return children; }\n',
  };
  for (let n = 0; n < NEXT_PAGES; n += 1) {
    files[`app/item-${String(n).padStart(2, '0')}/page.tsx`] = `// The page of item ${n}.\n\nexport default function Page() { return null; }\n`;
  }
  // One long route, so that its row wraps in the card.
  files['app/a-long-section-name/with-a-second-long-name/and-a-third/page.tsx'] = '// A long page.\n\nexport default function Page() { return null; }\n';
  return files;
}

function addressPages(scratch, out) {
  const pages = {
    addresses: out(scratch, 'addresses.html'),
    website: out(scratch, 'website.html'),
    next: out(scratch, 'next.html'),
    nextLarge: out(scratch, 'next-large.html'),
  };
  ScratchRepo.ofExample(scratch, 'addresses', 'addresses-js').run(['open', '--out', pages.addresses]);
  ScratchRepo.ofExample(scratch, 'website', 'website-api-calls').run(['open', '--out', pages.website]);
  ScratchRepo.ofExample(scratch, 'next', 'js-pattern-next').run(['open', '--out', pages.next]);
  const large = new ScratchRepo(scratch, 'next-large');
  for (const [file, text] of Object.entries(nextFiles())) {
    fs.mkdirSync(path.join(large.root, path.dirname(file)), { recursive: true });
    fs.writeFileSync(path.join(large.root, file), text);
  }
  large.commitAll();
  large.run(['open', '--out', pages.nextLarge]);
  return pages;
}

module.exports = { NEXT_PAGES, addressPages };
