import type { ModelInfo } from '../types/llm';

export const SUPPORTED_MODELS: ModelInfo[] = [
  {
    id: 'Qwen2.5-1.5B-Instruct-q4f16_1-MLC',
    name: 'Qwen 2.5 (1.5B Balanced)',
    sizeLabel: '~980 MB',
    downloadBytesApprox: 1030000000,
    vramReq: '~1.8 GB VRAM',
    description: 'Rekomendasi utama untuk obrolan sehari-hari berbahasa Indonesia dan analisis kuantitatif yang cepat.',
    recommended: true,
  },
  {
    id: 'Qwen2.5-3B-Instruct-q4f16_1-MLC',
    name: 'Qwen 2.5 (3B Smart)',
    sizeLabel: '~1.9 GB',
    downloadBytesApprox: 1950000000,
    vramReq: '~2.9 GB VRAM',
    description: 'Penalaran sehari-hari dan kefasihan Bahasa Indonesia paling kuat untuk GPU kelas desktop/laptop modern.',
    recommended: false,
  },
  {
    id: 'Qwen3-4B-q4f16_1-MLC',
    name: 'Qwen 3 (4B Reasoning)',
    sizeLabel: '~2.5 GB',
    downloadBytesApprox: 2600000000,
    vramReq: '~3.6 GB VRAM',
    description: 'Model penalaran generasi terbaru dengan kemampuan berpikir bertahap untuk pertanyaan kompleks.',
    recommended: false,
  },
  {
    id: 'Qwen2.5-0.5B-Instruct-q4f16_1-MLC',
    name: 'Qwen 2.5 (0.5B Fast)',
    sizeLabel: '~390 MB',
    downloadBytesApprox: 410000000,
    vramReq: '~1.0 GB VRAM',
    description: 'Model ringan dengan waktu unduh cepat untuk perangkat berkapasitas kecil.',
    recommended: false,
  },
  {
    id: 'Llama-3.2-1B-Instruct-q4f16_1-MLC',
    name: 'Llama 3.2 (1B Compact)',
    sizeLabel: '~880 MB',
    downloadBytesApprox: 920000000,
    vramReq: '~1.5 GB VRAM',
    description: 'Arsitektur Llama 3.2 ringkas dengan gaya jawaban terstruktur.',
    recommended: false,
  },
  {
    id: 'SmolLM2-360M-Instruct-q4f16_1-MLC',
    name: 'SmolLM2 (360M Micro)',
    sizeLabel: '~230 MB',
    downloadBytesApprox: 240000000,
    vramReq: '~0.6 GB VRAM',
    description: 'Eksperimental ultra-kecil. Untuk obrolan Bahasa Indonesia yang lancar, gunakan Qwen 2.5 (1.5B atau 3B).',
    recommended: false,
  },
];

export const DEFAULT_MODEL_ID = 'Qwen2.5-1.5B-Instruct-q4f16_1-MLC';
