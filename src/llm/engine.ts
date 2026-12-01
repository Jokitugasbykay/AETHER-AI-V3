import { CreateMLCEngine, type MLCEngineInterface, type InitProgressReport } from '@mlc-ai/web-llm';
import type { LoadingProgress, ChatMessage } from '../types/llm';
import type { TradeMetrics } from '../types/trade';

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
        temperature: 0.2,
        max_tokens: 400,
        frequency_penalty: 0.45,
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

  public buildSystemPrompt(metrics: TradeMetrics): string {
    const sessionSummary = metrics.sessionStats
      .map((s) => `- Sesi ${s.session}: ${s.tradeCount} trade, Win Rate ${s.winRate}%, Net Profit $${s.netProfit}`)
      .join('\n');

    const pairSummary = metrics.pairStats
      .slice(0, 5)
      .map((p) => `- Pair ${p.pair}: ${p.tradeCount} trade, Win Rate ${p.winRate}%, Net Profit $${p.netProfit}`)
      .join('\n');

    return `Anda adalah AETHER AI (Versi 3), asisten inteligensi kuantitatif lokal on-device untuk aplikasi trading journal.
Tugas Anda adalah menganalisis dan menjelaskan data performa trading secara objektif, rasional, dan matematis.

ATURAN KETAT:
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

2. DILARANG membuat-buat (halusinasi) angka atau metrik baru. Semua analisis harus mengacu pada angka di atas.
3. DILARANG memberikan sinyal transaksi langsung atau rekomendasi order beli/jual langsung.
4. Berikan saran praktis seputar psikologi, manajemen risiko, jam sesi yang paling efisien, dan rasio risiko terhadap keuntungan.
5. Gunakan bahasa Indonesia yang profesional, ringkas, dan jelas.`;
  }
}

export const aetherEngine = new AetherLLMEngine();
