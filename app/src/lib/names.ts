import { t } from './i18n.svelte';
import type { PatternKind, Source } from './types';

export const patternNames = (): Record<PatternKind, string> => ({
  tree: t('Tree of life'),
  mandala: t('Mandala'),
  stars: t('Night sky'),
  cells: t('Leaded glass'),
  leaves: t('Leaves'),
  skyline: t('Skyline'),
  forest: t('Forest'),
  mountains: t('Mountains'),
});

/** What to call a picture. */
export function title(s: Source): string {
  if (s.type === 'pattern') return patternNames()[s.kind];
  return s.type === 'text' ? s.text.trim().replace(/\s+/g, ' ') : s.name;
}
