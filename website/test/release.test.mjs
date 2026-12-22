// Which release the pages offer, and what they refuse. Run: npm test
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { choose, describe } from '../scripts/release.mjs';

const sum = 'ab'.repeat(32);
const asset = (version, target) => ({ name: `modelshot-${version}-${target}.zip`, size: 14, digest: `sha256:${sum}`, browser_download_url: `https://example.com/${version}/${target}.zip` });
const release = (tag, at, more = {}) => ({ tag_name: tag, published_at: at, draft: false, prerelease: tag.includes('-'), assets: [asset(tag.slice(1).split('-')[0], 'x86_64-unknown-linux-gnu')], ...more });
const sums = { 'modelshot-0.3.0-x86_64-unknown-linux-gnu.zip.sha256': `${sum}  modelshot-0.3.0-x86_64-unknown-linux-gnu.zip\n` };

test('the latest release of GitHub goes before a newer preview', () => {
  const latest = release('v0.3.0', '2027-01-01T00:00:00Z');
  assert.equal(choose(latest, [release('v0.4.0-preview.1', '2027-02-01T00:00:00Z')]), latest);
});
test('without one the newest preview counts, never a draft', () => {
  const draft = release('v0.5.0', null, { draft: true });
  const previews = [release('v0.3.0-preview.1', '2027-01-01T00:00:00Z'), release('v0.3.0-preview.2', '2027-01-02T00:00:00Z')];
  assert.equal(choose(undefined, [draft, ...previews]).tag_name, 'v0.3.0-preview.2');
  assert.equal(choose(undefined, [draft]), null);
  assert.equal(describe(null, {}), null);
});
test('the pages get the address, size and checksum of each package', () => {
  assert.deepEqual(describe(release('v0.3.0-preview.1', '2027-01-01T10:00:00Z'), sums), {
    version: '0.3.0-preview.1', date: '2027-01-01', preview: true,
    files: [{ target: 'x86_64-unknown-linux-gnu', url: 'https://example.com/0.3.0/x86_64-unknown-linux-gnu.zip', size: 14, sha256: sum }],
  });
});
test('a package without its own checksum stops the publication', () => {
  const one = release('v0.3.0', '2027-01-01T00:00:00Z');
  assert.throws(() => describe(one, {}), /no valid checksum/);
  const other = { 'modelshot-0.3.0-x86_64-unknown-linux-gnu.zip.sha256': `${'cd'.repeat(32)}  modelshot-0.3.0-x86_64-unknown-linux-gnu.zip\n` };
  assert.throws(() => describe(one, other), /another file/);
  assert.throws(() => describe({ ...one, assets: [] }, sums), /no packages/);
  assert.throws(() => describe({ ...one, tag_name: 'nightly' }, sums), /unexpected name/);
});
