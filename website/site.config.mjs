// The one place for addresses, languages and who runs the site.
// Change `site` and `api` here if the domain ever changes. The installers
// in public/ get the address from this file too, see src/pages/install.sh.ts.
export const site = 'https://modelshot.dev';
/** The marketplace server, a separate Worker. */
export const api = 'https://api.modelshot.dev';
export const repo = 'https://github.com/occarjlg6/modelshot';

/** Shown on the legal pages and in the footer. The site does not deploy without them. */
export const operator = 'Jose Lopez Garcia';
export const contact = 'hello@modelshot.dev';

/** English comes first and has no prefix in its addresses. */
export const languages = [
  { code: 'en', tag: 'en', name: 'English' },
  { code: 'es', tag: 'es', name: 'Español' },
  { code: 'fr', tag: 'fr', name: 'Français' },
  { code: 'de', tag: 'de', name: 'Deutsch' },
  { code: 'pt', tag: 'pt-BR', name: 'Português' },
  { code: 'it', tag: 'it', name: 'Italiano' },
];
