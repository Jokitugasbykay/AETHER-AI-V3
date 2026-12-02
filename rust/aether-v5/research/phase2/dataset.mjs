import { createHash } from 'node:crypto';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { cosine, readAnchors } from './anchors.mjs';

const [data, hydrogen, out] = process.argv.slice(2);
const bytes = path => readFileSync(path);
const hash = value => createHash('sha256').update(value).digest('hex');
const json = path => JSON.parse(bytes(path));
const jsonl = path => bytes(path).toString().trim().split(/\r?\n/).map(line => JSON.parse(line));
const norm = text => text.normalize('NFKC').toLowerCase().trim().replace(/\s+/g, ' ');
const surface = text => norm(text).replace(/[^\p{L}\p{N}%]+/gu, ' ').trim()
  .replace(/(?:\s+(?:ya|dong|kak|min|nih|sih|deh|aja|tolong))+$/u, '');
const aliases = { nggak: 'tidak', gak: 'tidak', ga: 'tidak', gk: 'tidak', enggak: 'tidak', jangan: 'jangan', brp: 'berapa', hrg: 'harga', tarif: 'harga', biaya: 'harga', ongkos: 'harga', saya: 'aku', gue: 'aku', gw: 'aku', anda: 'kamu', utk: 'untuk', yg: 'yang', pakai: 'gunakan', pake: 'gunakan', profit: 'laba', untung: 'laba', risk: 'risiko', capital: 'modal' };
const semantic = text => surface(text)
  .replace(/^(?:mohon penjelasannya|mau memastikan info|permisi tanya|info dong|tolong info|mau tanya dong|mau tanya|mahasiswa mau cek) /u, '')
  .split(' ').map(word => aliases[word] ?? word).join(' ');
const labels = row => JSON.stringify([row.intent, row.dialogue_act, [...row.secondary].sort(), [...row.facets].sort()]);
const trainPath = join(data, 'v53_train.jsonl');
const valPath = join(data, 'v53_val.jsonl');
const train = jsonl(trainPath);
const val = jsonl(valPath);
const inherited = [...train, ...val];
const extraPath = new URL('compositional.jsonl', import.meta.url);
const extra = jsonl(extraPath);
const excluded = [100, 200].flatMap(n => json(join(hydrogen, `v53_independent_stress${n}_frozen.json`)).questions.map(q => q.prompt));
excluded.push(...json(join(data, 'v53_dev_regression_60.json')).items.map(q => q.prompt));
const anchors = joined => new Set(joined.map(row => norm(row.text)));
const trainNorm = anchors(train);
const trainSurface = new Set(train.map(row => surface(row.text)));
const original = {
  rows: inherited.length,
  exactDuplicates: inherited.length - new Set(inherited.map(row => row.text)).size,
  normalizedDuplicates: inherited.length - anchors(inherited).size,
  surfaceDuplicates: inherited.length - new Set(inherited.map(row => surface(row.text))).size,
  semanticProxyDuplicates: inherited.length - new Set(inherited.map(row => semantic(row.text))).size,
  valNormalizedCollisions: val.filter(row => trainNorm.has(norm(row.text))).length,
  valSurfaceCollisions: val.filter(row => trainSurface.has(surface(row.text))).length,
};

const bySurface = Map.groupBy(inherited, row => surface(row.text));
let conflicts = 0;
let removedConflictRows = 0;
const conflictingGroups = [];
const rows = [];
for (const group of bySurface.values()) {
  const explicit = group.filter(row => row.facets.length);
  const resolved = group.map(row => explicit.length && !row.facets.length ? { ...row, facets: explicit[0].facets } : row);
  if (new Set(resolved.map(labels)).size > 1) {
    conflicts++;
    removedConflictRows += group.length;
    conflictingGroups.push(group.map(({ text, intent, dialogue_act, secondary, facets, source }) => ({ text, intent, dialogue_act, secondary, facets, source })));
    continue;
  }
  rows.push(explicit[0] ?? group[0]);
}
rows.push(...extra.map(row => ({ secondary: [], facets: [], source: 'phase2_authored', ...row })));

const records = [...rows.map(row => row.text), ...excluded];
const roots = records.map((_, i) => i);
function find(i) {
  while (i !== roots[i]) {
    roots[i] = roots[roots[i]];
    i = roots[i];
  }
  return i;
}
function merge(i, j) {
  const a = find(i), b = find(j);
  roots[Math.max(a, b)] = Math.min(a, b);
}

