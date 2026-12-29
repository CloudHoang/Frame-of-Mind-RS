import type { LangChoice } from '../api/types';
import { vi, type TranslationDict } from './vi';
import { en } from './en';

export type { TranslationDict };

const STORAGE_KEY = 'fom_lang';

const dicts: Record<LangChoice, TranslationDict> = { vi, en };

export function getInitialLang(): LangChoice {
  try {
    const saved = localStorage.getItem(STORAGE_KEY);
    if (saved === 'vi' || saved === 'en') return saved;
  } catch {
    // ignore storage error
  }
  return 'vi';
}

export function saveLang(lang: LangChoice): void {
  try {
    localStorage.setItem(STORAGE_KEY, lang);
  } catch {
    // ignore storage error
  }
}

export function getDict(lang: LangChoice): TranslationDict {
  return dicts[lang] ?? vi;
}

export function formatStr(template: string, vars: Record<string, string | number>): string {
  return template.replace(/\{(\w+)\}/g, (_, k) => String(vars[k] ?? ''));
}
