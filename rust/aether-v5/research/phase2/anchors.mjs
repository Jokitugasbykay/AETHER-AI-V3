export function readAnchors(bytes, originalRows) {
  const dimension = 384;
  const count = bytes.readUInt32LE(0);
  const anchors = new Map();
  for (let i = 0; i < count; i++) {
    const base = 4 + i * (4 + dimension * 4);
    const row = originalRows[bytes.readUInt32LE(base)];
    const vector = Array.from({ length: dimension }, (_, j) => bytes.readFloatLE(base + 4 + j * 4));
    const norm = Math.hypot(...vector);
    if (row && Number.isFinite(norm) && norm > 0) anchors.set(row.text, vector.map(value => value / norm));
  }
  return anchors;
}

export function cosine(a, b) {
  let score = 0;
  for (let k = 0; k < a.length; k++) score += a[k] * b[k];
  return score;
}
