# How Modelshot measures change

A snapshot describes the responses observed under recorded conditions. A decline could reflect randomness, changes to routing, model settings, missing answers, task mix or grading. Even a statistically convincing difference cannot establish intent, permanence, training contamination or a change to model weights.

## Design

The default demo is a controlled version 2 simulation of a fixed benchmark, so it has only the replay track. Its 25 questions and scripted answers show losses, gains and partial credit. The legacy `demo --legacy` pair contains two ordering puzzles and a trusted Rust code-reading question. That pair supports exact point differences only.

- **Replay.** Preserve the prompts, references, criteria, generator and evaluation seeds. Compare exactly matching tasks and attempt numbers. Pairing removes one source of variation, the task itself.
- **Fresh.** Generate new examples with the same category, skill and design difficulty distribution. Rechecks reject overlap with the preceding run. A longer sequence may repeat older tasks. The fresh score is a comparison between groups, never a list of newly failed individual questions.
- **Difficulty.** Design levels 1–3 change structural parameters, including ordering size, rule dependencies and document length. The registry uses 32, 256 or 1,200 unit and vault entries per table. These levels have no empirical population calibration. Public generators can still be learned. Duplicate filtering operates on text and cannot detect all semantic equivalents.
- **Private packs.** A family supplies data variants at a common labeled difficulty. Pack authors must check solvability and equivalence themselves. Choosing from a finite pool introduces dependence.

The generator uses a versioned SHA-256 stream separated by slot. A seed fixes benchmark instances under that version. It cannot force identical answers from a model. The replay and fresh seeds, generator, tasks, reference material and rubric are stored so the claim can be checked.

## Design version 2

The six built-in slots start at levels 1, 2, 1, 3, 2 and 3. Each subsequent six-slot cycle advances each skill one level modulo three. Quick therefore contains two of each level per track. An explicit level still takes precedence. Version 1 plans remain on version 1 for verification and recheck.

The replay seed and occurrence within level lock the math, Rust iterator and JSON sorting operations for a paired series. Independent slot streams supply new inputs. Compare shows the Fresh mix by operation and level and warns about different counts in older runs. Many features still vary within an operation. Equal counts cannot establish equal difficulty. Level 3 math tracks a warehouse across eight days of arrivals, capacity constraints, lost demand and optional expiry or delayed replenishment. An independent test computes total demand minus units served.

Fixed community selections contribute only Replay. Both generation seeds are zero because all selected inputs are literal. The pack records the selection itself. Rechecks use the identical tasks. There is no Fresh estimate or gap in this design.

## Checking difficulty

`modelshot calibrate` audits the proposed levels using an explicit collection of saved studies. Use the same candidate configuration, repetition count, generator, private pack and grader. Vary seeds and difficulty according to a predeclared plan. The command rejects mixed observed identities and requires agreement on available model identity fields across files. Unknown metadata can still hide a provider change.

Only the first occurrence of each distinct fresh prompt contributes, in file order. Regrades and duplicate files cannot create extra samples. One method is selected for the entire profile. Average graded attempts per task, then average the resulting task scores within category, skill and level. The full-credit rate uses the same weights. Include ungraded tasks in coverage. The 95% resampling intervals use the task bootstrap described below with at least 12 graded tasks and nonconstant draws. A common template may induce correlation even among unique prompts.

This is a descriptive check within one candidate and collection. Reversal of the intended difficulty order can indicate an unhelpful generator parameter or sampling noise. Replicate on independent candidates and seeds. No user snapshot or generator setting is rewritten.

## What earns points

Each active criterion is worth one point. A graded answer's fraction is its awarded points divided by the available points. Preserve full text even when the displayed criterion uses an excerpt.

