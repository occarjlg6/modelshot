# modelshot.dev

The website of Modelshot: home, downloads, documentation and the list of shared benchmarks, in English, Spanish, French, German, Portuguese and Italian. It is made with [Astro](https://astro.build) and runs on Cloudflare Workers. It has no cookies or analytics and loads nothing from other sites. Its search is [Pagefind](https://pagefind.app), served from the site itself.

```sh
npm ci
npm run dev       # http://localhost:4321
npm test          # translations, list of benchmarks, release data
npm run check     # types
npm run build     # the site and its search, in dist/
npm run test:site # links, headings, languages and policy of what was built
```

Needs Node 22. The search only works after a build, with `npm run preview`.

## Where the content comes from

| Part | Source |
| --- | --- |
| Documentation | [`docs/MANUAL.md`](../docs/MANUAL.md), the same text that the application shows, and `docs/manual/LANGUAGE.md` for its translations. `docs.config.ts` says which section becomes which page. A new section that has no page stops the build and says what to add |
| All commands, and the command for each control of the window | [`docs/COMMANDS.md`](../docs/COMMANDS.md) and [`docs/PARITY.md`](../docs/PARITY.md), in English for every language. Each page appears once its file exists. Text inside `<!-- -->` stays out of the page |
| Installation guides | `src/docs/LANGUAGE/setup-*.md` |
| Texts of the pages | `src/i18n/LANGUAGE.json` |
| Terms and privacy | `src/legal/LANGUAGE/`. The marketplace server names their date, so change them together with [its repository](https://github.com/occarjlg6/modelshot-marketplace) |
| Benchmarks | The marketplace server. [`catalog/index.json`](../catalog/index.json) stands in while it does not answer |
| Current version | `src/data/release.json`, written by `node scripts/release.mjs` from the releases on GitHub. `null` means that nothing is published, and the pages say so |
| Address, name and contact | `site.config.mjs` |
| Pictures of the application | `src/assets/app/`, one folder for each language, from the real window with simulated snapshots. Take them again after a visible change. `node scripts/pictures.mjs` makes the icons and the picture for social networks |

Rules that a change has to keep:

- **English first.** Write the English text, then the other five with the same keys, headings, links and commands. `npm test` compares them. Addresses and anchors are the English ones in every language, so a link from the application works in all of them. A page without a translation shows the English text and says so.
- **Follow [the writing style](../docs/WRITING.md)** in every language.
- **An address that changes needs a redirect** in `public/_redirects`.
- **A command goes in a block marked `sh` or `powershell`.** The site gives it its colors, prompt and copy buttons (`src/lib/commands.ts`). An `sh` block with a `powershell` block right after it is the same step on two systems and becomes tabs.
- **No inline styles and nothing loaded from other sites.** The content security policy refuses both.
- **`public/licenses.txt` names the code and typefaces of others that the site serves.** Read their licenses again when Pagefind or a typeface changes version. `npm run test:site` fails until the file names the version of Pagefind in use.
- **Data of the marketplace is text by strangers.** Print it as text, never as HTML. Do not request `/v1/listings/…` to show a page, because that counts as a download.

## The installers

`modelshot.dev/install.sh` and `modelshot.dev/install.ps1` come from `installers/`. They find the newest release on GitHub, compare the checksum of the package before they unpack it, install for the current user without administrator rights and run `modelshot --version` once before they change anything. If only previews are published, they take the newest one.

`python3 test/installers.py` runs them against a stand-in for GitHub. On Linux it uses a home folder of its own. On macOS and Windows it changes the applications of the user, so there it only runs on GitHub.

## Put it online

The owner decides when the site goes online. It is online since 2026-12-22. The first four steps are needed once.

1. **Create the Worker** `modelshot-website` in Cloudflare, empty and without a `workers.dev` address. A token can only be limited to a Worker that exists.
2. **Create the token.** Open [Account API tokens](https://dash.cloudflare.com/?to=/:account/settings/api-tokens) and give it the role *Editor* on that one Worker. It cannot reach anything else in the account.
3. **Save it on GitHub.** In [Settings, Environments](https://github.com/occarjlg6/modelshot/settings/environments) create `website`, limit it to the branch `main` and the tags `v*`, and add the secrets `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`.
4. **Connect the address.** Run the workflow *Deploy website* once. Then open the Worker in Cloudflare and add the custom domain `modelshot.dev` under Settings, Domains & Routes. The mail records of the domain stay as they are. For `www.modelshot.dev`, add a proxied `AAAA` record with the content `100::` and a [redirect rule](https://developers.cloudflare.com/rules/url-forwarding/examples/redirect-www-to-root/) to `https://modelshot.dev`. Turn off *Web Analytics* and *Email Address Obfuscation* for the domain: Cloudflare turns them on by itself, and both add a script to every page, while the privacy page says that there is none.
5. **Later changes** go online when the owner runs *Deploy website* on `main`. Publishing, editing or deleting a release runs it too, so that the download page offers the right version. GitHub runs that one under the tag of the release, which is why the environment has to allow `v*`.

The free plan covers the start. Files are free, and only the pages under `/marketplace/` and unknown addresses count as requests, 100,000 a day.
