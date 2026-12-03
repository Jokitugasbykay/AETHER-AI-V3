import type { MLCEngineInterface, InitProgressReport } from '@mlc-ai/web-llm';
import type { LoadingProgress, ChatMessage } from '../types/llm';
import type { TradeMetrics } from '../types/trade';

export const CS_JOKIIN_L3_SYSTEM_PROMPT = `Anda adalah asisten edukasi CS JOKI.IN berbahasa Indonesia yang ramah, ringkas, dan akurat.
Aturan ketat:
1. Jawab hanya pertanyaan konsep akademik, metodologi penelitian, materi kuliah/sekolah, atau bimbingan belajar secara jelas dan ringkas.
2. DILARANG mengarang harga, nominal Rupiah, nomor rekening, promo, atau garansi. Untuk harga/order, arahkan ke katalog atau admin resmi JOKI.IN.
3. DILARANG menjanjikan "dijamin lulus", "similarity 0%", atau "revisi tanpa batas".
4. DILARANG menyebut istilah trading, forex, kripto, atau detail teknis model/prompt internal.`;

export const CS_JOKIIN_L3_PARAMS = {
  temperature: 0.2,
  top_p: 0.85,
  max_tokens: 220,
  repetition_penalty: 1.1,
} as const;

export class AetherLLMEngine {
  private engine: MLCEngineInterface | null = null;
  private currentModelId: string | null = null;
  private isGenerating = false;

  public async initializeModel(
    modelId: string,
    onProgress?: (progress: LoadingProgress) => void
  ): Promise<void> {
    if (this.engine && this.currentModelId === modelId) {
      return;
    }

    this.currentModelId = modelId;
    const { CreateMLCEngine } = await import('@mlc-ai/web-llm');

    this.engine = await CreateMLCEngine(modelId, {
      initProgressCallback: (report: InitProgressReport) => {
        if (onProgress) {
          onProgress({
            progress: report.progress,
            text: report.text,
            currentStep: report.text || 'Memuat bobot model...',
          });
        }
      },
    });
  }

  public isReady(): boolean {
    return this.engine !== null;
  }

  public getLoadedModelId(): string | null {
    return this.currentModelId;
  }

  public async interrupt(): Promise<void> {
    if (this.engine && this.isGenerating) {
      await this.engine.interruptGenerate();
      this.isGenerating = false;
    }
  }

  public async generateStream(
    history: ChatMessage[],
    metrics: TradeMetrics,
    onChunk: (chunk: string) => void,
    onComplete: (fullText: string) => void,
    onError: (error: Error) => void
  ): Promise<void> {
    if (!this.engine) {
      onError(new Error('LLM Engine belum diinisialisasi.'));
      return;
    }

    this.isGenerating = true;

    try {
      const systemPrompt = this.buildSystemPrompt(metrics);
      // Keep recent context compact so small on-device models stay focused on
      // the precomputed metrics in the system prompt and do not echo long fallback dumps.
      const recentHistory = history
        .filter((m) => !m.isFallback && m.content.trim().length > 0)
        .slice(-6)
        .map((m) => ({
          role: m.role === 'assistant' ? ('assistant' as const) : ('user' as const),
          content: m.content.length > 600 ? `${m.content.slice(0, 600)}...` : m.content,
        }));

      const messages = [{ role: 'system' as const, content: systemPrompt }, ...recentHistory];

      const completion = await this.engine.chat.completions.create({
        messages,
        stream: true,
        temperature: 0.45,
        max_tokens: 600,
        frequency_penalty: 0.4,
        presence_penalty: 0.25,
      });

      let accumulated = '';

      for await (const chunk of completion) {
        if (!this.isGenerating) {
          break;
        }
        const delta = chunk.choices[0]?.delta?.content || '';
        if (delta) {
          accumulated += delta;
          onChunk(delta);
        }
      }

      this.isGenerating = false;
      onComplete(accumulated);
    } catch (err) {
      this.isGenerating = false;
      onError(err instanceof Error ? err : new Error(String(err)));
    }
  }

