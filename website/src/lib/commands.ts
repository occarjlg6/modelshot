// Commands and other code, as the pages show them.
//
// The policy of the site allows no style inside a page, so the parts of a
// command get classes at build time and code.css gives them their colors:
//
//   c  the program            o  an option          s  a text or number
//   n  a name being set       h  what the reader has to replace
//   q  a mark such as | or \  r  a comment        w  a name that stays in one line

/** What the marks around a block say, in the language of the page. */
export interface Labels {
  copy: string;
  copyLine: string;
  system: string;
}

const escape = (text: string) => text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
/** The text of a rendered block, without its last line break. */
const read = (html: string) => html.replace(/\n$/, '').replace(/<[^>]+>/g, '')
  .replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').replace(/&#(\d+);/g, (_, n) => String.fromCodePoint(Number(n)))
  .replace(/&#x([\da-f]+);/gi, (_, n) => String.fromCodePoint(parseInt(n, 16))).replace(/&amp;/g, '&');

/** A long path or address may break after a slash. */
const breaks = (text: string) => escape(text).replace(/([/\\])(?=[^\s/\\])/g, '$1<wbr>');
const part = (kind: string, text: string) => (kind ? `<span class="${kind}">${breaks(text)}</span>` : breaks(text));

const words = /(\s+)|("(?:[^"\\]|\\.)*"|'[^']*')|(\|\||&&|[|;()=\\])|([^\s"'|;()=\\]+(?:\\[^\s"'|;()=\\]+)*)/g;

/** One command of a shell, with its parts told apart. */
export function command(text: string): string {
  let html = '';
  let first = true;
  let end = 0;
  for (const found of text.matchAll(words)) {
    const [all, space, quoted, mark, word] = found;
    if (found.index !== end) throw new Error(`Cannot read the command ${text}`);
    end += all.length;
    if (space) html += space;
    else if (quoted) html += part('s', quoted);
    else if (mark) {
      html += part('q', mark);
      if (/^[|;&(]/.test(mark)) first = true;
    } else if (word) {
      const rest = text.slice(end);
      if (/^\$?[\w:]+$/.test(word) && /^\s*=/.test(rest) && !word.startsWith('-')) html += part('n', word);
      else if (/^--?([A-Za-z?]|$)/.test(word)) html += part('o', word);
      else if (first) {
        html += part('c', word);
        // The program comes after these.
        first = word === 'sudo' || word === 'export';
      } else html += part(/^[A-Z][A-Z_]+$/.test(word) ? 'h' : /^[^/\\]{1,24}$/.test(word) && word.includes('-') ? 'w' : '', word);
    }
  }
  if (end !== text.length) throw new Error(`Cannot read the command ${text}`);
  return html;
}

function json(text: string): string {
  return text.replace(/("(?:[^"\\]|\\.)*")(\s*:)?|(-?\d[\d.]*|true|false|null)|([^"\d]+?(?="|-?\d|true|false|null|$))/g,
    (all, quoted, colon, value) => {
      if (quoted) return colon ? part('n', quoted) + escape(colon) : part('s', quoted);
      return value ? part('s', value) : escape(all);
    });
}

interface Step { kind: 'command' | 'comment' | 'empty'; text: string }

/** The commands of a block. One that ends in `\` goes on in the next line. */
export function steps(code: string): Step[] {
  const all: Step[] = [];
  let open = false;
  for (const line of code.split('\n')) {
    const last = all.at(-1);
    if (open && last) last.text += `\n${line}`;
    else all.push({ kind: !line.trim() ? 'empty' : /^\s*#/.test(line) ? 'comment' : 'command', text: line });
    open = /\\$/.test(line);
  }
  return all;
}

const shells: Record<string, string> = { sh: '', powershell: 'PowerShell', json: 'JSON' };
const button = (kind: string, text: string, label: string) =>
  `<button type="button" class="${kind}" data-copy="${escape(text).replace(/\n/g, '&#10;')}" aria-label="${escape(label)}" title="${escape(label)}"></button>`;

export function block(language: string, code: string, labels: Labels): string {
  const shell = language === 'sh' || language === 'powershell';
  let inside = language === 'json' ? json(code) : escape(code);
  if (shell) {
    const all = steps(code);
    const several = all.filter((s) => s.kind === 'command').length > 1;
    inside = all.map((step) => {
      if (step.kind !== 'command') return `<span class="step ${step.kind}">${step.kind === 'comment' ? part('r', step.text) : ''}\n</span>`;
      return `<span class="step run">${several ? button('one', step.text, labels.copyLine) : ''}${command(step.text)}\n</span>`;
    }).join('');
  }
  const name = shells[language];
  return `<div class="snippet${shell ? ` ${language}` : ''}">` +
    `<pre><code>${inside}</code></pre>` +
    `<div class="tools">${name ? `<span class="shell" data-pagefind-ignore>${name}</span>` : ''}${button('copy', code, labels.copy)}</div></div>`;
}

/**
 * Every block of a page. Two that stand side by side, the first for `sh` and
 * the second for `powershell`, are the same step on two systems: tabs.
 */
export function blocks(html: string, labels: Labels): string {
  const one = '<pre[^>]*><code(?: class="language-(\\w+)")?>((?:(?!</code>)[^])*)</code></pre>';
  let at = 0;
  return html.replace(new RegExp(`${one}(?:\\s*${one})?`, 'g'), (_, language = '', inside, second = '', other) => {
    const own = block(language, read(inside), labels);
    if (other === undefined) return own;
    const next = block(second, read(other), labels);
    if (language !== 'sh' || second !== 'powershell') return `${own}\n${next}`;
    return systems([
      { system: 'linux macos', name: 'Linux · macOS', html: own },
      { system: 'windows', name: 'Windows', html: next },
    ], labels.system, ++at);
  });
}

export function systems(all: { system: string; name: string; html: string }[], label: string, at: number): string {
  const id = (kind: string, i: number) => `site-${kind}-${at}-${i + 1}`;
  return `<div class="by-system" data-systems><div class="tabs" role="tablist" aria-label="${escape(label)}">${all.map((s, i) =>
    `<button type="button" role="tab" id="${id('tab', i)}" aria-controls="${id('panel', i)}" aria-selected="${i === 0}" tabindex="${i === 0 ? 0 : -1}" data-system="${s.system}">${s.name}</button>`).join('')}</div>${all.map((s, i) =>
    `<div role="tabpanel" id="${id('panel', i)}" aria-labelledby="${id('tab', i)}" data-name="${s.name}"${i ? ' data-later' : ''}>${s.html}</div>`).join('')}</div>`;
}
