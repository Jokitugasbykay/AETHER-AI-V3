import { createRequire } from "node:module";
import { createHash } from "node:crypto";
import { writeFile } from "node:fs/promises";

const [, , playwrightPath, url, destination] = process.argv;
const { chromium } = createRequire(import.meta.url)(playwrightPath);
const browser = await chromium.launch({ executablePath: process.env.AETHER_CHROMIUM });
try {
  const page = await browser.newPage();
  const assets = [];
  page.on("response", async response => {
    if (!/\.(wasm|aethd?|gen)$/.test(new URL(response.url()).pathname)) return;
    const bytes = await response.body();
    assets.push({ url: response.url(), status: response.status(), bytes: bytes.length,
      sha256: createHash("sha256").update(bytes).digest("hex") });
  });
  await page.goto(url);
  const results = await page.evaluate(async () => {
    const bridge = await import("/src/aether/v53Bridge.ts");
    const cases = [
      ["jokiin", "Halo", "ada"], ["trading", "Selamat pagi", "iya"],
      ["jokiin", "ak mau tanya soal joki skripsi", "itu pakai metode penelitian kuanti bisa?"],
      ["jokiin", "Mau tanya bantuan skripsi", "Bisa pakai pendekatan kualitatif untuk itu?"],
      ["jokiin", "asssalamualaikumm", "ak mau pesan"], ["trading", "shalom", "Makasih"],
      ["jokiin", "kayla", "Saya perlu informasi tentang CV"],
      ["trading", "Hitung risiko 2% dari modal $1600", "Pakai $2800 untuk risiko 1%."],
      ["jokiin", "Berapa harga bikin CV?", "Apakah bisa tanpa akun?"],
      ["jokiin", "Apa tarif makalah?", "Makasih, cukup."],
    ];
    const out = [];
    for (const budget of ["fast", "standard", "deep"]) {
      for (const [index, [domain, ...turns]] of cases.entries()) {
        const sessionId = `v58-${budget}-${index}`;
        for (const message of turns) {
          try {
            const result = await bridge.processWithAetherV53({
              message, domain, sessionId, userId: "synthetic-v58", budget, adaptiveBudget: false,
              nlgStrategy: "hybrid_constrained"
            });
            const cognitive = await bridge.processWithAetherV53({
              message, domain, sessionId: `${sessionId}-cognition`, userId: "synthetic-v58",
              budget, adaptiveBudget: false, nlgStrategy: "compositional"
            });
            out.push({ message, sessionId, budget, ...result, cognitiveReply: cognitive.reply });
          } catch (error) {
            out.push({ message, sessionId, budget, error: String(error) });
          }
        }
      }
    }
    return { results: out, label: document.querySelector("header")?.innerText };
  });
  await writeFile(destination, JSON.stringify({ url, assets, ...results }, null, 2));
} finally {
  await browser.close();
}
