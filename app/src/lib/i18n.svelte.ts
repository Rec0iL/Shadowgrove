import de from './i18n/de.json';
import es from './i18n/es.json';
import fr from './i18n/fr.json';
import it from './i18n/it.json';
import ja from './i18n/ja.json';
import nl from './i18n/nl.json';
import pl from './i18n/pl.json';
import pt from './i18n/pt.json';
import zh from './i18n/zh.json';
import { look, say as sayIn, sayFile as sayFileIn, type Texts } from './say';

/** Each by its own name. */
export const LANGUAGES = {
  en: 'English',
  de: 'Deutsch',
  es: 'Español',
  fr: 'Français',
  it: 'Italiano',
  nl: 'Nederlands',
  pl: 'Polski',
  pt: 'Português (Brasil)',
  ja: '日本語',
  zh: '简体中文',
};
export type Lang = keyof typeof LANGUAGES;

const TEXTS: Record<Lang, Texts> = { en: {}, de, es, fr, it, nl, pl, pt, ja, zh };
const KEY = 'shadowgrove-lang';
const known = (l: string | null): l is Lang => !!l && l in LANGUAGES;

/** The one chosen before, else the first of the browser's that there is. */
function first(): Lang {
  const kept = localStorage.getItem(KEY);
  if (known(kept)) return kept;
  return navigator.languages.map((l) => l.slice(0, 2).toLowerCase()).find(known) ?? 'en';
}

let now = $state<Lang>(first());

export const language = {
  get now() {
    return now;
  },
  /** As the page's `lang` wants it. */
  get tag() {
    return { pt: 'pt-BR', zh: 'zh-Hans' }[now as string] ?? now;
  },
  pick(l: Lang) {
    now = l;
    localStorage.setItem(KEY, l);
  },
};

/** An English text in the user's language, its {0}, {1} filled in. */
export const t = (key: string, ...args: (string | number)[]) => look(TEXTS[now], now, key, args);
/** A text the engine wrote. */
export const say = (text: string) => sayIn(TEXTS[now], now, text);
export const sayFile = (text: string) => sayFileIn(TEXTS[now], now, text);
