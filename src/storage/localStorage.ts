import type { AetherPersonaMode, ChatMessage } from '../types/llm';
import { DEFAULT_MODEL_ID } from '../llm/models';

const STORAGE_KEYS = {
  CONSENT: 'aether_v3_user_consent',
  MODEL_ID: 'aether_v3_selected_model',
  CHAT_HISTORY_TRADING: 'aether_v3_chat_history',
  CHAT_HISTORY_JOKIIN: 'aether_v4_jokiin_chat_history',
  JOKIIN_SESSION_ID: 'aether_v4_jokiin_session_id',
  PERSONA_MODE: 'aether_v3_persona_mode',
} as const;

export function getStoredPersonaMode(): AetherPersonaMode {
  try {
    const val = localStorage.getItem(STORAGE_KEYS.PERSONA_MODE);
    return val === 'cs_jokiin' ? 'cs_jokiin' : 'trading';
  } catch {
    return 'trading';
  }
}

export function setStoredPersonaMode(mode: AetherPersonaMode): void {
  try {
    localStorage.setItem(STORAGE_KEYS.PERSONA_MODE, mode);
  } catch (err) {
    console.warn('Gagal menyimpan mode persona ke localStorage:', err);
  }
}

export function getOrCreateJokiinSessionId(): string {
  try {
    const existing = localStorage.getItem(STORAGE_KEYS.JOKIIN_SESSION_ID);
    if (existing) return existing;
    const fresh = `jokiin-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 8)}`;
    localStorage.setItem(STORAGE_KEYS.JOKIIN_SESSION_ID, fresh);
    return fresh;
  } catch {
    return 'jokiin-ephemeral-session';
  }
}

export function resetJokiinSessionId(): string {
  const fresh = `jokiin-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 8)}`;
  try {
    localStorage.setItem(STORAGE_KEYS.JOKIIN_SESSION_ID, fresh);
  } catch {
    // ignore storage errors
  }
  return fresh;
}

export function getUserConsent(): boolean {
  try {
    return localStorage.getItem(STORAGE_KEYS.CONSENT) === 'true';
  } catch {
    return false;
  }
}

export function setUserConsent(consented: boolean): void {
  try {
    localStorage.setItem(STORAGE_KEYS.CONSENT, String(consented));
  } catch (err) {
    console.warn('Gagal menyimpan consent ke localStorage:', err);
  }
}

export function getStoredModelId(): string {
  try {
    return localStorage.getItem(STORAGE_KEYS.MODEL_ID) || DEFAULT_MODEL_ID;
  } catch {
    return DEFAULT_MODEL_ID;
  }
}

export function setStoredModelId(modelId: string): void {
  try {
    localStorage.setItem(STORAGE_KEYS.MODEL_ID, modelId);
  } catch (err) {
    console.warn('Gagal menyimpan modelId ke localStorage:', err);
  }
}

export function getStoredChatHistory(mode: AetherPersonaMode = 'trading'): ChatMessage[] {
  const key =
    mode === 'cs_jokiin' ? STORAGE_KEYS.CHAT_HISTORY_JOKIIN : STORAGE_KEYS.CHAT_HISTORY_TRADING;
  try {
    const raw = localStorage.getItem(key);
    if (!raw) return [];
    return JSON.parse(raw);
  } catch {
    return [];
  }
}

export function setStoredChatHistory(
  history: ChatMessage[],
  mode: AetherPersonaMode = 'trading'
): void {
  const key =
    mode === 'cs_jokiin' ? STORAGE_KEYS.CHAT_HISTORY_JOKIIN : STORAGE_KEYS.CHAT_HISTORY_TRADING;
  try {
    localStorage.setItem(key, JSON.stringify(history));
  } catch (err) {
    console.warn('Gagal menyimpan riwayat chat ke localStorage:', err);
  }
}

export function clearStoredChatHistory(mode: AetherPersonaMode = 'trading'): void {
  const key =
    mode === 'cs_jokiin' ? STORAGE_KEYS.CHAT_HISTORY_JOKIIN : STORAGE_KEYS.CHAT_HISTORY_TRADING;
  try {
    localStorage.removeItem(key);
  } catch (err) {
    console.warn('Gagal menghapus riwayat chat:', err);
  }
}
