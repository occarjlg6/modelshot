import type { APIRoute } from 'astro';
import { site } from '../../site.config.mjs';

export const GET: APIRoute = () => new Response(`User-agent: *\nAllow: /\n\nSitemap: ${site}/sitemap.xml\n`);
