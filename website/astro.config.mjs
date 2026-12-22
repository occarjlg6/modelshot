import cloudflare from '@astrojs/cloudflare';
import { satteri } from '@astrojs/markdown-satteri';
import { defineConfig } from 'astro/config';
import { createHash } from 'node:crypto';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { site } from './site.config.mjs';

// Two scripts work before the page is drawn, so they stand in the page itself:
// one sets the theme, the other folds the list of topics on a phone.
const hashes = ['theme', 'fold'].map((name) => {
  const code = readFileSync(new URL(`./src/scripts/${name}.js`, import.meta.url), 'utf8').trim();
  return `sha256-${createHash('sha256').update(code).digest('base64')}`;
});

// The languages that have the manual. The pages of the marketplace are made by
// a program that must not carry the manual only to know this.
const manual = new URL('../docs/manual/', import.meta.url);
const manuals = existsSync(manual) ? readdirSync(manual).filter((f) => f.endsWith('.md')).map((f) => f.slice(0, -3)) : [];

export default defineConfig({
  site,
  trailingSlash: 'always',
  // Every page is a file made at build time, except those of the marketplace,
  // which say `prerender = false` because the list changes without a build.
  output: 'static',
  session: false,
  adapter: cloudflare({ imageService: 'passthrough', prerenderEnvironment: 'node' }),
  devToolbar: { enabled: false },
  // The policy below allows fonts and scripts as files only, never inside a style sheet.
  vite: { build: { assetsInlineLimit: 0 }, define: { 'import.meta.env.MANUALS': JSON.stringify(manuals) } },
  markdown: {
    // Colored code needs inline styles, which the policy below does not allow.
    syntaxHighlight: false,
    // `--option` in a sentence stays as it is typed, and is not a dash.
    processor: satteri({ features: { smartPunctuation: { dashes: false } } }),
  },
  security: {
    csp: {
      directives: [
        "default-src 'self'",
        "img-src 'self' data:",
        "font-src 'self'",
        "connect-src 'self'",
        "object-src 'none'",
        "base-uri 'none'",
        "form-action 'self'",
      ],
      scriptDirective: { resources: ["'self'", "'wasm-unsafe-eval'"], hashes },
      styleDirective: { resources: ["'self'"] },
    },
  },
});