const aliasesSeen = new Map(), authoredFamilies = new Map(), postings = new Map();
const tokenize = text => new Set(semantic(text).split(' ').filter(Boolean));
const tokens = records.map(tokenize);
let nearLinks = 0, semanticLinks = 0;
for (const [i, text] of records.entries()) {
  const key = semantic(text);
  if (aliasesSeen.has(key)) {
    merge(i, aliasesSeen.get(key));
    semanticLinks++;
  }
  aliasesSeen.set(key, i);
  const family = rows[i]?.family;
  if (family) {
    if (authoredFamilies.has(family)) merge(i, authoredFamilies.get(family));
    authoredFamilies.set(family, i);
  }
  const words = tokens[i];
  const shared = new Map();
  for (const word of words) {
    const previous = postings.get(word) ?? [];
    for (const j of previous) shared.set(j, (shared.get(j) ?? 0) + 1);
    previous.push(i);
    postings.set(word, previous);
  }
  for (const [j, count] of shared) {
    // ponytail: lexical proxy. Review paraphrases with little shared vocabulary separately.
    if (count >= 4 && count / (words.size + tokens[j].size - count) >= 0.78) {
      nearLinks++;
      merge(i, j);
    }
  }
}

const anchorPath = join(data, 'v53_e5_train_anchors.bin');
const vectors = readAnchors(bytes(anchorPath), train);
const anchored = rows.flatMap((row, i) => vectors.has(row.text) ? [{ i, row, vector: vectors.get(row.text) }] : []);
let embeddingLinks = 0;
for (const [i, a] of anchored.entries()) {
  for (let j = 0; j < i; j++) {
    const b = anchored[j];
    if (a.row.intent === b.row.intent && find(a.i) !== find(b.i) && cosine(a.vector, b.vector) >= 0.94) {
      merge(a.i, b.i);
      embeddingLinks++;
    }
  }
}

const excludedRoots = new Set(excluded.map((_, i) => find(i + rows.length)));
const splitRows = { train: [], validation: [], development: [] };
const reserved = new Map();
rows.forEach((row, i) => {
  if (row.requestedSplit) {
    const root = find(i);
    if (reserved.has(root) && reserved.get(root) !== row.requestedSplit) throw new Error(`Conflicting authored split for ${row.family}`);
    reserved.set(root, row.requestedSplit);
  }
});
let quarantined = 0;
for (const [i, row] of rows.entries()) {
  const root = find(i);
  if (excludedRoots.has(root)) {
    quarantined++;
    continue;
  }
  const familyId = hash(semantic(records[root])).slice(0, 20);
  const bucket = parseInt(familyId.slice(0, 8), 16) % 100;
  const split = reserved.get(root) ?? (bucket < 80 ? 'train' : bucket < 90 ? 'validation' : 'development');
  splitRows[split].push({ ...row, familyId });
}
const bySplit = Object.entries(splitRows).map(([split, samples]) => [split, new Set(samples.map(row => row.familyId))]);
for (const [i, [split, families]] of bySplit.entries()) {
  for (const [other, otherFamilies] of bySplit.slice(i + 1)) {
    if (families.intersection(otherFamilies).size) throw new Error(`Leakage: ${split}/${other}`);
  }
}

mkdirSync(out, { recursive: true });
const splits = {};
for (const [split, samples] of Object.entries(splitRows)) {
  const contents = samples.map(row => JSON.stringify(row)).join('\n') + '\n';
  writeFileSync(join(out, `${split}.jsonl`), contents);
  splits[split] = {
    rows: samples.length, sha256: hash(contents), families: new Set(samples.map(row => row.familyId)).size,
    authored: samples.filter(row => row.source === 'phase2_authored').length,
    normalizedOverlapWithOriginalTrain: samples.filter(row => trainNorm.has(norm(row.text))).length,
    labels: Object.fromEntries([...Map.groupBy(samples, row => row.intent)].map(([label, group]) => [label, group.length])),
  };
}
writeFileSync(join(out, 'label-conflicts.json'), JSON.stringify(conflictingGroups, null, 2));
const manifest = {
  algorithm: 'surface dedup; connective-prefix and alias normalization; token-set Jaccard >= 0.78 with >= 4 common words; E5 indexed same-intent cosine >= 0.94; transitive families; hash buckets 80/10/10; authored family reservations',
  sources: [trainPath, valPath, extraPath, anchorPath].map(path => ({ name: String(path).split(/[/\\]/).pop(), sha256: hash(bytes(path)) })),
  excludedSources: ['Stress-100', 'Stress-200', 'V5.3 dev regression 60'],
  original, semanticLinks, nearLinks, embeddingLinks, retainedEmbeddingAnchors: anchored.length,
  conflicts, removedConflictRows, quarantined, excludedInputs: excluded.length,
  familyOverlap: 0, splits,
};
writeFileSync(join(out, 'dataset-manifest.json'), JSON.stringify(manifest, null, 2));
console.log(JSON.stringify(manifest, null, 2));
