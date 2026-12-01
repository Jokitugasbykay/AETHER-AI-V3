import type { ModelInfo } from '../types/llm';

export const SUPPORTED_MODELS: ModelInfo[] = [
  {
    id: 'Qwen2.5-0.5B-Instruct-q4f16_1-MLC',
    name: 'Qwen 2.5 (0.5B Fast)',
    sizeLabel: '~390 MB',
    downloadBytesApprox: 410000000,
    vramReq: '~1.0 GB VRAM',
    description: 'Model ultra ringan dengan waktu download tercepat. Sangat responsif untuk pengujian awal.',
    recommended: false,
  },
  {
    id: 'Qwen2.5-1.5B-Instruct-q4f16_1-MLC',
    name: 'Qwen 2.5 (1.5B Balanced)',
    sizeLabel: '~980 MB',
    downloadBytesApprox: 1030000000,
    vramReq: '~1.8 GB VRAM',
    description: 'Keseimbangan ideal antara kecepatan, pemahaman kuantitatif, dan sintesis bahasa.',
    recommended: true,
  },
  {
    id: 'SmolLM2-360M-Instruct-q4f16_1-MLC',
    name: 'SmolLM2 (360M Micro)',
    sizeLabel: '~230 MB',
    downloadBytesApprox: 240000000,
    vramReq: '~0.6 GB VRAM',
    description: 'Eksperimental ultra-kecil untuk perangkat terbatas. Untuk kualitas Bahasa Indonesia yang akurat, pilih Qwen 2.5 (1.5B).',
    recommended: false,
  },
  {
    id: 'Llama-3.2-1B-Instruct-q4f16_1-MLC',
    name: 'Llama 3.2 (1B Compact)',
    sizeLabel: '~880 MB',
    downloadBytesApprox: 920000000,
    vramReq: '~1.5 GB VRAM',
    description: 'Arsitektur Llama 3.2 mutakhir dengan penalaran terstruktur yang konsisten.',
    recommended: false,
  },
];

export const DEFAULT_MODEL_ID = 'Qwen2.5-1.5B-Instruct-q4f16_1-MLC';