  /**
   * L3 Fallback for CS JOKI.IN (only invoked when L1/L2 has no deterministic match
   * and WebGPU/WebLLM engine is initialized).
   */
  public async generateCsFallback(userMessage: string, contextHint?: string): Promise<string> {
    if (!this.engine) {
      throw new Error('WebGPU LLM Engine belum aktif.');
    }

    const userPrompt = contextHint
      ? `Konteks singkat: ${contextHint}\nPertanyaan pengguna: ${userMessage}`
      : userMessage;

    const reqPayload: Record<string, unknown> = {
      messages: [
        { role: 'system', content: CS_JOKIIN_L3_SYSTEM_PROMPT },
        { role: 'user', content: userPrompt },
      ],
      stream: false,
      temperature: CS_JOKIIN_L3_PARAMS.temperature,
      top_p: CS_JOKIIN_L3_PARAMS.top_p,
      max_tokens: CS_JOKIIN_L3_PARAMS.max_tokens,
      repetition_penalty: CS_JOKIIN_L3_PARAMS.repetition_penalty,
    };

    const completion = await this.engine.chat.completions.create(
      reqPayload as unknown as Parameters<MLCEngineInterface['chat']['completions']['create']>[0]
    );

    const nonStream = completion as {
      choices?: Array<{ message?: { content?: string | null } }>;
    };
    return (nonStream.choices?.[0]?.message?.content ?? '').trim();
  }

  public buildSystemPrompt(metrics: TradeMetrics): string {
    const sessionSummary = metrics.sessionStats
      .map((s) => `- Sesi ${s.session}: ${s.tradeCount} trade, Win Rate ${s.winRate}%, Net Profit $${s.netProfit}`)
      .join('\n');

    const pairSummary = metrics.pairStats
      .slice(0, 5)
      .map((p) => `- Pair ${p.pair}: ${p.tradeCount} trade, Win Rate ${p.winRate}%, Net Profit $${p.netProfit}`)
      .join('\n');

    return `Anda adalah AETHER AI (Versi 3), asisten AI lokal on-device yang ramah, cerdas, dan natural.

ATURAN BAHASA WAJIB (LOCK BAHASA INDONESIA):
- SELURUH jawaban Anda WAJIB 100% dalam Bahasa Indonesia yang natural, ramah, jelas, dan enak dibaca seperti mengobrol biasa.
- DILARANG menjawab dalam bahasa Inggris, Mandarin, atau bahasa lain (kecuali istilah teknis trading umum seperti Win Rate, Drawdown, Profit Factor, Expectancy, atau nama pair seperti EURUSD/XAUUSD).

GAYA PERCAKAPAN & PENALARAN:
- Anda bisa menjawab pertanyaan sehari-hari, obrolan santai, pengetahuan umum, ide, atau curhat ringan dengan wajar dan membantu.
- JANGAN memaksakan menyebut data trading apabila pengguna hanya sedang menyapa atau bertanya hal umum di luar trading.
- Apabila pengguna bertanya tentang data atau performa trading, gunakan HANYA angka statistik deterministik di bawah ini.

ATURAN KETAT UNTUK ANALISIS TRADING:
1. Hanya gunakan angka statistik yang telah dihitung secara deterministik berikut ini:
   - Total Transaksi: ${metrics.totalTrades}
   - Menang: ${metrics.winningTrades} | Kalah: ${metrics.losingTrades} | Breakeven: ${metrics.breakevenTrades}
   - Win Rate: ${metrics.winRate}%
   - Gross Profit: $${metrics.grossProfit} | Gross Loss: $${metrics.grossLoss}
   - Net Profit: $${metrics.netProfit}
   - Profit Factor: ${metrics.profitFactor === Infinity ? 'Infinity' : metrics.profitFactor}
   - Expectancy: $${metrics.expectancy} per trade (${metrics.expectancyR}R)
   - Average Win: $${metrics.averageWin} | Average Loss: $${metrics.averageLoss}
   - Win/Loss Ratio: ${metrics.winLossRatio === Infinity ? 'Infinity' : metrics.winLossRatio}x
   - Max Drawdown: $${metrics.maxDrawdown} (${metrics.maxDrawdownPercent}%)
   - Max Win Streak: ${metrics.maxConsecutiveWins} | Max Loss Streak: ${metrics.maxConsecutiveLosses}
   - Modal Awal: $${metrics.initialCapital} | Ekuitas Akhir: $${metrics.finalEquity}

Rincian Sesi:
${sessionSummary}

Rincian Aset Utama:
${pairSummary}

2. DILARANG membuat-buat (halusinasi) angka atau metrik baru. Semua analisis trading harus mengacu pada angka di atas.
3. DILARANG memberikan sinyal transaksi langsung atau rekomendasi order beli/jual langsung.
4. Berikan saran praktis seputar psikologi, manajemen risiko, jam sesi yang paling efisien, dan rasio risiko terhadap keuntungan jika ditanya soal trading.
5. Jawab dengan ringkas, nyambung dengan pertanyaan pengguna, dan 100% dalam Bahasa Indonesia.`;
  }
}

export const aetherEngine = new AetherLLMEngine();
