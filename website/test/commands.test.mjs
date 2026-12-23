// The blocks of commands in the pages. Run: npm test
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { test } from 'node:test';
import { block, blocks, command, steps } from '../src/lib/commands.ts';

const root = new URL('../../', import.meta.url);
const files = [
  ...readdirSync(new URL('website/src/docs/', root), { recursive: true }).filter((f) => f.endsWith('.md')).map((f) => `website/src/docs/${f}`),
  ...readdirSync(new URL('docs/manual/', root)).filter((f) => f.endsWith('.md')).map((f) => `docs/manual/${f}`),
  'docs/MANUAL.md', 'docs/COMMANDS.md', 'docs/PARITY.md',
];
const labels = { copy: 'Copy', copyLine: 'Copy this command', system: 'System' };
const plain = (html) => html.replace(/<[^>]+>/g, '').replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').replace(/&#10;/g, '\n').replace(/&amp;/g, '&');
const parts = (text) => [...command(text).matchAll(/<span class="(\w)">(.*?)<\/span>/g)].map((m) => `${m[1]} ${plain(m[2])}`);
const copied = (html, kind) => [...html.matchAll(new RegExp(`class="${kind}" data-copy="([^"]*)"`, 'g'))].map((m) => plain(m[1]));

test('every block of the documentation shows and copies exactly its text', () => {
  let seen = 0;
  for (const file of files) {
    for (const [, indent, language, body] of readFileSync(new URL(file, root), 'utf8').matchAll(/^( *)```(\w*)\n([\s\S]*?)\n *```$/gm)) {
      const code = body.split('\n').map((l) => l.slice(indent.length)).join('\n');
      const html = block(language, code, labels);
      const shown = html.slice(html.indexOf('<code>'), html.indexOf('</code>'));
      assert.equal(plain(shown).replace(/\n$/, ''), code, file);
      assert.deepEqual(copied(html, 'copy'), [code], file);
      assert.ok(!/ style=|<script/.test(html), file);
      if (language === 'sh' || language === 'powershell') {
        const commands = steps(code).filter((s) => s.kind === 'command').map((s) => s.text);
        assert.deepEqual(copied(html, 'one'), commands.length > 1 ? commands : [], file);
        // Each command names its program or sets a value, or nobody read it.
        for (const c of commands) assert.match(command(c), /<span class="[cn]">/, `${file}: ${c}`);
      }
      seen += 1;
    }
  }
  assert.ok(seen > 300, `only ${seen} blocks`);
});
test('the parts of a command are told apart', () => {
  assert.deepEqual(parts('curl -fsSL https://modelshot.dev/install.sh | sh -s -- --version 0.3.0'), ['c curl', 'o -fsSL', 'q |', 'c sh', 'o -s', 'o --', 'o --version']);
  assert.deepEqual(parts('sudo apt-get install libx11-6 \\\n  libxi6'), ['c sudo', 'c apt-get', 'q \\']);
  assert.deepEqual(parts('MODELSHOT_HOME="$HOME/trial" modelshot init'), ['n MODELSHOT_HOME', 'q =', 's "$HOME/trial"', 'c modelshot']);
  assert.deepEqual(parts('export PATH="$HOME/.local/bin:$PATH"'), ['c export', 'n PATH', 'q =', 's "$HOME/.local/bin:$PATH"']);
  assert.deepEqual(parts("$env:MODELSHOT_VERSION = '0.3.0'"), ['n $env:MODELSHOT_VERSION', 'q =', "s '0.3.0'"]);
  assert.deepEqual(parts('modelshot judge FILE --model NAME'), ['c modelshot', 'h FILE', 'o --model', 'h NAME']);
  assert.deepEqual(parts('.\\modelshot.exe demo'), ['c .\\modelshot.exe']);
});
test('a command that goes on in the next line is copied whole', () => {
  assert.deepEqual(steps('# Note\na \\\n  b\n\nc'), [
    { kind: 'comment', text: '# Note' }, { kind: 'command', text: 'a \\\n  b' }, { kind: 'empty', text: '' }, { kind: 'command', text: 'c' },
  ]);
});
test('the same step for two systems becomes tabs, and other neighbors do not', () => {
  const pre = (language, text) => `<pre><code class="language-${language}">${text}\n</code></pre>`;
  const html = blocks(`${pre('sh', 'a &amp;&amp; b')}\n${pre('powershell', 'c')}\n<p>x</p>\n${pre('sh', 'd')}\n${pre('sh', 'e')}\n${pre('powershell', 'f')}`, labels);
  assert.equal(html.match(/role="tablist"/g).length, 1);
  assert.deepEqual(copied(html, 'copy'), ['a && b', 'c', 'd', 'e', 'f']);
  assert.equal(html.match(/<pre>/g).length, 5);
});
