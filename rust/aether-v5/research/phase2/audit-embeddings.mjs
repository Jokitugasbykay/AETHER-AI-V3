import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { cosine, readAnchors } from './anchors.mjs';

const [original, rebuilt, output] = process.argv.slice(2);
const readRows = path => readFileSync(path, 'utf8').trim().split(/\r?\n/).map(JSON.parse);
const originalRows = readRows(join(original, 'v53_train.jsonl'));
const records = new Map();
for (const split of ['train', 'validation', 'development']) {
  for (const row of readRows(join(rebuilt, `${split}.jsonl`))) records.set(row.text, { ...row, split });
}
const bytes = readFileSync(join(original, 'v53_e5_train_anchors.bin'));
const count = bytes.readUInt32LE(0);
const anchors = [];
for (const [text, vector] of readAnchors(bytes, originalRows)) {
  const row = records.get(text);
  if (row) anchors.push({ row, vector });
}
let compared = 0;
const pairs = [];
for (const [i, a] of anchors.entries()) {
  for (let j = 0; j < i; j++) {
    const b = anchors[j];
    if (a.row.split === b.row.split) continue;
    compared++;
    const score = cosine(a.vector, b.vector);
    if (score < 0.92) continue;
    const describe = ({ text, intent, familyId, split }) => ({ text, intent, familyId, split });
    pairs.push({ cosine: score, a: describe(a.row), b: describe(b.row) });
  }
}
pairs.sort((a, b) => b.cosine - a.cosine);
const result = { originalAnchors: count, retainedAnchors: anchors.length, compared,
  threshold: 0.92, pairs, atOrAbove096: pairs.filter(pair => pair.cosine >= 0.96).length };
writeFileSync(output, JSON.stringify(result, null, 2));
console.log({ ...result, pairs: pairs.length, topFive: pairs.slice(0, 5) });
