import { publicAddress, type Language } from '#lib/features/about/language/language.ts';
import { plainWords } from '#lib/features/about/reading/words.ts';
import type { Article } from '#lib/features/about/texts/page.ts';

const HOME = 'https://sunibgram.com/';
const ORGANIZATION = { '@id': `${HOME}#organization` };

/** Sunibgram itself. No ratings and no user counts, because there are none to show. */
export const aboutSunibgram = (description: string, language: Language, features: string[]) => [
  {
    '@type': 'Organization',
    ...ORGANIZATION,
    name: 'Sunibgram',
    url: HOME,
    logo: `${HOME}icon.svg`,
    email: 'sunibgram@gmail.com',
    areaServed: { '@type': 'Country', name: 'Indonesia' },
  },
  {
    '@type': 'WebSite',
    '@id': `${HOME}#website`,
    name: 'Sunibgram',
    url: HOME,
    inLanguage: ['en', 'id'],
    publisher: ORGANIZATION,
  },
  {
    '@type': 'WebApplication',
    '@id': `${HOME}#app`,
    name: 'Sunibgram',
    url: publicAddress('/about', language),
    description,
    applicationCategory: 'SocialNetworkingApplication',
    operatingSystem: 'Any, in a web browser',
    isAccessibleForFree: true,
    offers: { '@type': 'Offer', price: '0', priceCurrency: 'IDR' },
    audience: { '@type': 'EducationalAudience', educationalRole: 'student' },
    featureList: features,
    publisher: ORGANIZATION,
  },
];

export const questions = (rows: { name: string; text: string }[], language: Language) => ({
  '@type': 'FAQPage',
  inLanguage: language,
  mainEntity: rows.map(({ name, text }) => ({
    '@type': 'Question',
    name,
    acceptedAnswer: { '@type': 'Answer', text: plainWords(text) },
  })),
});

/** A page about one part of the app, and the way to it from the front page. */
export const partOfApp = (path: string, name: string, description: string, language: Language) => [
  {
    '@type': 'WebPage',
    '@id': publicAddress(path, language),
    url: publicAddress(path, language),
    name,
    description,
    inLanguage: language,
    about: { '@id': `${HOME}#app` },
    isPartOf: { '@id': `${HOME}#website` },
    publisher: ORGANIZATION,
  },
  {
    '@type': 'BreadcrumbList',
    itemListElement: [
      { '@type': 'ListItem', position: 1, name: 'Sunibgram', item: publicAddress('/about', language) },
      { '@type': 'ListItem', position: 2, name, item: publicAddress(path, language) },
    ],
  },
];

export const article = (path: string, { title, description, date }: Article, language: Language) => ({
  '@type': 'NewsArticle',
  headline: title,
  description,
  datePublished: date,
  inLanguage: language,
  mainEntityOfPage: publicAddress(path, language),
  image: `${HOME}share-${language}.png`,
  author: ORGANIZATION,
  publisher: ORGANIZATION,
});
