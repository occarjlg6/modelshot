// Fills in the addresses and the icon. The pages /install.sh and /install.ps1
// use this, and so does the test: `node installers/render.mjs install.sh`.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { repo, site } from '../site.config.mjs';

export function render(script, icon) {
  return script
    .replaceAll('\r\n', '\n')
    .replaceAll('{site}', site)
    .replaceAll('{repo}', repo)
    .replace('{icon}', () => icon.replaceAll('\r\n', '\n').trim());
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const read = (path) => readFileSync(new URL(path, import.meta.url), 'utf8');
  process.stdout.write(render(read(`./${process.argv[2]}`), read('../../crates/modelshot-desktop/assets/modelshot.svg')));
}
