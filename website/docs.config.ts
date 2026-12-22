// The order of the documentation. `from` names a section of docs/MANUAL.md by
// its English title. The page runs until the next `from`. A page with several
// sections needs a `title`, which is a key of `docs.pages` in src/i18n. A page
// with one section takes the title of that section unless it has its own. Pages
// with `file` are written for the site and live in src/docs/LANGUAGE. Pages
// with `doc` are other files of docs/, in English for every language. They need
// a `title` too, and appear once their file exists.
export interface Page {
  slug: string;
  from?: string;
  title?: string;
  file?: string;
  doc?: string;
  /** The program writes this file, so it gets an index and nobody corrects it by hand. */
  generated?: boolean;
}
export interface Chapter {
  slug: string;
  /** Group of the manual that gives the title, or a key of `docs.chapters`. */
  group?: string;
  pages: Page[];
}

export const chapters: Chapter[] = [
  {
    slug: 'start',
    group: 'Start here',
    pages: [
      { slug: 'overview', from: 'What Modelshot does' },
      { slug: 'quickstart', from: 'Your first five minutes', title: 'quickstart' },
      { slug: 'tour', from: 'The tour', title: 'tour' },
      { slug: 'window', from: 'The window', title: 'window' },
      { slug: 'words', from: 'Words used in the app' },
    ],
  },
  {
    slug: 'setup',
    pages: [
      { slug: 'overview', file: 'setup-overview' },
      { slug: 'linux', file: 'setup-linux' },
      { slug: 'macos', file: 'setup-macos' },
      { slug: 'windows', file: 'setup-windows' },
      { slug: 'from-source', file: 'setup-from-source' },
      { slug: 'update', file: 'setup-update' },
      { slug: 'uninstall', file: 'setup-uninstall' },
      { slug: 'problems', file: 'setup-problems' },
    ],
  },
  {
    slug: 'snapshots',
    group: 'Saved snapshots',
    pages: [
      { slug: 'saved', from: 'Snapshots page', title: 'saved' },
      { slug: 'damaged-files', from: 'Interrupted, damaged and duplicate files' },
    ],
  },
  {
    slug: 'capture',
    group: 'Take a snapshot',
    pages: [
      { slug: 'new-snapshot', from: 'New snapshot' },
      { slug: 'model', from: 'Provider', title: 'model' },
      { slug: 'questions', from: 'Benchmark size', title: 'questions' },
      { slug: 'request-settings', from: 'Settings profiles', title: 'requests' },
      { slug: 'what-is-sent', from: 'Questions in a run', title: 'sent' },
      { slug: 'code-execution', from: 'Code execution' },
      { slug: 'manual-import', from: 'Manual import' },
    ],
  },
  {
    slug: 'run',
    group: 'Review and run',
    pages: [
      { slug: 'review', from: 'Review before sending', title: 'review' },
      { slug: 'authorize', from: 'Authorize a run' },
      { slug: 'in-progress', from: 'A run in progress' },
    ],
  },
  {
    slug: 'repeat',
    group: 'Repeat and schedule',
    pages: [
      { slug: 'recheck', from: 'Recheck' },
      { slug: 'schedule', from: 'Schedule', title: 'schedule' },
    ],
  },
  {
    slug: 'results',
    group: 'Read the results',
    pages: [
      { slug: 'read', from: 'Results page', title: 'read' },
      { slug: 'certainty', from: 'How sure a comparison is', title: 'certainty' },
      { slug: 'answers', from: 'Answers', title: 'answers' },
      { slug: 'grading', from: 'How answers are graded', title: 'grading' },
      { slug: 'analysis', from: 'Scores by skill', title: 'analysis' },
      { slug: 'export', from: 'Export a report' },
      { slug: 'share', from: 'Share an image' },
    ],
  },
  {
    slug: 'benchmarks',
    group: 'Benchmarks',
    pages: [
      { slug: 'library', from: 'Benchmarks page', title: 'library' },
      { slug: 'import', from: 'Import a benchmark', title: 'import' },
    ],
  },
  {
    slug: 'marketplace',
    group: 'Marketplace',
    pages: [
      { slug: 'find', from: 'Marketplace page', title: 'market' },
      { slug: 'share', from: 'Share your own benchmark' },
    ],
  },
  {
    slug: 'share',
    group: 'Publish and rate benchmarks',
    pages: [
      { slug: 'sign-in', from: 'Sign in to a marketplace' },
      { slug: 'account', from: 'Marketplace account' },
      { slug: 'publish', from: 'Publish a benchmark' },
      { slug: 'rate', from: 'Rate a shared benchmark' },
      { slug: 'report', from: 'Report a shared benchmark' },
      { slug: 'moderation', from: 'Moderation page' },
    ],
  },
  {
    slug: 'write',
    group: 'Write your own benchmark',
    pages: [
      { slug: 'new-benchmark', from: 'New benchmark' },
      { slug: 'editor', from: 'Benchmark editor' },
      { slug: 'questions', from: 'Question and answer', title: 'write' },
      { slug: 'finish', from: 'Version and credits', title: 'finish' },
    ],
  },
  {
    slug: 'settings',
    group: 'Settings and tools',
    pages: [
      { slug: 'settings', from: 'Settings page', title: 'settings' },
      { slug: 'tools', from: 'Tools menu' },
      { slug: 'shortcuts', from: 'Keyboard shortcuts' },
      { slug: 'index', from: 'Rebuild index' },
    ],
  },
  {
    slug: 'files',
    group: 'Files and privacy',
    pages: [
      { slug: 'data-folder', from: 'Data folder', title: 'data' },
      { slug: 'privacy', from: 'Private information' },
      { slug: 'damaged-preferences', from: 'Damaged preferences' },
    ],
  },
  {
    slug: 'command-line',
    group: 'Command line',
    pages: [
      { slug: 'basics', from: 'Command line basics' },
      { slug: 'names', from: 'Name a snapshot' },
      { slug: 'setup', from: 'Setup commands' },
      { slug: 'capture', from: 'Capture and repeat commands' },
      { slug: 'manual-answers', from: 'Manual answer commands' },
      { slug: 'read', from: 'Reading commands' },
      { slug: 'grade', from: 'Grading and review commands' },
      { slug: 'export', from: 'Export and history commands' },
      { slug: 'benchmarks', from: 'Benchmark commands' },
      { slug: 'marketplace', from: 'Marketplace commands' },
      { slug: 'accounts', from: 'Marketplace account commands' },
      { slug: 'keys-and-models', from: 'Key and model commands' },
      { slug: 'studies', from: 'Study design commands' },
      { slug: 'app-and-terminal', doc: 'PARITY.md', title: 'clients' },
      { slug: 'reference', doc: 'COMMANDS.md', title: 'commands', generated: true },
    ],
  },
  {
    slug: 'troubleshooting',
    group: 'When something goes wrong',
    pages: [
      { slug: 'app', from: 'The app does not start' },
      { slug: 'runs', from: 'A run does not start', title: 'runs' },
      { slug: 'files', from: 'A file does not open', title: 'files' },
    ],
  },
];
