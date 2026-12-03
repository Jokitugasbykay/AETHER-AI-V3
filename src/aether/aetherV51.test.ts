import { describe, expect, it } from 'vitest';
import { getAetherV51Provenance, processWithAetherV51 } from './v51Bridge';

describe('AETHER V5.1 Local Rust/WASM Cognitive Core Integration (Opus/Fable Gate)', () => {
  it('loads verified INT8 V5.1 encoder + GRU decoder with valid provenance', async () => {
    const prov = await getAetherV51Provenance();
    expect(prov.architecture).toContain('V5.1');
    expect(prov.param_count).toBeGreaterThan(2_000_000);
    expect(prov.teacher_license).toContain('Apache-2.0');
    expect(prov.teacher_license).toContain('MIT');
  });

  it('handles conversational cognition, multi-step constraint deduction, correction recovery, and OOD cleanly', async () => {
    const uid = 'vitest_joki_user';
    const sid = 'vitest_joki_session_1';

    const ack = await processWithAetherV51({ domain: 'jokiin', userId: uid, sessionId: sid, message: 'oh ok' });
    expect(ack.dialogue_act).toBe('acknowledgement');
    expect(ack.intent).not.toBe('OutOfDomain');
    expect(ack.verified_passed).toBe(true);

    const hes = await processWithAetherV51({ domain: 'jokiin', userId: uid, sessionId: sid, message: 'ee bentar' });
    expect(hes.dialogue_act).toBe('hesitation');
    expect(hes.intent).not.toBe('OutOfDomain');

    const c4 = await processWithAetherV51({
      domain: 'jokiin',
      userId: uid,
      sessionId: sid,
      message: 'Harga layanan adalah Rp2.000 per lembar, minimal 10 lembar. Aku butuh 8 lembar dan budgetku Rp15.000, cukup gak?',
    });
    expect(c4.thinking.auto_escalated).toBe(true);
    expect(c4.thinking.budget_used).toBe('deep');
    expect(c4.derived_final_cost).toBe(20000);
    expect(c4.derived_budget_sufficient).toBe(false);
    expect(c4.reply).toContain('Rp20.000');
    expect(c4.reply).toContain('Rp5.000');

    const rev = await processWithAetherV51({
      domain: 'jokiin',
      userId: uid,
      sessionId: sid,
      message: 'kalau budgetku jadi Rp25.000 cukup gak?',
    });
    expect(rev.derived_final_cost).toBe(20000);
    expect(rev.derived_budget_sufficient).toBe(true);
    expect(rev.reply).toContain('Rp25.000');

    const corr = await processWithAetherV51({
      domain: 'jokiin',
      userId: uid,
      sessionId: sid,
      message: 'bukan itu maksudku',
    });
    expect(corr.dialogue_act).toBe('correction');
    expect(corr.reply).not.toContain('Rp20.000');

    const ood = await processWithAetherV51({
      domain: 'jokiin',
      userId: uid,
      sessionId: sid,
      message: 'mengapa daun tumbuhan berwarna hijau secara biologis?',
    });
    expect(ood.intent).toBe('OutOfDomain');
    expect(ood.epistemic_status).toBe('unknown');

    const thanks = await processWithAetherV51({
      domain: 'jokiin',
      userId: uid,
      sessionId: sid,
      message: 'makasih ya',
    });
    expect(thanks.dialogue_act).toBe('gratitude');
    expect(thanks.reply).not.toContain('REGULER (Makalah');
  });

  it('enforces Trading deterministic analytics, zero simulated fallback on empty data, and cross-domain isolation', async () => {
    const withData = await processWithAetherV51({
      domain: 'trading',
      userId: 'trader_a',
      sessionId: 'tr_sess_1',
      message: 'sesi mana yang paling bagus performanya?',
      trades: [
        { pair: 'XAUUSD', session: 'London', pnl: 420, return_r: 2.1 },
        { pair: 'EURUSD', session: 'Asia', pnl: -150, return_r: -1.0 },
      ],
      initialCapital: 10000,
    });
    expect(withData.intent).toBe('TradeSessionCompare');
    expect(withData.reply).toContain('LONDON');
    expect(withData.reply).toContain('$420.00');

    // Separate user with NO trades must NEVER inherit trader_a data or fabricate numbers
    const emptyUser = await processWithAetherV51({
      domain: 'trading',
      userId: 'trader_b',
      sessionId: 'tr_sess_empty',
      message: 'winrate saya berapa?',
    });
    expect(emptyUser.intent).toBe('TradeMetricSummary');
    expect(emptyUser.epistemic_status).toBe('unknown');
    expect(emptyUser.reply).toContain('UNKNOWN');
    expect(emptyUser.reply).not.toContain('420');
  });

  it('rejects missing session/user namespace identifiers', async () => {
    await expect(
      processWithAetherV51({ domain: 'jokiin', userId: '', sessionId: 's1', message: 'halo' })
    ).rejects.toThrow(/namespace isolation/i);
  });
});
