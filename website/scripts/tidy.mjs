// Takes the ready-made windows of Pagefind out of the built site. The site has
// its own, and those files name people who have nothing to do with it.
import { readdirSync, rmSync } from 'node:fs';

const folder = new URL('../dist/client/pagefind/', import.meta.url);
for (const name of readdirSync(folder)) {
  if (/^pagefind-(ui|modular-ui|component-ui|highlight)\./.test(name)) rmSync(new URL(name, folder));
}