| Rubric | Rule |
| --- | --- |
| Exact | Byte-for-byte string equality after JSON decoding. No whitespace normalization |
| Short answer | One point when the final answer of the reply equals the reference. The reply announces that answer, holds it alone on its first or last line, or gives it in a sentence that only repeats the question, in the same order. Letter case, bold, LaTeX, articles and the format of a number are ignored, and numbers are compared by their exact value, so `1/4` equals `0.25`. Numbers in words count up to twenty. Dates and times are compared by their value, unless the question asks for a form such as `HH:MM`. Two different answers or another word earn nothing. The question decides about units and options: a unit that it names can be missing, and an option counts by its label or its text. If it names no unit, the unit of the reference is part of the answer, and an equal amount in another unit counts. A reference without a unit leaves it to the reply, unless this contradicts a unit that the question uses. The output of a program, a version and a code are compared as text, with their capital letters. `bbeh_v1` is the older and stricter form of this rule |
| JSON fields | One point for exactly the requested top-level keys, plus one per matching typed value. Reject duplicate top-level keys and trailing prose. Extra keys lose the shape point. Key order is irrelevant |
| Written | No automatic writing-quality score. Require one explained binary mark per rubric item from a human or explicitly requested judge |
| Rust program | One point for successful execution with the correct number of lines, plus one for each of 30 exact output lines. A compile or runtime failure, or output over 16 KiB, earns no correctness points. A missing backend or execution timeout leaves the response ungraded |

**Difficulty signals.** The skill view reports the mean range of scores within tasks with at least two graded attempts. It excludes tasks with fewer grades. A possible ceiling or floor is flagged only for a fully graded group with at least 12 distinct tasks, all perfect or all zero, outside simulations. This is a conservative descriptive heuristic. It is not a significance threshold. Calibration groups distinct Fresh prompts by skill and design level. Synthetic runs validate arithmetic only.

**Format diagnostics.** Completed deterministic answers retain their strict original points. The diagnostic finds the final answer of a response without the reference, using the reader of short answers, and compares the two afterwards. Integers and access numbers compare by their exact decimal value, Rust vectors by their elements and orderings by their letters, whatever signs stand between them. For JSON it takes the last complete object that has every requested key and checks the typed values independently of the exact key set and wrapper. A response is unclear when it gives several answers that differ, denies or withdraws one, adds another unit or gives none. An unclear answer never counts as right. The form of an exact text in another benchmark is unknown, so there a mismatch remains unverified. Missing and truncated responses receive no diagnostic. The [BBEH selection](../examples/BBEH.md) uses its own explicit final-answer criterion. The original points, response and reference remain intact. Every score comes with the number of its format-only misses and unclear answers, per track, category and skill. These counts are derived on reading and are not stored in a snapshot. Compare flags a majority of format-only misses among lower-scoring matched replay attempts. This suggests checking the response instructions before drawing conclusions about reasoning.

**Extraction is rubric-specific.** A single unlabelled or Rust fence around a complete program can be removed before isolated compilation. A single unlabelled or JSON fence can wrap a judge verdict. The judge still has to meet the full schema and rubric. Neither concession changes a candidate's exact or JSON-field score.

The optional `rust-repository-repair` task uses the JSON rubric. Its synthetic crate has two faulty expressions and a caller that combines them. The reference checks both fixes, the old and new traces and the remaining capacity. It measures constrained repair and cross-file reasoning. It supplies no evidence about unrestricted repository editing.

Rust cases include six boundary examples and 12 seeded inputs with a related transformation each. Permutation preserves a pair count. Translation preserves run lengths. A separate bounded batch tries smaller inputs, including single deletions, prefixes and suffixes. The shortest observed failure can help explain a defect. It may show a different failure and has no guarantee of global minimality. These probes cannot alter the score. Exact regrading uses the recorded execution output and trusted oracle without running the program.

A human override can also supply one holistic verdict for a deterministic answer. The most recent valid review is effective by default. A method filter selects the latest available grade by that method. Failed judge responses never replace a verdict. Preserve the previous grades, reviewer, timestamp, evidence and, for AI review, the judge identity, request, response and parsed marks. Inspect possible prompt injection, judge drift and disagreements before using subjective results.

## Aggregation and missing values

1. Average graded attempts for each task. Full credit is measured separately as the fraction of scored attempts earning every point.
2. Average task means within each track, category and skill. A code answer with 31 criteria gets the same task weight as one exact arithmetic answer.
3. Display response and task coverage. Timeouts, rate limits, refusals, truncations, malformed protocol responses, missing manual answers, unreviewed writing, cancellations and skipped requests do not receive zero by default. A completed answer with invalid requested JSON can earn zero because its completion itself is valid.

Coverage counts graded **attempts** against planned attempts. A run with 32 graded answers out of 50 is partial, even if all 32 earned full credit. A paired estimate can have fewer contributing attempts than either record, so it has its own matched count. Previously scored replay attempts that lost their grade appear as newly ungraded in failure views. Method filters can also exclude grades. Check the original response status before interpreting missing evidence.

