import type { SceneName } from '#lib/features/about/demo/scenes.ts';
import type { WEIGHTS } from '#lib/features/about/algorithm/weights.ts';

/** Every page has one in English and one in Indonesian. The same type for both, so no text can be missing. */
interface Page {
  title: string;
  description: string;
  heading: string;
  lead: string;
}
export interface Row {
  name: string;
  text: string;
}
export interface RowList {
  title: string;
  rows: Row[];
}
/** A row that leads on. */
export type LinkRow = Row & { to?: string; link?: string };

/** A part of the app, with the demo that shows it. `tab` is its short name. */
export interface FeatureSection extends Row {
  id: string;
  tab: string;
  scene: SceneName;
  points: string[];
  demo: string;
}
/** A page about a part of the app. The first limits have the same order as the numbers on their picture. */
export interface FeatureText extends Page {
  onPage: string;
  sections: FeatureSection[];
  limits: RowList;
}

interface Part extends Row {
  id: string;
  tab: string;
}
export interface AlgorithmText extends Page {
  onPage: string;
  sections: FeatureSection[];
  weights: Part & { up: string; down: string; rows: (Row & { key: keyof typeof WEIGHTS })[]; note: string };
  /** `{hours}` and `{part}` are filled in. */
  age: Part & { label: string; now: string };
  turns: Part & { first: string; again: string; fresh: string };
  also: RowList;
}

/** A page to read. In the texts, **bold** and [a link](/about) work. A list in a text is a list on the page. */
export interface ReadingText extends Page {
  onPage: string;
  /** When it last changed, in words. */
  changed: string;
  /** The page in a few sentences. The parts below are what counts. */
  short: { title: string; points: string[] };
  parts: ReadingPart[];
}
export interface ReadingPart {
  id: string;
  name: string;
  text: (string | string[])[];
}

export interface HelpText extends Page {
  onPage: string;
  search: string;
  /** `{count}` and `{words}` are filled in. */
  found: { one: string; many: string; none: string };
  parts: { id: string; name: string; questions: Row[] }[];
}

export interface MissionText extends Page {
  question: { text: string; answers: string[]; circle: string };
  promises: { title: string; shown: LinkRow[]; others: LinkRow[] };
  now: Row;
}
export interface StoryText extends Page {
  begin: { title: string; large: string; text: string };
  soFar: { title: string; rows: LinkRow[] };
  values: RowList;
}
export interface CompanyText extends Page {
  letter: { title: string; text: string[]; from: string };
  contact: { title: string; rows: LinkRow[] };
}
export interface UseCasesText extends Page {
  choose: string;
  weeks: (LinkRow & { scene: SceneName; demo: string })[];
}

/** What changed. A list that has nothing in it is left out. */
export interface Version {
  number: string;
  /** Like 2026-12-25. */
  date: string;
  title: string;
  /** What this version was about. */
  text: string;
  /** Only a few people could use it. */
  isTest?: boolean;
  /** The article with the demos. */
  slug?: string;
  /** A long list is sorted by the parts of the app, and each part has a name. */
  changes: { kind: 'added' | 'better' | 'fixed' | 'removed'; parts: { name?: string; lines: string[] }[] }[];
}
export interface Article extends Omit<Page, 'heading' | 'lead'> {
  slug: string;
  /** Like 2026-12-25. */
  date: string;
  parts: (ReadingPartText & { scene?: SceneName; demo?: string })[];
}
type ReadingPartText = Omit<ReadingPart, 'id'>;
