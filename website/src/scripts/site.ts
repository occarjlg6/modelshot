// Everything that moves on the pages. They work without it too.
import { open as openSearch } from './search';

const root = document.documentElement;
const body = document.body;
const all = <T extends HTMLElement>(query: string) => [...document.querySelectorAll<T>(query)];

/** Storage can be blocked, and nothing here depends on it. */
function keep(key: string, value: string | null): void {
  try {
    if (value === null) localStorage.removeItem(key);
    else localStorage.setItem(key, value);
  } catch { /* The choice lasts until the page changes. */ }
}
function kept(key: string): string | null {
  try { return localStorage.getItem(key); } catch { return null; }
}

// Theme: the system decides until somebody chooses the other one.
const dark = matchMedia('(prefers-color-scheme: dark)');
for (const button of all('[data-theme-switch]')) {
  button.addEventListener('click', () => {
    const system = dark.matches ? 'dark' : 'light';
    const next = (root.dataset.theme ?? system) === 'dark' ? 'light' : 'dark';
    if (next === system) delete root.dataset.theme;
    else root.dataset.theme = next;
    keep('theme', next === system ? null : next);
  });
}

// Offers the language of the browser. Nobody is sent anywhere unasked.
const hint = document.querySelector<HTMLElement>('[data-hint]');
if (hint) {
  const texts = JSON.parse(hint.dataset.hint!) as Record<string, { text: string; link: string; close: string }>;
  const wanted = navigator.languages.map((l) => l.slice(0, 2).toLowerCase()).find((l) => l in texts);
  const place = wanted && document.querySelector<HTMLAnchorElement>(`[data-language="${wanted}"]`);
  if (wanted && place && wanted !== root.dataset.code && !kept('language')) {
    const link = hint.querySelector('a')!;
    hint.querySelector('span')!.textContent = texts[wanted]!.text;
    link.textContent = texts[wanted]!.link;
    link.href = place.href;
    hint.lang = place.lang;
    const button = hint.querySelector('button')!;
    button.setAttribute('aria-label', texts[wanted]!.close);
    button.addEventListener('click', () => { hint.hidden = true; keep('language', 'chosen'); });
    hint.hidden = false;
  }
  for (const link of all('[data-language]')) link.addEventListener('click', () => keep('language', 'chosen'));
}

// A table is a stop for the keyboard only while it scrolls.
const tables = new ResizeObserver((changed) => {
  for (const { target } of changed) {
    if (target.scrollWidth > target.clientWidth) target.setAttribute('tabindex', '0');
    else target.removeAttribute('tabindex');
  }
});
for (const table of all('.prose .table')) tables.observe(table);

// Copy buttons. The status is also read aloud.
const spoken = document.createElement('p');
spoken.className = 'sr';
spoken.setAttribute('role', 'status');
body.append(spoken);
let quiet: ReturnType<typeof setTimeout>;
const say = (text: string) => {
  spoken.textContent = text;
  clearTimeout(quiet);
  quiet = setTimeout(() => { spoken.textContent = ''; }, 1800);
};
const marked = new WeakMap<HTMLElement, ReturnType<typeof setTimeout>>();
async function copy(button: HTMLElement, text: string): Promise<void> {
  try { await navigator.clipboard.writeText(text); } catch {
    // The browser said no. With the text selected, Ctrl+C is all that is left.
    const code = button.closest('.run') ?? button.closest('.snippet')?.querySelector('code');
    if (!code) return;
    getSelection()?.selectAllChildren(code);
    say(body.dataset.notCopied!);
    return;
  }
  button.dataset.done = body.dataset.copied!;
  say(body.dataset.copied!);
  clearTimeout(marked.get(button));
  marked.set(button, setTimeout(() => { delete button.dataset.done; }, 1800));
}
for (const button of all('[data-copy]:not(body)')) {
  button.addEventListener('click', () => void copy(button, button.dataset.copy!));
}
for (const button of all('[data-copy-from]')) {
  button.addEventListener('click', async () => {
    const page = await fetch(button.dataset.copyFrom!).catch(() => undefined);
    if (page?.ok) await copy(button, await page.text());
  });
}

