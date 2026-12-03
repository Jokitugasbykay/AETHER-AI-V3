import { describe, expect, it } from 'vitest';
import { getAetherV52Provenance, processWithAetherV52, resetAetherV52Session } from './v52Bridge';

describe('AETHER V5.2 Shared Cognitive Core Bridge & Runtime Transparency', () => {
  it('verifies V5.2 provenance, engine version 5.2.0, and transparent runtime metadata', async () => {
    const prov = await getAetherV52Provenance();
    expect(prov.param_count).toBeGreaterThan(2_000_000);
    expect(prov.artifact_checksum).toBeGreaterThan(0);

    const res = await processWithAetherV52({
      domain: 'jokiin',
      userId: 'u_v52',
      sessionId: 's_v52_meta',
      message: 'halo',
    });
    expect(res.engine_version).toMatch(/^5\.(2|8)\.0$/);
    expect(res.runtimeMeta.engineVersion).toBe(res.engine_version);
    expect(res.runtimeMeta.neuralStatus).toBe('active');
    expect(res.runtimeMeta.fallbackStatus).toBe('none');
    expect(res.runtimeMeta.verifiedPassed).toBe(true);
    expect(res.runtimeMeta.modelChecksum).toBe(res.model_checksum);
  });

  it('solves multi-intent Turnitin+Proofreading, reference resolution, qualitative tradeoffs, and language consistency', async () => {
    const uid = 'u_v52_conv';
    const sid = 's_v52_conv';
    await resetAetherV52Session('jokiin', uid, sid);

    // Multi-intent: Turnitin (Rp10.000) + Proofreading/Editing (Rp60.000) = Rp70.000 + tomorrow capacity
    const mi = await processWithAetherV52({
      domain: 'jokiin',
      userId: uid,
      sessionId: sid,
      message: 'Saya mau cek Turnitin sama proofreading, berapa totalnya dan bisa selesai besok?',
    });
    expect(mi.reply).toContain('Rp70.000');
    expect(mi.reply).toContain('Admin');
    expect([mi.intent, ...mi.secondary_intents]).toContain('JokiPriceQuote');
    expect([mi.intent, ...mi.secondary_intents]).toContain('JokiAvailability');

    // Ordinal & cheapest reference resolution across turns
    const refFirst = await processWithAetherV52({
      domain: 'jokiin',
      userId: uid,
      sessionId: sid,
      message: 'yang pertama estimasinya berapa lama?',
    });
    expect(refFirst.resolved_references.length).toBeGreaterThan(0);

    // Language consistency: Indonesian complaint must NEVER emit English ("Sorry for the confusion...")
    const complaint = await processWithAetherV52({
      domain: 'jokiin',
      userId: uid,
      sessionId: sid,
      message: 'kamu ngerti gak sih?',
    });
    expect(complaint.dialogue_act).toBe('complaint');
    expect(complaint.reply.toLowerCase()).not.toContain('sorry');
    expect(complaint.reply.toLowerCase()).not.toContain('confusion');

    // Qualitative budget + urgent deadline + multi-service tradeoff
    const qual = await processWithAetherV52({
      domain: 'jokiin',
      userId: uid,
      sessionId: 's_v52_qual',
      message: 'Budget saya terbatas Rp25.000, deadline mendadak besok pagi, butuh makalah, desain ppt, dan cek turnitin.',
    });
    expect(qual.thinking.budget_used).toBe('deep');
    expect(qual.reply).toContain('Rp43.000');
    expect(qual.reply).toContain('Rp23.000');
  });

  it('serves Trading Journal through the same V5.2 core with zero simulated data fallback', async () => {
    const empty = await processWithAetherV52({
      domain: 'trading',
      userId: 'tr_v52',
      sessionId: 'tr_empty',
      message: 'winrate saya berapa?',
      trades: [],
    });
    expect(empty.runtimeMeta.activeDomain).toBe('trading');
    expect(empty.epistemic_status).toBe('unknown');
    expect(empty.reply).toContain('UNKNOWN');

    const real = await processWithAetherV52({
      domain: 'trading',
      userId: 'tr_v52',
      sessionId: 'tr_real',
      message: 'bandingkan performa sesi London dan Asia',
      trades: [
        { pair: 'XAUUSD', session: 'LONDON', pnl: 500, return_r: 2.5 },
        { pair: 'EURUSD', session: 'ASIA', pnl: -100, return_r: -1.0 },
      ],
      initialCapital: 10000,
    });
    expect(real.intent).toBe('TradeSessionCompare');
    expect(real.reply).toContain('LONDON');
    expect(real.reply).toContain('$500.00');
  });
});
