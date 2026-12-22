// The index is made by Pagefind after the build, one for each language.
interface Part { title: string; url: string; excerpt: string; weighted_locations?: { balanced_score: number }[] }
interface Found { url: string; excerpt: string; meta: Record<string, string>; sub_results: Part[] }
interface Pagefind {
  init(): Promise<void>;
  debouncedSearch(text: string, options?: object, wait?: number): Promise<{ results: { data(): Promise<Found> }[] } | null>;
}

const dialog = document.querySelector<HTMLDialogElement>('#site-search')!;
const input = dialog.querySelector('input')!;
const list = dialog.querySelector<HTMLElement>('#site-results')!;
const state = dialog.querySelector<HTMLElement>('.state')!;
let engine: Promise<Pagefind> | undefined;

export function open(): void {
  if (!dialog.open) dialog.showModal();
  input.select();
  engine ??= load();
  engine.catch(() => undefined);
}

async function load(): Promise<Pagefind> {
  const address = '/pagefind/pagefind.js';
  const found = (await import(/* @vite-ignore */ address)) as Pagefind;
  await found.init();
  return found;
}

/** Whether a part is called what was typed. The name of a command counts with and without `modelshot`. */
function named(part: Part, text: string): boolean {
  const plain = (name: string) => name.trim().toLowerCase().replace(/^modelshot +/, '');
  return plain(part.title) === plain(text);
}

/** The parts of a page where the words count most, which matters on a long page. */
function best(parts: Part[], text: string): Part[] {
  const score = (part: Part) => (named(part, text) ? 1e9 : 0) + (part.weighted_locations ?? []).reduce((sum, l) => sum + l.balanced_score, 0);
  return [...parts].sort((a, b) => score(b) - score(a));
}

const options = () => [...list.querySelectorAll<HTMLAnchorElement>('a')];
function select(next: HTMLAnchorElement | undefined): void {
  for (const option of options()) option.setAttribute('aria-selected', String(option === next));
  if (next) {
    input.setAttribute('aria-activedescendant', next.id);
    next.scrollIntoView({ block: 'nearest' });
  } else input.removeAttribute('aria-activedescendant');
}

/** Pagefind escapes the text of the page and adds only <mark>. */
function option(url: string, title: string, where: string, excerpt: string, at: number): HTMLAnchorElement {
  const link = document.createElement('a');
  link.href = url;
  link.id = `site-result-${at}`;
  link.tabIndex = -1;
  link.setAttribute('role', 'option');
  const part = (name: string, text: string) => {
    const line = document.createElement('div');
    line.className = name;
    line.textContent = text;
    link.append(line);
    return line;
  };
  if (where) part('where', where);
  part('title', title);
  part('text', '').innerHTML = excerpt;
  link.addEventListener('pointermove', () => { if (link.getAttribute('aria-selected') !== 'true') select(link); });
  link.addEventListener('click', () => dialog.close());
  return link;
}

async function search(): Promise<void> {
  const text = input.value.trim();
  if (!text) {
    list.replaceChildren();
    state.textContent = dialog.dataset.hint!;
    input.setAttribute('aria-expanded', 'false');
    return;
  }
  try {
    const answer = await (await (engine ??= load())).debouncedSearch(text, {}, 120);
    if (!answer || text !== input.value.trim()) return;
    const near = await Promise.all(answer.results.slice(0, 24).map((r) => r.data()));
    if (text !== input.value.trim()) return;
    // A long page ranks low, even when one of its parts is just what was typed.
    const exact = (page: Found) => Number(page.sub_results.some((part) => named(part, text)));
    const pages = near.sort((a, b) => exact(b) - exact(a)).slice(0, 8);
    const found: HTMLAnchorElement[] = [];
    for (const page of pages) {
      const parts = page.sub_results.length ? best(page.sub_results, text).slice(0, 2) : [{ title: page.meta.title!, url: page.url, excerpt: page.excerpt }];
      for (const part of parts) {
        const same = part.title === page.meta.title;
        found.push(option(part.url, part.title, same ? (page.meta.chapter ?? '') : `${page.meta.chapter ?? ''} › ${page.meta.title}`, part.excerpt, found.length));
      }
    }
    list.replaceChildren(...found);
    list.scrollTop = 0;
    select(found[0]);
    input.setAttribute('aria-expanded', String(found.length > 0));
    state.textContent = found.length ? '' : dialog.dataset.none!.replace('{text}', text);
  } catch {
    engine = undefined;
    list.replaceChildren();
    state.textContent = dialog.dataset.error!;
  }
}

input.addEventListener('input', () => void search());
input.addEventListener('keydown', (event) => {
  const all = options();
  const now = all.findIndex((o) => o.getAttribute('aria-selected') === 'true');
  if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
    event.preventDefault();
    if (all.length) select(all[(now + (event.key === 'ArrowDown' ? 1 : -1) + all.length) % all.length]);
  } else if (event.key === 'Enter') {
    event.preventDefault();
    all[Math.max(now, 0)]?.click();
  } else if (event.key === 'Escape') {
    // A search field would only empty itself.
    event.preventDefault();
    dialog.close();
  }
});
dialog.addEventListener('click', (event) => { if (event.target === dialog) dialog.close(); });
