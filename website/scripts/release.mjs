// Reads the newest published release from GitHub and writes it to
// src/data/release.json, which the home and download pages show.
//
//     node scripts/release.mjs          write the file
//     node scripts/release.mjs --print  only show what it would write
//
// Without a published release it writes `null`, and the pages say so. It picks
// what the installers pick: the newest final release, else the newest preview.
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { repo } from '../site.config.mjs';

const TARGETS = ['x86_64-unknown-linux-gnu', 'aarch64-apple-darwin', 'x86_64-apple-darwin', 'x86_64-pc-windows-msvc'];

/** The release that the pages show: the one GitHub calls the latest, else the newest preview. */
export function choose(latest, releases) {
  if (latest) return latest;
  const open = releases.filter((r) => !r.draft && r.published_at);
  return open.sort((a, b) => b.published_at.localeCompare(a.published_at))[0] ?? null;
}

/** What the pages need, with the checksum files already read: name -> text. */
export function describe(release, sums) {
  if (!release) return null;
  const version = release.tag_name.match(/^v(\d+\.\d+\.\d+)(?:-[0-9A-Za-z.]+)?$/)?.[1];
  if (!version) throw new Error(`The release has the unexpected name ${release.tag_name}`);
  const files = [];
  for (const target of TARGETS) {
    const name = `modelshot-${version}-${target}.zip`;
    const asset = release.assets.find((a) => a.name === name);
    if (!asset) continue;
    const sha256 = sums[`${name}.sha256`]?.match(/^([0-9a-f]{64}) {2}(\S+)\n?$/);
    if (!sha256 || sha256[2] !== name) throw new Error(`${name} has no valid checksum file beside it`);
    // GitHub works out its own digest of what was uploaded.
    if (asset.digest && asset.digest !== `sha256:${sha256[1]}`) throw new Error(`The checksum of ${name} is of another file`);
    files.push({ target, url: asset.browser_download_url, size: asset.size, sha256: sha256[1] });
  }
  if (!files.length) throw new Error(`The release ${release.tag_name} has no packages`);
  return { version: release.tag_name.slice(1), date: release.published_at.slice(0, 10), preview: release.prerelease, files };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const headers = { accept: 'application/vnd.github+json', 'user-agent': 'modelshot-website' };
  if (process.env.GITHUB_TOKEN) headers.authorization = `Bearer ${process.env.GITHUB_TOKEN}`;
  const get = async (url, options, missing) => {
    const response = await fetch(url, options);
    if (response.status === 404 && missing) return null;
    if (!response.ok) throw new Error(`${url} answered ${response.status}`);
    return response;
  };
  const api = `${repo.replace('https://github.com/', 'https://api.github.com/repos/')}/releases`;
  const latest = await (await get(`${api}/latest`, { headers }, true))?.json();
  const release = choose(latest, latest ? [] : await (await get(`${api}?per_page=100`, { headers })).json());
  const sums = {};
  for (const { name, browser_download_url: url } of release?.assets ?? []) {
    if (name.endsWith('.zip.sha256')) sums[name] = await (await get(url)).text();
  }
  const text = `${JSON.stringify(describe(release, sums), null, 2)}\n`;
  if (process.argv.includes('--print')) process.stdout.write(text);
  else {
    writeFileSync(new URL('../src/data/release.json', import.meta.url), text);
    console.log(release ? `The pages offer ${release.tag_name}.` : 'No release is published yet. The pages say so.');
  }
}
