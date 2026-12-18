# How to interpret an M1 comparison

All results are simulated. The question this prototype can answer is **which recorded answers changed score under the same grader on exactly the same tasks?**

## Constructing the benchmark

`demo-v1` accepts an unsigned 64-bit seed (default 42). Multiply it by `0x9e3779b97f4a7c15` modulo 2⁶⁴ and take the upper 32 bits as `i`. The two variant indices are `i % 12` and `floor(i / 12) % 48`. This mapping is deterministic and predictable. It makes no claim of independent uniform sampling.

For each size, the low bit selects a clue family. The remaining index selects a permutation by successive swaps among remaining letters. The generator knows the order by construction. Three-letter tasks use a precedence chain or separated endpoints with a precedence rule. Four-letter tasks use ordered adjacent blocks or forbidden neighbors with an orientation rule. The solver reads only the public text and tries all 6 or 24 permutations. It rejects ambiguous, inconsistent or invalid puzzles. Tests exercise every variant. The 60 prompts yield at most 576 distinct pairs, so different seeds can repeat tasks.

The third task asks for the output of a fixed Rust function on a boundary case. The reference is checked against trusted repository code in a unit test. The demo never compiles submissions. This question measures a simulated code-reading answer only.

## Scoring and comparison

- The baseline mock solves the puzzles and has a scripted Rust answer. The second mock keeps the smaller answer, reverses the larger order and inserts a spurious zero in the Rust vector.
- `deterministic/exact-v1` assigns 1 if the decoded raw response equals the expected string and 0 otherwise. No trimming, case folding, Unicode normalization, partial credit or judge model. One criterion per task, weight 1. The displayed first difference counts Unicode scalar values starting at one, including an early end of text.
- A pair requires equal seeds, generator and grader versions, and all ordered challenge fields. For each task subtract the earlier points from the later points. A negative change is labeled regressed, a positive change improved, and zero unchanged. Two different wrong answers can have unchanged scores. The argument order sets the direction. Parent mismatch is reported separately.
- The summary counts challenges by direction. The failure filter keeps second-run failures in the detail view. All pairs contribute to the summary. Invalid runs abort comparison. No missing result is silently scored zero.

## Limits of inference

The demo is a controlled illustration with two injected errors and one unchanged control. It cannot estimate a population effect, uncertainty, contamination, intent or a change to model weights. A seed reproduces the benchmark and these scripted behaviors. A stochastic provider may return different outputs. Rescoring stored evidence is a separate reproducibility goal.

Before real inference, define the response as a sampling unit, account for repeated attempts and related tasks, and report infrastructure failures separately. Compare exact replay tasks in pairs. Analyze fresh tasks within matched generator, difficulty and category groups. A gap between tracks suggests an investigation only. Specify practical thresholds, sample size, uncertainty and multiple-testing policy before drawing conclusions.