// Shows the instructions for the system of the visitor first. A choice counts
// for every block of the page.
const agent = navigator.userAgent;
const system = /Windows/.test(agent) ? 'windows' : /Mac OS X|Macintosh/.test(agent) ? 'macos' : 'linux';
const blocks = all('[data-systems]').map((block) => [...block.querySelectorAll<HTMLButtonElement>('[role="tab"]')]);
const choose = (wanted: string) => {
  for (const buttons of blocks) {
    const chosen = buttons.find((b) => b.dataset.system!.split(' ').includes(wanted)) ?? buttons[0];
    for (const button of buttons) {
      const on = button === chosen;
      const panel = document.getElementById(button.getAttribute('aria-controls')!)!;
      button.setAttribute('aria-selected', String(on));
      button.tabIndex = on ? 0 : -1;
      panel.hidden = !on;
      panel.removeAttribute('data-later');
    }
  }
};
for (const buttons of blocks) {
  for (const [i, button] of buttons.entries()) {
    const take = (next: HTMLButtonElement) => {
      // The page above may change its height. What was pressed stays in place.
      const before = next.getBoundingClientRect().top;
      choose(next.dataset.system!.split(' ')[0]!);
      scrollBy({ top: next.getBoundingClientRect().top - before, behavior: 'instant' });
      next.focus({ preventScroll: true });
    };
    button.addEventListener('click', () => take(button));
    button.addEventListener('keydown', (event) => {
      const last = buttons.length - 1;
      const to = { ArrowRight: i === last ? 0 : i + 1, ArrowLeft: i ? i - 1 : last, Home: 0, End: last }[event.key];
      if (to === undefined) return;
      event.preventDefault();
      take(buttons[to]!);
    });
  }
}
if (blocks.length) choose(system);
for (const card of all('[data-card]')) card.toggleAttribute('data-own', card.dataset.card === system);

// "On this page" marks the section that is being read.
const marks = new Map(all<HTMLAnchorElement>('[data-toc] a').map((a) => [decodeURIComponent(a.hash.slice(1)), a]));
if (marks.size) {
  const heads = [...marks.keys()].map((id) => document.getElementById(id)).filter((h) => !!h);
  const mark = () => {
    const end = innerHeight + scrollY >= document.body.scrollHeight - 4;
    const past = heads.filter((h) => h.getBoundingClientRect().top < 140);
    const now = end ? heads.at(-1) : (past.at(-1) ?? heads[0]);
    for (const [id, a] of marks) a.toggleAttribute('data-now', id === now?.id);
  };
  let waiting = false;
  addEventListener('scroll', () => {
    if (waiting) return;
    waiting = true;
    requestAnimationFrame(() => { waiting = false; mark(); });
  }, { passive: true });
  mark();
}
// The list of topics opens at the page that is being read.
const topic = document.querySelector<HTMLElement>('[data-topics] [aria-current="page"]');
const topics = topic?.closest<HTMLElement>('[data-topics]');
if (topic && topics && topics.scrollHeight > topics.clientHeight) {
  topics.scrollTop = topic.offsetTop - topics.clientHeight / 3;
}

const openers = all('[data-search]');
if (openers.length) {
  for (const button of openers) button.addEventListener('click', openSearch);
  addEventListener('keydown', (event) => {
    const typing = (event.target as HTMLElement).closest?.('input, textarea, select, [contenteditable]');
    if ((event.key.toLowerCase() === 'k' && (event.ctrlKey || event.metaKey) && !event.altKey && !event.shiftKey) ||
        (event.key === '/' && !typing && !event.ctrlKey && !event.metaKey)) {
      event.preventDefault();
      openSearch();
    }
  });
  if (/Mac|iPhone|iPad/.test(agent)) for (const key of all('.find kbd')) key.textContent = '⌘K';
}
