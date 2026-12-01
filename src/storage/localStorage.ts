import type { AetherPersonaMode, ChatMessage } from '../types/llm';
import { DEFAULT_MODEL_ID } from '../llm/models';

const STORAGE_KEYS = {
  CONSENT: 'aether_v3_user_consent',
  MODEL_ID: 'aether_v3_selected_model',
  CHAT_HISTORY: 'aether_v3_chat_history',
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

export function getStoredChatHistory(): ChatMessage[] {
  try {
    const raw = localStorage.getItem(STORAGE_KEYS.CHAT_HISTORY);
    if (!raw) return [];
    return JSON.parse(raw);
  } catch {
    return [];
  }
}

export function setStoredChatHistory(history: ChatMessage[]): void {
  try {
    localStorage.setItem(STORAGE_KEYS.CHAT_HISTORY, JSON.stringify(history));
  } catch (err) {
    console.warn('Gagal menyimpan riwayat chat ke localStorage:', err);
  }
}

export function clearStoredChatHistory(): void {
  try {
    localStorage.removeItem(STORAGE_KEYS.CHAT_HISTORY);
  } catch (err) {
    console.warn('Gagal menghapus riwayat chat:', err);
  }
}
