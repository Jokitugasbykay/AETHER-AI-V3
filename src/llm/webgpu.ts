import type { WebGPUCapability } from '../types/llm';

/**
 * Non-destructive detection of WebGPU availability in the user's browser.
 * Returns detailed capability information and diagnostic reasoning.
 */
export async function detectWebGPU(): Promise<WebGPUCapability> {
  if (typeof window === 'undefined' || typeof navigator === 'undefined') {
    return {
      supported: false,
      reason: 'Environment is not running in a standard browser window context.',
    };
  }

  // TypeScript definition for navigator.gpu might not be globally typed without dom/webgpu lib
  const nav = navigator as unknown as { gpu?: { requestAdapter: () => Promise<GPUAdapter | null> } };

  if (!nav.gpu) {
    return {
      supported: false,
      reason:
        'WebGPU API is not enabled or supported in this browser. Please use Chrome 113+, Edge 113+, or enable WebGPU flag.',
    };
  }

  try {
    const adapter = await nav.gpu.requestAdapter();
    if (!adapter) {
      return {
        supported: false,
        reason: 'WebGPU is supported by the browser, but no compatible physical GPU adapter was found.',
      };
    }

    // Try to get adapter info if supported by browser
    let adapterName = 'Standard WebGPU Adapter';
    try {
      const info = (adapter as unknown as { info?: { description?: string; vendor?: string; architecture?: string } }).info;
      if (info && (info.description || info.vendor)) {
        adapterName = [info.vendor, info.architecture, info.description].filter(Boolean).join(' ');
      }
    } catch {
      // Fallback if adapter.info is restricted
    }

    return {
      supported: true,
      adapterName,
    };
  } catch (err) {
    return {
      supported: false,
      reason: `Failed to initialize WebGPU adapter: ${err instanceof Error ? err.message : String(err)}`,
    };
  }
}
