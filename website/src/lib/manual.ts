// Splits the manual of the application into the pages of the documentation.
//
// The manual has groups (`##`) and sections (`###`). A page starts at each
// section named in `docs.config.ts` and runs until the next named one, so a
// section that is added to the manual shows up on the page around it. A
// translation has the same sections in the same order, which is how its
// sections keep the English anchors.

export interface Section {
  /** The anchor that links in the manual use. Always the English one. */
  id: string;
  title: string;
  body: string;
}
export interface Group {
  id: string;
  title: string;
  /** Text between the title of the group and its first section. */
  intro: string;
  sections: Section[];
}

/** The anchor GitHub gives to a heading. */
export function anchor(title: string): string {
  return title
    .toLowerCase()
    .replace(/[^\p{L}\p{N}\s_-]/gu, '')
    .trim()
    .replace(/\s/g, '-');
}

export function split(markdown: string): Group[] {
  const groups: Group[] = [];
  let lines: string[] = [];
  let fence = false;
  const flush = () => {
    const text = lines.join('\n').trim();
    lines = [];
    const group = groups.at(-1);
    if (!group) return;
    const section = group.sections.at(-1);
    if (section) section.body = text;
    else group.intro = text;
  };
  for (const line of markdown.replaceAll('\r\n', '\n').split('\n')) {
    if (/^\s*```/.test(line)) fence = !fence;
    const heading = fence ? null : /^(#{2,3}) (.+)$/.exec(line);
    if (!heading) {
      lines.push(line);
      continue;
    }
    flush();
    const title = heading[2]!.trim();
    if (heading[1] === '##') {
      groups.push({ id: anchor(title), title, intro: '', sections: [] });
    } else {
      const group = groups.at(-1);
      if (!group) throw new Error(`The manual has the section "${title}" before its first group`);
      group.sections.push({ id: anchor(title), title, body: '' });
    }
  }
  flush();
  return groups;
}

/** Gives a translation the anchors of the English manual, by position. */
export function align(english: Group[], translated: Group[], name: string): Group[] {
  const shape = (groups: Group[]) => groups.map((g) => g.sections.length).join(', ');
  if (shape(english) !== shape(translated)) {
    throw new Error(
      `${name} must have the sections of the English manual in the same order. ` +
        `Sections per group: ${shape(english)} in English, ${shape(translated)} there.`,
    );
  }
  return translated.map((group, g) => ({
    ...group,
    id: english[g]!.id,
    sections: group.sections.map((section, s) => ({
      ...section,
      id: english[g]!.sections[s]!.id,
    })),
  }));
}

/** The first sentence of a text, without its marks, for descriptions. */
export function summary(markdown: string): string {
  const paragraph = markdown.split(/\n\s*\n/).find((p) => /^[\p{L}"“¿¡«*\[]/u.test(p.trim())) ?? '';
  const plain = paragraph
    .replace(/\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/[*`]/g, '')
    .replace(/\s+/g, ' ')
    .trim();
  const end = /[.!?](?=\s|$)/.exec(plain);
  return end ? plain.slice(0, end.index + 1) : plain;
}
