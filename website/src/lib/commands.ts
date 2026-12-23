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

/**
 * One command of a shell, with its parts told apart. A command that is `ready`
 * to run has nothing to replace.
 */
export function command(text: string, ready = false): string {
  const all: { text: string; html: string }[] = [];
  let first = true;
  let end = 0;
  for (const found of text.matchAll(words)) {
    const [whole, space, quoted, mark, word] = found;
    if (found.index !== end) throw new Error(`Cannot read the command ${text}`);
    end += whole.length;
    let kind = '';
    if (quoted) kind = 's';
    else if (mark) {
      kind = 'q';
      if (/^[|;&(]/.test(mark)) first = true;
    } else if (word) {
      if (/^\$?[\w:]+$/.test(word) && /^\s*=/.test(text.slice(end)) && !word.startsWith('-')) kind = 'n';
      else if (/^--?([A-Za-z?]|$)/.test(word)) kind = 'o';
      else if (first && text[found.index - 1] === '=') kind = 's';
      else if (first) {
        kind = 'c';
        // The program comes after these.
        first = word === 'sudo' || word === 'export';
      } else if (!ready && /^[A-Z][A-Z_]+$/.test(word)) kind = 'h';
      else if (/^[^/\\]{1,24}$/.test(word) && word.includes('-')) kind = 'w';
    }
    all.push({ text: whole, html: space ?? part(kind, whole) });
  }
  if (end !== text.length) throw new Error(`Cannot read the command ${text}`);
  // A short value stays in the line of its option, and a last `\` in the line
  // of the word before it.
  let html = '';
  for (let i = 0; i < all.length;) {
    let to = i + 1;
    const next = (at: number) => (all[at]?.text === ' ' ? all[at + 1]?.text ?? '' : '');
    if (/^--?\w/.test(all[i]!.text) && /^[^-|;&()=\\]/.test(next(to))) to += 2;
    if (next(to) === '\\') to += 2;
    const group = all.slice(i, to);
    if (to > i + 1 && group.map((g) => g.text).join('').length <= 26) html += `<span class="w">${group.map((g) => g.html).join('')}</span>`;
    else { to = i + 1; html += all[i]!.html; }
    i = to;
  }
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

/**
 * The commands of a block. One goes on in the next line after `\`, `|` or `&&`,
 * in PowerShell after a backtick or `|`. A loop or a text between marks would
 * be cut into pieces, so it stops the build.
 */
export function steps(code: string, language: string): Step[] {
  const all: Step[] = [];
  const goesOn = language === 'powershell' ? /[`|]$/ : /(?:\\|\||&&)$/;
  const lines = code.split('\n');
  let open = false;
  for (const line of lines) {
    const last = all.at(-1);
    if (open && last) last.text += `\n${line}`;
    else all.push({ kind: !line.trim() ? 'empty' : /^\s*#/.test(line) ? 'comment' : 'command', text: line });
    open = all.at(-1)!.kind === 'command' && goesOn.test(line);
    if (lines.length > 1 && all.at(-1)!.kind === 'command' && !open && /<<-?\s*[\w'"]|(?:[({]|\b(?:do|then|else))$/.test(line)) {
      throw new Error(`A command on several lines that this page cannot show: ${line}`);
    }
  }
  return all;
}

const shells: Record<string, string> = { sh: '', powershell: 'PowerShell', json: 'JSON' };
const button = (kind: string, text: string, label: string, name = label) =>
  `<button type="button" class="${kind}" data-copy="${escape(text).replace(/\n/g, '&#10;')}" aria-label="${escape(name)}" title="${escape(label)}"></button>`;

export function block(language: string, code: string, labels: Labels, ready = false): string {
  const shell = language === 'sh' || language === 'powershell';
  let inside = language === 'json' ? json(code) : escape(code);
  if (shell) {
    const all = steps(code, language);
    const several = all.filter((s) => s.kind === 'command').length > 1;
    inside = all.map((step) => {
      if (step.kind !== 'command') return `<span class="step ${step.kind}">${step.kind === 'comment' ? part('r', step.text) : ''}\n</span>`;
      return `<span class="step run">${several ? button('one', step.text, labels.copyLine, `${labels.copyLine}, ${step.text.split('\n')[0]}`) : ''}${command(step.text, ready)}\n</span>`;
    }).join('');
  }
  const name = shells[language];
  return `<div class="snippet${shell ? ` ${language}` : ''}">` +
    `<pre><code>${inside}</code></pre>` +
    `<div class="tools">${name ? `<span class="shell" data-pagefind-ignore>${name}</span>` : ''}${button('copy', code, labels.copy)}</div></div>`;
}

/**
 * Every block of a page. One for `sh` with one for `powershell` right after it
 * is the same step on two systems: tabs.
 */
export function blocks(html: string, labels: Labels): string {
  const inside = '((?:(?!</code>)[^])*)</code></pre>';
  const one = (language: string) => `<pre[^>]*><code${language}>${inside}`;
  const pair = `${one(' class="language-sh"')}\\s*${one(' class="language-powershell"')}`;
  let at = 0;
  return html.replace(new RegExp(`${pair}|${one('(?: class="language-([^"]+)")?')}`, 'g'), (_, sh, powershell, language = '', other) => {
    if (sh === undefined) return block(language, read(other), labels);
    return systems([
      { system: 'linux macos', name: 'Linux · macOS', html: block('sh', read(sh), labels) },
      { system: 'windows', name: 'Windows', html: block('powershell', read(powershell), labels) },
    ], labels.system, ++at);
  });
}

export function systems(all: { system: string; name: string; html: string }[], label: string, at: number): string {
  const id = (kind: string, i: number) => `site-${kind}-${at}-${i + 1}`;
  return `<div class="by-system" data-systems><div class="tabs" role="tablist" aria-label="${escape(label)}">${all.map((s, i) =>
    `<button type="button" role="tab" id="${id('tab', i)}" aria-controls="${id('panel', i)}" aria-selected="${i === 0}" tabindex="${i === 0 ? 0 : -1}" data-system="${s.system}">${s.name}</button>`).join('')}</div>${all.map((s, i) =>
    `<div role="tabpanel" id="${id('panel', i)}" aria-labelledby="${id('tab', i)}" data-name="${s.name}"${i ? ' data-later' : ''}>${s.html}</div>`).join('')}</div>`;
}