Missingness may depend on difficulty. A run with many timeouts can have a higher observed mean even when its service quality is worse. Review coverage and operational metrics before judging a change. There is no combined intelligence score.

## Comparing two records

The engine requires the same simulation class, suite settings, generator, replay seed, grader and repetition count. Every replay task is checked for equality. It reports differences in candidate configuration and observed model identities. Identity comparisons use known values from completed responses on both sides. A failed request or missing version cannot by itself establish a change. The remaining post-call spending threshold is a session control. It stays in the record and does not define candidate identity. This permits explicit comparisons between different models. Changes in reviewer or model configuration can confound interpretation. The comparison therefore names another judge, another configuration of the judge and another reviewer. It keeps those pairs, because their method is the same.

**The same responses are one observation.** A review, a judgment or a regrade makes a record with the model, the plan and the responses of its source. Comparing the two shows what the graders changed. It gives no exact test, no interval and no material change, because the model answered only once.

**Replay estimate.** Within a task, retain only paired attempt indices with a scored result from the same method. Compute each task's mean before and after on those indices, then the equal-weight mean difference across usable tasks. Exclude a task with no matched attempts. For a single attempt, report changes into and out of full credit separately. A difference of −0.08 corresponds to a loss of eight percentage points.

**Fresh estimate.** Average attempts by task, independently on each side. Form strata by category, skill and difficulty. Exclude strata missing a scored side or mixing effective grading methods. Weight each remaining side's stratum mean by the planned number of slots in that stratum and renormalize. “Usable slots” describes the weight retained, which may exceed the number of graded responses. Check the original response counts. The estimator assumes comparability within strata. If fresh prompts overlap, the comparison is descriptive only.

**Content and format.** The strict score falls when a right answer arrives in the wrong form. For each comparison, report how many replay tasks declined only for that reason, and how many matched attempts have the right content before and after. A task counts as declined for its format alone if every attempt that scored lower does. These counts are descriptive. The score, its interval and the exact test stay strict.

**One alarm.** Only the exact test on replay raises an alarm: the two-sided p value is at or below 0.05 and more tasks lost full credit than gained it. The CLI option `--fail-on-regression` applies this rule. It also returns a failure if there is no test: several attempts for each task, fewer than six comparable replay tasks, or two records with the same responses. A lower score, a change that reaches the practical threshold and a single task that declined are observations. In a pilot with real models, at least one task declined in 164 of 202 comparisons of a model with itself. A missing response does not trigger the rule. Check coverage separately.

**Clues beside the score.** Two observations are reported as notes. They enter neither the score nor the exact test, and they do not trigger `--fail-on-regression`.

- **Reasoning.** For each replay task, sum the reported reasoning tokens over the attempts that are complete and have a count on both sides. Count the tasks that took fewer and those that took more, and apply the two-sided exact sign test to them. The note appears if p is at or below 0.05, the total changed by at least 10% and its direction agrees with the majority of the tasks. Both runs need the same request: provider, requested model, address where both have one, parameters and system prompt. In saved responses of two models compared with themselves, the sign test alone gave 3.4% to 5.8% false notes, and 1.2% to 3.0% with the minimum of 10%. It found six of nine reductions from medium to low effort in three frontier models with 50 questions, and the score found one. The rule was chosen after seeing these responses, and the three reductions of each model share one run, so the figures are descriptive. Reasoning length is not quality: a smaller model can reason more than a larger one.
- **Another model.** If both runs asked the same provider for the same model, count the responses whose returned name, or version under the same name, differs from the one in the other run. A response without a name on both sides is left out. A server can report another name for the same weights, and the same name for others.

**Questions that are too easy.** If more than 85% of at least 12 graded responses are right, whatever their format, the programs say so. Two models of very different ability can then have the same score, and a decline can go unnoticed. Simulated records are left out.

Report the signed replay-minus-fresh gap for each run. Investigate sampling and difficulty before hypothesizing memorization.

## Uncertainty and decisions

