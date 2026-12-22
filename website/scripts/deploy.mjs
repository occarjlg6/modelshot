// Puts the built site online. Needs CLOUDFLARE_API_TOKEN and
// CLOUDFLARE_ACCOUNT_ID. The README says where to get them.
import { execFileSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { contact, operator } from '../site.config.mjs';

const stop = (message) => {
  console.error(message);
  process.exit(1);
};
if (!operator.trim() || !contact.trim()) stop('site.config.mjs has to say who runs the site and how to reach them. The law asks for it.');
if (!existsSync(new URL('../dist/client/index.html', import.meta.url))) stop('Build the site first: npm run build');
for (const name of ['CLOUDFLARE_API_TOKEN', 'CLOUDFLARE_ACCOUNT_ID']) {
  if (!process.env[name]) stop(`${name} is missing. website/README.md says where to get it.`);
}
execFileSync('npx', ['--no-install', 'wrangler', 'deploy'], { stdio: 'inherit' });
