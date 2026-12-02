import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';

const assets = new URL('../../../public/wasm/v53/', import.meta.url);
const [model, decoder, development] = await Promise.all([
  readFile(new URL('aether_v53_context_resmlp_int8.aeth', assets)),
  readFile(new URL('aether_v53_decoder_int8.aethd', assets)),
  readFile(new URL('../data/v53_dev_regression_60.json', import.meta.url), 'utf8').then(JSON.parse),
]);
const experimental = process.argv[2];
assert.ok(experimental, 'Pass the path to the locally built WASM binary');
const experimentalModel = process.argv[3] ? await readFile(process.argv[3]) : model;
const soakTurns = Number(process.env.AETHER_SOAK_TURNS ?? 0);
assert.ok(Number.isSafeInteger(soakTurns) && soakTurns >= 0);

const tests = [
  ['contrast', 'trading', 'Jangan hitung memakai modal simulasi $10.000, hitungkan risiko 0.75% dari modal realku $16.000!', /\$120\.00/],
  ['decimal', 'trading', 'Risiko 1,75 persen dari modal USD 2.000,50, dengan target profit 5%', /\$35\.01/],
  ['english', 'trading', 'Do not use capital $10,000, calculate 2.5% risk on capital $8,250.40', /\$206\.26/],
  ['legacy', 'trading', 'risk 1% dari modal 2500 dolar berapa maksimal loss?', /\$25\.00/],
  ['ambiguous', 'trading', 'Risiko 1% untuk modal $800 atau modal $900', /berapa modal dalam usd/i],
  ['currency', 'trading', 'Hitung risiko 1% dari modal Rp50.000', /berapa modal dalam usd/i],
  ['domain', 'jokiin', 'Hitung risiko 3% dari modal $700', /terisolasi/i],
];

async function evaluate(path, weights) {
  const { instance } = await WebAssembly.instantiate(await readFile(path), {});
  const wasm = instance.exports;
  function call(method, data) {
    const pointer = wasm.v5_alloc(data.length);
    new Uint8Array(wasm.memory.buffer, pointer, data.length).set(data);
    return wasm[method](pointer, data.length);
  }
  assert.equal(call('v5_load_model_bytes', weights), 0);
  assert.equal(call('v5_load_decoder_bytes', decoder), 0);
  function turn(input) {
    const packed = call('v5_process_json', Buffer.from(JSON.stringify(input)));
    assert.notEqual(packed, 0n, 'WASM rejected the request');
    return JSON.parse(new TextDecoder().decode(new Uint8Array(wasm.memory.buffer,
      Number(packed >> 32n), Number(packed & 0xffffffffn))));
  }
  const cases = tests.map(([id, domain, message, expected]) => {
    const response = turn({ domain, message, userId: 'diagnostic', sessionId: id });
    return { id, passed: expected.test(response.reply), reply: response.reply, intent: response.intent };
  });
  const responses = [];
  const timing = [];
  for (const item of development.items) {
    const start = performance.now();
    const response = turn({ domain: 'jokiin', message: item.prompt, userId: 'development', sessionId: item.sessionGroup });
    timing.push(performance.now() - start);
    responses.push({ id: item.id, reply: response.reply, intent: response.intent });
  }
  timing.sort((a, b) => a - b);
  const linearMemoryBytes = wasm.memory.buffer.byteLength;
  for (let i = 0; i < soakTurns; i++) {
    turn({ domain: 'trading', userId: 'soak', sessionId: 'same-session', message: 'Risiko 1% dari modal USD 750.' });
  }
  return { cases, responses, p95Ms: timing[Math.ceil(timing.length * 0.95) - 1], linearMemoryBytes,
    soak: { turns: soakTurns, growthBytes: wasm.memory.buffer.byteLength - linearMemoryBytes } };
}

const baseline = await evaluate(new URL('aether_v53.wasm', assets), model);
const candidate = await evaluate(experimental, experimentalModel);
const changed = candidate.responses.filter((row, i) =>
  row.reply !== baseline.responses[i].reply || row.intent !== baseline.responses[i].intent);
console.log(JSON.stringify({
  baseline: { ...baseline, responses: undefined }, candidate: { ...candidate, responses: undefined },
  development: { count: development.items.length, changes: changed.map(row => ({
    baseline: baseline.responses.find(item => item.id === row.id), candidate: row,
  })) },
}, null, 2));
assert.ok(candidate.cases.every(test => test.passed), 'A candidate risk diagnostic failed');
