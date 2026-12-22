# Providers, identity and spending

Every hosted operation uses the user's own provider account. There is no Modelshot billing account, proxy, hosted database or built-in API key. Modelshot never computes a price from a public rate card or a token count.

## Choosing an adapter

| `--provider` | API or input | Credential | Spending evidence |
| --- | --- | --- | --- |
| `mock` | `perfect`, `regressed` or `flaky` | None | Simulated candidate, no inference calls |
| `manual` | `prepare` and `import` | None | No billing endpoint |
| `ollama` | `http://127.0.0.1:11434/api/chat` | None | No supported per-request charge |
| `compatible` | `http://127.0.0.1:8080/v1/chat/completions` | None | No supported per-request charge |
| `openai` | OpenAI Chat Completions | `OPENAI_API_KEY` | Organization totals cannot identify one request |
| `anthropic` | Anthropic Messages | `ANTHROPIC_API_KEY` | Organization totals cannot identify one request |
| `gemini` | Gemini `generateContent` | `GEMINI_API_KEY` | This endpoint supplies usage without a per-request bill |
| `openrouter` | OpenRouter Chat Completions | `OPENROUTER_API_KEY` | Exact reported USD when supplied for that request |

**Unavailable never means free.** Different API versions, organizations or account-level billing products may offer other data. Modelshot reports only evidence supported by the selected adapter. A locally running model can still consume hardware and electricity or forward traffic elsewhere. Choose a trusted local server and model. The adapter can constrain its own connection to loopback, but cannot regulate what a separate server does.

On desktop, choose a hosted provider and enter the model identifier. Open **Review snapshot** or **Review schedule** to set request limits and use **Temporary API key**. Opening the review makes no requests. A nonempty entry takes precedence over that provider’s environment variable. The masked field can be cleared manually and resets on leaving review, changing provider, loading a baseline or dispatch. A schedule retains its own key until the timer and any in-flight call finish. An environment key indicator only confirms availability. Authentication requires an authorized operation. No automatic test call is made.

For the CLI or as a desktop fallback, configure keys in the environment of the process that runs Modelshot. Use a scoped key and a spending limit on the provider account where available. Never paste a key into a prompt, model identifier, CLI argument, private pack or configuration file. The program has no dotenv loader. Provider requests set an authorization header in memory. Modelshot never sends its provider keys to local endpoints. Never attach raw snapshots or detailed reports to public bug reports.

## Preview without sending

```sh
modelshot snapshot --provider openai --model MODEL_ID --preset quick --max-requests 3 --dry-run
modelshot snapshot --provider openrouter --model VENDOR/MODEL --max-requests 5 --stop-at 1.00 --dry-run
```

Replace the example IDs with identifiers supported by your provider. `--dry-run` requires no key, sends no requests and produces no snapshot. It shows a ceiling on inference requests, a rough full-plan input token count at four UTF-8 bytes per token, and the sum of requested output limits. The input approximation excludes provider wrappers, can be inaccurate for code and non-English text, and does not shrink with a smaller request limit. None of these quantities is a monetary estimate.

Short settings such as `1`, `mock` and `ollama` are common placeholders. Values shorter than eight bytes after trimming cannot authenticate a hosted request and are excluded from credential-echo checks. A match with a longer configured credential names the variable and blocks storage. Never put secrets in evaluation material.

A live hosted capture requires removing `--dry-run` and adding `--allow-remote`. That authorizes transmission and potential charges. This flag is also required for hosted rechecks, judges and schedules, even if a snapshot or preferences file names a hosted model. A candidate request includes the model settings, system prompt if configured and one public task prompt. An AI judge request additionally includes the reference, rubric and answer under review.

For a local model you already have, run `modelshot snapshot --provider ollama --model LOCAL_ID`. An alternative origin must use HTTP on `127.0.0.1`, `localhost` or `[::1]` with an explicit port. Supply only the origin, for example `--endpoint http://127.0.0.1:11435`. The CLI requires explicit confirmation of a custom local endpoint on recheck. Redirects are disabled. Cloud providers use fixed HTTPS destinations. A bare model ID uses an explicitly configured provider. With the default mock provider, an unrecognized name is rejected. Specify the provider or use a documented mock profile such as `mock:perfect`. A dry run performs the same endpoint and model-path checks as a live request.

## What a charge means

