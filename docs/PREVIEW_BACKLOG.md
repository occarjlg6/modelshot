# Desktop backlog after the public preview

Stable issue numbers come from the 0.2.2 desktop review. These are open proposals. Keep the numbers when moving work into implementation.

## P2 · Desirable improvements

- [ ] **#13 · Saved models.** Store several local provider and exact identifier pairs per provider with optional aliases. Support editing and deletion. Switch between three saved models after restart without changing the benchmark, contacting an endpoint or saving secrets or consent. Preserve historical snapshots.
- [ ] **#14 · Generation and limit profiles.** Create, duplicate, edit and delete named profiles independently of #13 and the benchmark. Cover output tokens, request cap including retries, temperature, top p, timeout, retries and supported reasoning effort. Preserve unspecified defaults. Require explicit inclusion of a system prompt. Preview resolved settings, unsupported options, raised limits and partial coverage. Keep requested and confirmed settings distinct. Switching from one to twelve requests must preserve the seed and historical settings. Never persist credentials or consent in a profile.
- [ ] **#12 · Timestamped HTML names.** Suggest an editable UTC export timestamp including milliseconds, e.g. `modelshot-2026-12-18T20-57-21.512Z.html`. Use Windows-safe separators and a numeric suffix on collisions. Test two consecutive exports and protect existing files even with manual names.
- [x] **#02 · Font scaling.** Ctrl + wheel up/down scales the interface from 80% to 200%. The first size suits the display, and the chosen one is kept. The painted-screen tests check every page at the smallest window, which is what large text leaves of a small display. Wayland, macOS and Windows need a check by hand.

## P3 · Follow-up after preview feedback

- [ ] **#15 · Browse provider models.** Add a button beside the identifier for authenticated catalog requests on supported providers. Reconcile the original consent checkbox proposal with separate permission for listing. Only a deliberate click may send a request. No prompts or evidence. Paginate, filter and show exact identifiers, names and available retirement information. Preserve manual entry and offer #13. Test empty results, authorization failures, disconnections and stale responses after a provider change with mock HTTP. Anthropic offers GET /v1/models.
- [ ] **#01 · Light and dark themes.** Check contrast for tables, plots, errors, text selection and search highlights. The chosen theme is kept after closing since [ADR 037](DECISIONS.md#adr-037--keep-interface-settings-apart-and-help-before-asking).
- [ ] **#03 · Quick find.** Ctrl + F and Ctrl + K open the same global search. Navigate, scroll to the match and fade its theme-aware highlight after 1,000 ms.
- [ ] **#11 · Forced X11 window loss.** Reproduce the winit BadWindow failure separately from normal WM_DELETE_WINDOW. Check recovery and stored data. Escalate immediately if normal shutdown or evidence integrity is affected.
- [ ] **#16 · Provider icons.** Bundle permitted marks locally in the selector and selected value. Identify the endpoint provider even for routed models. Keep labels and neutral fallbacks, including mock, manual and compatible.

## P4 · Product decision

- [ ] **#04 · Desktop focus and possible CLI retirement.** Keep both clients available pending owner review. Inventory CLI-only capabilities, including calibration, power, AI grading and advanced filters. Evaluate migration, automation, CI and headless workflows and separate packaging before deciding. Preserve the independent Rust engine.
