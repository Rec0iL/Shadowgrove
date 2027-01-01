/** Looking up texts. A key is the English text itself, so a missing one still says something.
 * Without runes, so the tests can use it too. */

/** A text, or one for each way the language counts ({0} decides). */
export type Texts = Record<string, string | Partial<Record<Intl.LDMLPluralRule, string>>>;

export function look(texts: Texts, lang: string, key: string, args: (string | number)[] = []): string {
  let s = texts[key] ?? key;
  if (typeof s !== 'string') s = s[new Intl.PluralRules(lang).select(Number(args[0]))] ?? s.other ?? key;
  return s.replace(/\{(\d)\}/g, (_, i) => String(args[i]));
}

/** What stands for {0} in a text of the engine: a number, or several as in "0.1, 0.2" and "19 x 13". */
const NUMBER = '([\\d.]+(?:(?:, | x )[\\d.]+)*)';
const shapes = new WeakMap<Texts, [RegExp, string][]>();

function one(texts: Texts, lang: string, s: string): string | undefined {
  if (s in texts) return look(texts, lang, s);
  let all = shapes.get(texts);
  if (!all) {
    const exact = (k: string) => k.replace(/[.*+?^$()|[\]\\]/g, '\\$&').replace(/\{\d\}/g, NUMBER);
    all = Object.keys(texts).filter((k) => k.includes('{')).map((k) => [new RegExp(`^${exact(k)}$`), k]);
    shapes.set(texts, all);
  }
  for (const [shape, key] of all) {
    const m = shape.exec(s);
    if (m) return look(texts, lang, key, m.slice(1));
  }
}

/** Languages that leave no space between sentences. */
const DENSE = ['ja', 'zh'];

/** A text the engine has put together, sentence by sentence. `missing` hears of those without a translation. */
export function say(texts: Texts, lang: string, text: string, missing?: (s: string) => void): string {
  if (lang === 'en' || !/[A-Za-z]{2}/.test(text)) return text;
  const stop = DENSE.includes(lang) ? '。' : '.';
  const all = text.split(/(?<=\.) (?=["A-Z\d])/).map((s) => {
    const whole = one(texts, lang, s);
    if (whole !== undefined) return whole;
    // In a list a name ends like a sentence.
    const name = s.endsWith('.') ? one(texts, lang, s.slice(0, -1)) : undefined;
    if (name !== undefined) return name + stop;
    missing?.(s);
    return s;
  });
  return all.join(DENSE.includes(lang) ? '' : ' ');
}

/** The same for a Markdown file of the engine. */
export function sayFile(texts: Texts, lang: string, text: string, missing?: (s: string) => void): string {
  const to = (s: string) => say(texts, lang, s, missing);
  return text.split('\n').map((line) => {
    if (line.startsWith('|')) return line.split('|').map((c) => (c.trim() ? ` ${to(c.trim())} ` : c)).join('|');
    const [, mark, title, rest] = /^(#+ |- \d+ x |- |\d+\. )?(?:\*\*(.+?)\.\*\* )?(.*)$/.exec(line)!;
    return (mark ?? '') + (title ? `**${to(title)}.** ` : '') + to(rest);
  }).join('\n');
}
