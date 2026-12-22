import cloudflare from '@astrojs/cloudflare';
import { satteri } from '@astrojs/markdown-satteri';
import { defineConfig } from 'astro/config';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { site } from './site.config.mjs';

// Sets the theme before the page is drawn, so it stands in the page itself.
const theme = readFileSync(new URL('./src/scripts/theme.js', import.meta.url), 'utf8').trim();
const hash = `sha256-${createHash('sha256').update(theme).digest('base64')}`;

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
  vite: { build: { assetsInlineLimit: 0 } },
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
      scriptDirective: { resources: ["'self'", "'wasm-unsafe-eval'"], hashes: [hash] },
      styleDirective: { resources: ["'self'"] },
    },
  },
});
