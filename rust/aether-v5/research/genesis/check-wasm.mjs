import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";

const [wasmPath, encoderPath, modelPath, hydrogenPath, validationPath] = process.argv.slice(2);
const asset = relative => readFile(new URL(relative, import.meta.url));
const decoder = await asset("../../../../public/wasm/v53/aether_v53_decoder_int8.aethd");
const wasmBytes = await readFile(wasmPath);
const encoder = await readFile(encoderPath);
const model = await readFile(modelPath);
const decoderStream = new TextDecoder();

async function instance() {
    const { instance } = await WebAssembly.instantiate(wasmBytes);
    const s = instance.exports;
    function write(bytes, genesis = false) {
        const ptr = genesis ? s.genesis_input(bytes.length) : s.v5_alloc(bytes.length);
        assert.notEqual(ptr, 0);
        new Uint8Array(s.memory.buffer, ptr, bytes.length).set(bytes);
        return [ptr, bytes.length];
    }
    function payload(packed) {
        return new Uint8Array(s.memory.buffer, Number(packed >> 32n), Number(packed & 0xffffffffn));
    }
    assert.equal(s.v5_load_model_bytes(...write(encoder)), 0);
    assert.equal(s.v5_load_decoder_bytes(...write(decoder)), 0);
    return {
        s, write,
        turn: (domain, sessionId, message) => JSON.parse(decoderStream.decode(payload(s.v5_process_json(
            ...write(Buffer.from(JSON.stringify({ domain, sessionId, message, userId: "regression" }))))))),
        raw: (prompt, limit) => {
            write(Buffer.from(prompt), true);
            const started = performance.now();
            assert.equal(s.genesis_start_raw(limit), 0);
            const chunks = [];
            let firstMs = null;
            for (let p; (p = s.genesis_next_raw()) !== 0n;) {
                firstMs ??= performance.now() - started;
                chunks.push(Buffer.from(payload(p)));
            }
            return { text: Buffer.concat(chunks).toString("utf8"), count: chunks.length, firstMs, elapsedMs: performance.now() - started };
        },
    };
}

const baseline = await instance();
const genesis = await instance();
const corrupt = Buffer.from(model);
corrupt[corrupt.length - 12] ^= 2;
genesis.write(corrupt, true);
assert.equal(genesis.s.genesis_load(), -1);
genesis.write(model, true);
assert.equal(genesis.s.genesis_load(), 0);
const raw = genesis.raw("C:\nE:\nU:Halo! Bisa bantu?\nA:", 24);
assert.ok(raw.count > 0 && raw.count <= 24);
const truncated = genesis.raw("word ".repeat(730) + "C:\nE:\nU:Halo! Bisa bantu?\nA:", 7);
assert.ok(truncated.count <= 7);
assert.equal(genesis.s.genesis_start_raw(65), -1);
assert.equal(genesis.s.genesis_next_raw(), 0n);

const phase1Tests = [
    ["contrast", "trading", "Jangan hitung memakai modal simulasi $10.000, hitungkan risiko 0.75% dari modal realku $16.000!", /\$120\.00/],
    ["decimal", "trading", "Risiko 1,75 persen dari modal USD 2.000,50, dengan target profit 5%", /\$35\.01/],
    ["english", "trading", "Do not use capital $10,000, calculate 2.5% risk on capital $8,250.40", /\$206\.26/],
    ["legacy", "trading", "risk 1% dari modal 2500 dolar berapa maksimal loss?", /\$25\.00/],
    ["ambiguity", "trading", "Risiko 1% untuk modal $800 atau modal $900", /(?:modal|capital).*USD.*\?$/i],
    ["currency", "trading", "Hitung risiko 1% dari modal Rp50.000", /(?:modal|capital).*USD.*\?$/i],
    ["isolation", "jokiin", "Hitung risiko 3% dari modal $700", /terisolasi/i],
];
const diagnostics = phase1Tests.map(([id, domain, prompt, expected]) => {
    const out = genesis.turn(domain, "diagnostic-" + id, prompt);
    return { id, intentionalFactMatches: expected.test(out.reply), accepted: out.genesis_accepted ?? null };
});
assert.ok(diagnostics.every(caseResult => caseResult.intentionalFactMatches));
const dev = JSON.parse(await asset("../../data/v53_dev_regression_60.json"));
const replay = (rows, namespace, jokiinOnly) => {
    let changed = 0;
    let accepted = 0;
    let attempted = 0;
    let verified = 0;
    const cases = [];
    for (const row of rows) {
        const domain = row.domain ?? "jokiin";
        if (jokiinOnly && domain !== "jokiin") continue;
        const session = namespace + "-" + row.sessionGroup;
        const a = baseline.turn(domain, session, row.prompt);
        const b = genesis.turn(domain, session, row.prompt);
        changed += Number(a.reply !== b.reply);
        verified += Number(b.verified_passed);
        accepted += Number(b.genesis_accepted === true);
        attempted += Number(typeof b.genesis_accepted === "boolean");
        if (a.reply !== b.reply) cases.push(row.id);
    }
    return { count: jokiinOnly ? rows.filter(row => (row.domain ?? "jokiin") === "jokiin").length : rows.length,
        changed, accepted, attempted, verified, changedIds: cases };
};
const regression = replay(dev.items, "regression", false);
const hydrogen = {};
if (hydrogenPath) {
    for (const n of [100, 200]) {
        const source = JSON.parse(await readFile(join(hydrogenPath, `v53_independent_stress${n}_raw.json`), "utf8"));
        hydrogen[n] = replay(source.results, `hydrogen-${n}`, true);
    }
}
const alignment = [];
if (validationPath) {
    const expectedAmounts = ["112.50", "202.24", "60.52", "146.00", "104.65", "262.70", "76.73", "141.91"];
    const rows = (await readFile(validationPath, "utf8")).trim().split("\n").map(line => JSON.parse(line)).filter(row => row.kind);
    for (const [i, row] of rows.entries()) {
        const message = row.prompt.split("\nU:")[1].replace(/\nA:$/, "");
        const base = baseline.turn("trading", `alignment-${i}`, message);
        const aligned = genesis.turn("trading", `alignment-${i}`, message);
        const expected = row.kind === "risk" ? "$" + expectedAmounts[i] : null;
        const correct = reply => expected ? reply.includes(expected) : /(?:modal|capital).*USD.*\?$/i.test(reply);
        alignment.push({ id: i, kind: row.kind, lang: row.lang, expected, message, baseline: base.reply,
            generator: genesis.raw(row.prompt, 40), reply: aligned.reply, accepted: aligned.genesis_accepted ?? null,
            baselineCorrect: correct(base.reply), finalCorrect: correct(aligned.reply) });
    }
}
console.log(JSON.stringify({ raw, truncated, diagnostics, regression, hydrogen, alignment, linearMemoryBytes: genesis.s.memory.buffer.byteLength,
    baselineLinearMemoryBytes: baseline.s.memory.buffer.byteLength,
    wasmBytes: wasmBytes.length, encoderBytes: encoder.length, gruBytes: decoder.length, modelBytes: model.length,
    activeBytes: wasmBytes.length + encoder.length + decoder.length + model.length }, null, 2));
