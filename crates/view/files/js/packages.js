// The one package on the box of a service or a data store (D442, D443).

// The manifests of the reader of each kind of App.
const MANIFESTS = { ruby: /(^|\/)(Gemfile|[^/]+\.gemspec)$/, js: /(^|\/)package\.json$/, go: /(^|\/)go\.mod$/, crate: /(^|\/)Cargo\.toml$/ };

// For each part of a picture, the readers of the Apps that use it, most
// Apps first.
function userReaders(parts, relations, shown) {
  const counts = new Map();
  for (const { from, to } of relations) {
    if (!shown.has(to)) continue;
    let part = parts.get(from);
    let reader;
    for (; part && !reader; part = parts.get(part.parent)) {
      const kind = part.name.split(':')[0];
      if (part.role === 'app' || kind.endsWith('-app')) reader = kind.split('-')[0];
    }
    if (!MANIFESTS[reader]) continue;
    const own = counts.get(to) || new Map();
    counts.set(to, own.set(reader, (own.get(reader) || 0) + 1));
  }
  return new Map([...counts].map(([name, own]) => [name, [...own].sort((a, b) => b[1] - a[1]).map(([reader]) => reader)]));
}

// No version; first a package of the reader of the Apps that use the
// part. The name is whole; ` in <manifest>` goes when the line does not
// fit. A character is 6.6 px (the widest font).
function packageWords(part, width, lines, readers) {
  const packages = part.facts.filter((fact) => fact.name === 'package');
  const manifest = (fact) => fact.value.split(' in ').pop();
  const fact = (readers || []).map((reader) => packages.find((own) => MANIFESTS[reader].test(manifest(own)))).find(Boolean) || packages[0];
  if (!fact) return null;
  const room = Math.floor(width / 6.6);
  const name = fact.value.split(' ')[0];
  let [count, used] = [1, 0];
  for (const size of [7, name.length + 1, 2, manifest(fact).length]) {
    const end = used && used + 1 + size;
    if (used && end <= room) used = end;
    else {
      count += (used ? 1 : 0) + Math.ceil(size / room) - 1;
      used = size - (Math.ceil(size / room) - 1) * room;
    }
  }
  const tail = fact.value.includes(' in ') && count <= lines ? ` in ${manifest(fact)}` : '';
  return ['package ', element('code', name.length < room ? 'whole' : null, name), tail];
}