- **Effect size and importance.** The effect is the latest mean minus the baseline mean. The CLI's practical threshold defaults to five percentage points (`--threshold 0.05`). Choose a threshold that matters to your application before seeing the results. Practical importance and statistical evidence answer different questions.
- **Intervals.** Use 4,000 deterministic bootstrap draws with replacement, with ordered draws 100 and 3,900 as the nominal 95% limits. Replay resamples task differences. Fresh resamples the two sets of task means independently within each stratum, retaining planned weights. Require 12 usable task pairs on replay. Fresh requires at least 12 observed task means per side across retained strata and at least two per side in each one. Count tasks with evidence even when a stratum has more planned slots. Overlapping fresh prompts and degenerate bootstrap distributions suppress intervals. These are exploratory pointwise intervals with no simultaneous-coverage guarantee.
- **Interpreting missing intervals.** Under the default mixed difficulty, quick and standard contain singleton fresh strata. Try thorough for more observations per stratum. A single difficulty can also provide more repetitions per stratum but changes the benchmark design. Even large comparisons can lack usable variation. The 12-task floor excludes especially small samples and cannot ensure nominal coverage. No fresh-track significance test is performed.
- **McNemar's exact test.** Only for single-attempt binary full-credit transitions on replay. If `L` tasks lost full credit and `G` gained it, under the null the direction of each discordant pair is equiprobable. Compute twice the lower binomial tail through `min(L, G)` with `n = L + G` and `p = 0.5`, capped at one. With no discordance the p value is one. The test addresses a change in full-credit probability. It need not agree with an analysis of partial points.
- **Multiplicity.** The all-replay test is the primary comparison. Category-level replay tests are a secondary family with Holm adjustment. The CLI uses a two-sided 5% threshold. This does not correct for repeated monitoring such as a schedule, choosing categories after inspection or comparing many models.
- **Power.** `modelshot power --pairs 50 --discordance 0.30 --effect 0.15` gives approximately 40.67%. The calculation sums over possible discordant counts and their directional splits under the specified alternative. It assumes independent pairs, an unadjusted two-sided exact test and an absolute net effect bounded by discordance. A low-powered null result is inconclusive.

Repeated attempts are clustered within tasks. Tasks can still be correlated through shared templates, model outages or sampling time. The bootstrap and exact test assume independent task units. Treat results cautiously, especially for small suites, sparse categories, incomplete data and repeated inspection. Replicate on independent runs before acting on a candidate regression.

### Worked example with scripted responses

Run [the standard mock pair](USAGE.md#first-captures) and the [independent Python check](SNAPSHOT_FORMAT.md#independent-verification). All 25 replay tasks earned full credit in the baseline. Sixteen kept it, nine lost it and none gained it. Each loss in this example earned zero. The change in mean score is therefore `16/25 − 25/25 = −0.36`, or −36 percentage points. Partial credit can make the change in mean score differ from the change in full-credit rate.

McNemar's exact test conditions on the nine pairs whose full-credit status changed. Under the null hypothesis of equal directional probabilities, each independent change is as likely to be a gain as a loss. All nine pointing in the same direction has two possible outcomes among `2⁹` equally likely directional sequences. The two-sided p value is `2/512 = 0.00390625`. The 16 unchanged tasks affect the size of the observed difference. They provide no information about the direction of a change, so the conditional test excludes them.

The script deliberately forces those losses. This exercise checks the arithmetic. For a real comparison, dependence between related tasks can make this calculation too optimistic, and the p value cannot tell you the probability that a provider altered its model.

## Time series and operational observations

History counts each content ID once. It groups baseline and recheck records by model configuration, plan settings, replay seed, repetitions, generator and grader. Only fully graded baselines and rechecks enter a trend. Recovery, regrade and review records stay inspectable in history. A changing stop threshold alone cannot split a series. The CLI describes replay trends after three observed scores. It reports the least-squares slope against run index and largest adjacent change. The maximum drawdown captures the largest decline from a prior peak, even if the series subsequently recovers. These are descriptive indicators. The index is observation order, not elapsed time. Gaps, selection and multiple looks may mislead.

Response latencies use available observations. The median is the lower middle sample and p95 uses nearest rank. Throughput divides recorded output tokens by total observed request duration where both are available. Retry backoff contributes to end-to-end timing. The wait for a rate limit does not. Provider semantics can differ for reasoning tokens. See [provider accounting](PROVIDERS.md) for monetary coverage. Historical copies of the same captured calls must never be treated as new spending.