1. Read OpenRouter's numeric `usage.cost` on the completion response.
2. When missing and a request ID exists, ask `GET https://openrouter.ai/api/v1/generation?id=…`. Accept `data.total_cost` only if its generation ID matches exactly.
3. Parse the original number without binary floating point. Store a decimal USD string, the source field, and the linked-account flag when present. The supported precision is 18 fractional digits. Unsupported or absent values remain unknown.
4. Report covered responses and missing attempts. A literal zero supplied by the API is valid. Partial coverage is labeled. A linked upstream account may have separate charges. The available amount covers only what OpenRouter reports. No inference about taxes, credits, later adjustments or the final invoice is possible.

A timeout or retry may still incur a charge. An interrupted or unreported attempt prevents a complete total. A skipped task never implies a paid request. Candidate costs and AI judge history are presented separately. A review or offline regrade carries its ancestors' evidence. **Never add the amounts across parent and child records to compute a bill.** An unusable judge response is retained as a failed judgment and cannot change a score.

See [OpenRouter usage accounting](https://openrouter.ai/docs/use-cases/usage-accounting) and the [generation API](https://openrouter.ai/docs/api/reference/generations/get-generation). Endpoint availability can change. Inspect the saved response metadata and charge source.

## Controls and failures

- `--max-requests N` limits inference attempts per run including retries. It does not count read-only metadata lookups, such as Ollama tags or the OpenRouter charge query. A lower cap can leave later categories and the fresh track unobserved, which biases comparisons.
- `--stop-at USD` works with OpenRouter only. It stops **after** a provider-reported amount reaches the threshold, or once a charge is missing or known to involve linked upstream billing. The final request may exceed the threshold. In a foreground schedule the threshold is cumulative for that session. An unknown charge stops a threshold-controlled session. This is an optional post-call control. The remaining threshold is stored for audit and excluded from model-configuration comparisons, calibration keys and trend grouping.
- `--budget USD` requests a guaranteed hard spending limit. No current adapter supports that guarantee, so the command rejects the operation before dispatch. For strict budgets use provider-enforced controls.
- `--retries` defaults to zero. Set 1–3 for transient transport failures, timeouts, rate limits and HTTP 5xx responses. Backoff begins at 500 ms and doubles. A configured stop threshold disables retries. `--timeout-seconds` defaults to 90 and accepts 1–900. An answer that stalls halfway counts as a timeout. A retry can cause duplicate provider work and billing.
- Valid HTTP `Retry-After` delays in seconds or HTTP dates are respected before retrying or sending the next prompt. A wait longer than 30 seconds or the request timeout ends dispatch for this capture. A stop during a delay or between retries sends nothing more.
- HTTP 401 or 403, a response containing a configured credential, or three consecutive failures of the same transport, timeout, rate limit or HTTP error type halt dispatch. Retries count. An unanswered request is a separate outcome from a request that was never sent. Evidence is retained, and an all-failed network capture exits unsuccessfully in the CLI. A stopped or wholly failed capture halts its foreground schedule.
- A compatible local endpoint can report `stop`, `eos` or `eos_token` for normal completion. Missing or unfamiliar finish reasons with answer text leave the text available for inspection and the response ungraded. Reasoning tokens may exhaust the output cap. Check truncations and graded coverage before comparing scores.
- No built-in tool invocation is enabled. Output caps default to 512 tokens, range 1–32,768. `--temperature`, `--top-p`, `--reasoning-effort` and `--system-file` are optional. Temperature goes from 0 to 2, and to 1 with Anthropic. A specific model may reject a supported adapter setting. An HTTP error is preserved as an unavailable observation. Modelshot does not silently change settings to make it work.

## Identity and provenance

Each response keeps the requested model on the run, plus the returned identifier, explicit model revision if provided, serving provider, request ID, system fingerprint, finish status, latency and available usage counters. Gemini exposes `modelVersion`. Ollama's native adapter queries local tags before and after generation and records a matching SHA-256 manifest digest when both agree. A compatible endpoint may only report a backend fingerprint. When a provider gives an alias and no revision, the exact revision stays unknown. An alias, backend fingerprint or manifest digest cannot prove which weights served a request.

Manual records distinguish consumer chat, coding agents, API calls, local runs and unknown settings. A person-entered label cannot authenticate the service. Missing metadata stays missing. The live cloud adapters use text-only requests and have been tested with fixtures, without paid API calls. See [current validation](PROJECT_STATUS.md).
