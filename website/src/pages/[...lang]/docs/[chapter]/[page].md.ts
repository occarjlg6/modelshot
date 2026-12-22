// The text of each page as Markdown, for the button that copies it.
import type { APIRoute } from 'astro';
import { languages, site } from '../../../../../site.config.mjs';
import { pages, title, type Doc } from '../../../../lib/docs';

export async function getStaticPaths() {
  const all = await Promise.all(languages.map(async ({ code }) => (await pages(code)).map((doc) => ({ code, doc }))));
  return all.flat().map(({ code, doc }) => ({
    params: { lang: code === 'en' ? undefined : code, chapter: doc.data.chapter, page: doc.data.slug },
    props: { code, doc },
  }));
}

export const GET: APIRoute<{ code: string; doc: Doc }> = ({ props: { code, doc } }) =>
  new Response(`# ${title(doc, code)}\n\n${doc.body!.replace(/\]\(\//g, `](${site}/`)}\n`, {
    headers: { 'content-type': 'text/markdown; charset=utf-8' },
  });
