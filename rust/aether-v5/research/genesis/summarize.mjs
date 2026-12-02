import { readFileSync } from "node:fs";
import assert from "node:assert/strict";

// Predefined concepts for the 14 authored validation dialogues, in file order.
const required = [
    [/\b(?:hi|hello)\b/i, /\b(?:help|assist)\b/i],
    [/\b(?:halo|hai)\b/i, /bantu/i],
    [/\b(?:take care|goodbye|see you|glad I could help|you're welcome)\b/i],
    [/sampai jumpa|senang bisa membantu|sama-sama/i],
    [/balai warga/i],
    [/\blibrary\b/i],
    [/47[.,]250/],
    [/47[.,]250/],
    [/biru laut/i],
    [/hijau lumut/i],
    [/kapasitas|jumlah kursi/i, /belum|tidak diketahui|tak diketahui/i],
    [/capacity|seating/i, /cannot|can't|unknown|not known/i],
    [/senyap|tanpa suara/i],
    [/\baudible\b|sound on|turn on.*sound/i],
];

const stats = data => {
    const samples = data.filter(Number.isFinite).sort((a, b) => a - b);
    return samples[Math.floor(samples.length / 2)] ?? null;
};

const models = process.argv.slice(2).map(path => {
    const run = JSON.parse(readFileSync(path, "utf8"));
    assert.equal(run.cases.length, required.length);
    const answers = run.cases.map((test, i) => {
        const hits = required[i].every(pattern => pattern.test(test.raw));
        return hits && !test.rawUnsupportedNumeric;
    });
    const subtotal = (families) => run.cases.filter((c, i) => families.includes(c.family) && answers[i]).length;
    return {
        model: run.model, replyPerplexity: run.replyPerplexity, bitsPerTargetByte: run.bitsPerTargetByte,
        unknownTargets: run.unknownTargets, tokensScored: run.tokensScored,
        answerConcepts: answers.filter(Boolean).length, answerDenominator: answers.length,
        contextRetention: subtotal(["location-choice", "reference-color"]),
        implicit: subtotal(["implicit-sound"]),
        unsupportedNumericCases: run.cases.filter(test => test.rawUnsupportedNumeric).length,
        repeatedTrigrams: run.cases.reduce((sum, row) => sum + row.repeatedTrigrams, 0),
        trigrams: run.cases.reduce((sum, row) => sum + row.trigrams, 0),
        ttftMedianMs: stats(run.cases.map(row => row.ttftMs)),
        tokensPerSecondMedian: stats(run.cases.map(row => row.tokens / row.seconds)),
        peakDeltaBytes: run.peakDeltaBytes,
        cacheProbe: run.cacheProbe ?? null,
        decoderBytes: run.bytes,
    };
});

console.log(JSON.stringify(models, null, 2));
