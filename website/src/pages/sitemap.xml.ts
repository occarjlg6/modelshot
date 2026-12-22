// Every page in every language, with its translations. The benchmarks are
// those of the repository. Search engines find newer ones through the list.
import type { APIRoute } from 'astro';
import catalog from '../../../catalog/index.json';
import { languages, site } from '../../site.config.mjs';
import { pages } from '../lib/docs';
import { path, tag } from '../lib/i18n';
import { arrange } from '../lib/market';

export const GET: APIRoute = async () => {
  const every = languages.map((l) => l.code);
  const places = new Map<string, string[]>(
    ['/', '/download/', '/docs/', '/marketplace/', '/marketplace/terms/', '/marketplace/privacy/',
      ...arrange(catalog.entries, false).listings.map((l) => `/marketplace/${encodeURIComponent(l.name)}/`),
    ].map((place) => [place, every]),
  );
  for (const code of every) {
    for (const { data } of await pages(code)) {
      if (data.untranslated) continue;
      const place = `/docs/${data.chapter}/${data.slug}/`;
      places.set(place, [...(places.get(place) ?? []), code]);
    }
  }
  const urls = [...places].flatMap(([place, codes]) => {
    const links = codes.length < 2 ? '' : codes.map((c) => `<xhtml:link rel="alternate" hreflang="${tag(c)}" href="${site}${path(c, place)}"/>`).join('');
    return codes.map((c) => `<url><loc>${site}${path(c, place)}</loc>${links}</url>`);
  });
  return new Response(
    `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">\n${urls.join('\n')}\n</urlset>\n`,
    { headers: { 'content-type': 'application/xml; charset=utf-8' } },
  );
};
