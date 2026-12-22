// Everything that moves on the pages. They work without it too.
export {};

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
async function copy(button: HTMLElement, text: string): Promise<void> {
  try { await navigator.clipboard.writeText(text); } catch { return; }
  button.dataset.done = '';
  spoken.textContent = body.dataset.copied!;
  setTimeout(() => { delete button.dataset.done; spoken.textContent = ''; }, 1800);
}
for (const pre of all('.prose pre')) {
  const holder = document.createElement('div');
  holder.className = 'code';
  pre.replaceWith(holder);
  const button = document.createElement('button');
  button.type = 'button';
  button.className = 'copy';
  button.dataset.copy = pre.textContent!.trimEnd();
  button.title = body.dataset.copy!;
  button.setAttribute('aria-label', body.dataset.copy!);
  holder.append(pre, button);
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

// Shows the instructions for the system of the visitor first.
const agent = navigator.userAgent;
const system = /Windows/.test(agent) ? 'windows' : /Mac OS X|Macintosh/.test(agent) ? 'macos' : 'linux';
for (const tabs of all('[data-systems]')) {
  const buttons = [...tabs.querySelectorAll<HTMLButtonElement>('[role="tab"]')];
  const choose = (button: HTMLButtonElement, focus = false) => {
    for (const other of buttons) {
      const on = other === button;
      other.setAttribute('aria-selected', String(on));
      other.tabIndex = on ? 0 : -1;
      document.getElementById(other.getAttribute('aria-controls')!)!.hidden = !on;
    }
    if (focus) button.focus();
  };
  for (const [i, button] of buttons.entries()) {
    button.addEventListener('click', () => choose(button));
    button.addEventListener('keydown', (event) => {
      const step = { ArrowRight: 1, ArrowLeft: -1 }[event.key];
      if (step) choose(buttons[(i + step + buttons.length) % buttons.length]!, true);
    });
  }
  const own = buttons.find((b) => b.dataset.system!.split(' ').includes(system));
  if (own) choose(own);
}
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
  const open = () => void import('./search').then((s) => s.open());
  for (const button of openers) button.addEventListener('click', open);
  addEventListener('keydown', (event) => {
    const typing = (event.target as HTMLElement).closest?.('input, textarea, select, [contenteditable]');
    if ((event.key.toLowerCase() === 'k' && (event.ctrlKey || event.metaKey) && !event.altKey && !event.shiftKey) ||
        (event.key === '/' && !typing && !event.ctrlKey && !event.metaKey)) {
      event.preventDefault();
      open();
    }
  });
  if (/Mac|iPhone|iPad/.test(agent)) for (const key of all('.find kbd')) key.textContent = '⌘K';
}
