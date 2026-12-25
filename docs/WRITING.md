# Writing style

For every text of Modelshot: desktop app, command line, manual, website, marketplace, release notes and their translations. The model is the documentation of Rust, GitHub, VS Code and Docker.

- **Use conventional terms.** "System requirements", not "What your computer needs". "Quickstart", not "Your first five minutes".
- **Keep headings short and searchable.** Noun phrases or imperatives in sentence case, without questions, full sentences or "your".
- **Assume technical competence.** Define only the terms of Modelshot: snapshot, baseline, recheck, Replay, Fresh, full credit, coverage. Do not explain what an API key, a token or a checksum is.
- **State what a thing does.** No reassurance, no praise, no analogies for known concepts, and nothing that repeats the heading, the label or the previous sentence.
- **Translate the meaning.** Use the words of developers in that language, and split, merge or reorder sentences freely.

## Terms

| Use | Not |
| --- | --- |
| desktop app, app | the application, the window (for the program) |
| run | ask again |
| scored lower, scored higher | got worse, got better |
| model's answer, response | what came back |
| supported, required, optional | works with, you need, only if you want |
| cloud provider | the company that offers the model |
| not supported, unavailable | does not know, does not answer |

Quote labels, commands, options, file names and messages exactly as they appear.

## Manual

- One section for one page, setting, command group or problem. Do not add a section that a sentence elsewhere covers.
- The first paragraph says what the thing does. Leave out what the label already says.
- Write a setting as `Default: X. Range: Y.`, with the effects that are not obvious before it.
- Use a table for values that a reader looks up, and numbered steps only for a real order.
- State a fact once and link to it. List the options of a command in its `--help`, not in the manual.

## Precision

- A lower score is an observation. Do not write that the model changed or was degraded.
- The p-value is the probability of a split at least this uneven if gains and losses were equally likely. It is not a confidence. **Change detected** means that p is at or below 0.05, so the difference is larger than random variation usually explains. It does not say why the score changed. **No clear change** does not mean "no change".
- Replay compares the same questions, Fresh compares different ones. The exact test counts only answers that moved into or out of full credit.
- Missing and ungraded answers are never wrong answers.
- Keep every condition about money and permission. "May be billed" stays "may".
- A checksum shows that a file is the published one. It does not identify the publisher.
- A comparison names both snapshots, **Baseline** and **This snapshot**. Do not call the second one the latest, because a reader can choose an older one.
- Label simulated data wherever it appears.
- State tested versions as tested, not as minimum versions.
