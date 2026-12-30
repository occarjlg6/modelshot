# Providers, identity and spending

Every hosted operation uses the user's own provider account. There is no Modelshot billing account, proxy, hosted database or built-in API key. Modelshot never computes a price from a public rate card or a token count.

## Choosing an adapter

| `--provider` | API or input | Credential | Spending evidence |
| --- | --- | --- | --- |
| `mock` | `perfect`, `regressed` or `flaky`. The offline example records `example` | None | Simulated candidate, no inference calls |
| `manual` | `prepare` and `import` | None | No billing endpoint |
| `ollama` | `http://127.0.0.1:11434/api/chat` | None | No supported per-request charge |
| `compatible` | `http://127.0.0.1:8080/v1/chat/completions` | None | No supported per-request charge |
| `openai` | OpenAI Chat Completions | `OPENAI_API_KEY` | Organization totals cannot identify one request |
| `anthropic` | Anthropic Messages | `ANTHROPIC_API_KEY` | Organization totals cannot identify one request |
| `gemini` | Gemini `generateContent` | `GEMINI_API_KEY` | This endpoint supplies usage without a per-request bill |
| `openrouter` | OpenRouter Chat Completions | `OPENROUTER_API_KEY` | Exact reported USD when supplied for that request |

The server of llama.cpp listens on port 9931 since its version 0.7.0, so it needs `--endpoint http://127.0.0.1:9931`.

**Unavailable never means free.** Different API versions, organizations or account-level billing products may offer other data. Modelshot reports only evidence supported by the selected adapter. A locally running model can still consume hardware and electricity or forward traffic elsewhere. Choose a trusted local server and model. The adapter can constrain its own connection to loopback, but cannot regulate what a separate server does.

## Keys in the desktop application

Choose a hosted provider in the first step of a new check and paste its key into **API key**, right below. **Get a key** opens the page of that provider where an account creates one. The key belongs to that provider alone and is only ever sent there. Modelshot refuses a key whose beginning names another provider. A key in the field takes precedence over the environment variable of the provider, and one that cannot be used never falls back to it.

The key stays in memory while Modelshot is open, also when you change page or provider. **Remove key** forgets it. A running schedule keeps its own copy until the timer and any call on its way finish, and the form says so. Permission to send and pay is a separate choice on the review page. It is never kept, and a change of the key clears it.

### Remember a key on this computer

The box **Save this key securely in GNOME Keyring** is empty until you tick it. On Windows it names Windows Credential Manager. While no box is ticked, Modelshot does not open the password store of your system. When you tick it, the key goes there and never into a file of Modelshot:

| System | Where the key is kept |
| --- | --- |
| Linux | GNOME Keyring, if it is set up, running and has a password. Nothing is saved in any other store. |
| Windows | Credential Manager, for this computer only. The entry does not travel with a work account. It is as safe as the password of your Windows account. |
| macOS | Not offered. A Mac ties a saved key to the signature of the program. The builds have no signature that lasts from one version to the next, so every update could ask for your password again. |

GNOME Keyring encrypts with a password, usually the one you sign in with. If it has none, which some people choose so that nothing asks them for it, it writes plain text and does not say so. Modelshot therefore sends a made-up value first and looks at the files of the keyring. It saves your key only if an encrypted file has just been written and the value cannot be read in any of them. It looks again after saving and whenever it reads a saved key, and warns you if a file shows it. Other stores for Linux, such as KWallet or KeePassXC, offer the same interface. Modelshot has no way to check how they write their files, so it saves nothing in them and tells you.

**What this protects.** Someone who gets your disk, a backup or a copy of your files cannot read the key without your password. A weak password protects it badly. On Windows an account without a password does not protect it at all, and Modelshot cannot tell. **What it does not protect.** A program that runs with your own account can ask the store for the key, just as Modelshot does. No password store on Linux or Windows prevents that. Leave the box empty on an account you share, and use a scoped key with a spending limit.

Untick the box to delete the saved copy and go on with the key in this session. **Remove and delete** does both. If you type another key over a saved one, the saved one stays as it is. **Use it** brings it back, **Delete it** deletes it and ticking the box replaces it. If a deletion fails, the form says so. Look for *Modelshot* in the password settings of your system then. The file `kept-keys.json` in the data folder lists the names of the providers with a kept key and nothing else.

## Choose from the models of a provider

**Load models** beside **Model identifier** asks the provider for the models your key can use. Enter in the key field does the same. Nothing else sends that request. It never happens while you type or when a page opens. It carries your key and no question of a benchmark, and it does not count toward **Max requests**. The providers do not say whether listing is free of charge. A list proves that the provider accepted the key. It does not prove that the account has credit.

| Provider | Request | Shown besides the identifier |
| --- | --- | --- |
| Anthropic | `GET /v1/models` | Name, release day, input tokens, retirement |
| OpenAI | `GET /v1/models` | Release day, shutdown |
| Gemini | `GET /v1beta/models`, those that can generate content | Name, input tokens |
| OpenRouter | `GET /api/v1/models/user`, those with text output | Name, release day, input tokens, expiration |
| Ollama | `GET /api/tags` on this computer | |
| Local server | `GET /v1/models` on this computer | |

Type to narrow the list, or use the arrow keys and Enter. OpenAI lists models for images, sound and embeddings without saying which is which, so Modelshot goes by the name and puts them last instead of hiding them. An identifier is never chosen for you. You can always type one that is not in the list, and it is sent exactly as typed. The list stays in memory and is not part of a snapshot.

## Keys in the environment

Both programs can take a key from the environment of the process that runs Modelshot. In a terminal the environment comes first, then the key that you [saved](#remember-a-key-on-this-computer) in the window or with `modelshot key save PROVIDER`. `--key-from ask` asks for one that is only used once, and `--key-from stdin` reads it from another program. Every run says where its key came from. `modelshot key list` shows what is there, without a part of any key. Use a scoped key and a spending limit on the provider account where available. Never put a key into a prompt, model identifier, command, benchmark or configuration file. What you type in a command stays in the history of the shell. A key that begins like one of another provider is not used. A run whose questions or system prompt contain a configured key does not start. The program has no dotenv loader. Provider requests set an authorization header in memory. Modelshot never sends its provider keys to local endpoints. Never attach raw snapshots or detailed reports to public bug reports.

## Preview without sending

```sh
modelshot snapshot --provider openai --model MODEL_ID --preset quick --max-requests 3 --dry-run
modelshot snapshot --provider openrouter --model VENDOR/MODEL --max-requests 5 --stop-at 1.00 --dry-run
```

Replace the example IDs with identifiers supported by your provider. `--dry-run` requires no key, sends no requests and produces no snapshot. It shows a ceiling on inference requests, an estimate of the input tokens of the whole plan, and the sum of requested output limits. The estimate counts one token for each digit or sign, one for each six letters of a word and 0.6 for each byte outside ASCII. In runs of the built-in questions with models of Anthropic, Google and Mistral it was between 5% below and 13% above the reported number. It excludes provider wrappers and does not shrink with a smaller request limit. None of these quantities is a monetary estimate.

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

- `--max-requests N` limits inference attempts per run including retries. It does not count read-only metadata lookups, such as Ollama tags or the OpenRouter charge query, nor requests that the provider refused with HTTP 429. A lower cap can leave later categories and the fresh track unobserved, which biases comparisons.
- `--stop-at USD` works with OpenRouter only. It stops **after** a provider-reported amount reaches the threshold, or once a charge is missing or known to involve linked upstream billing. The final request may exceed the threshold. In a foreground schedule the threshold is cumulative for that session. An unknown charge stops a threshold-controlled session. This is an optional post-call control. The remaining threshold is stored for audit and excluded from model-configuration comparisons, calibration keys and trend grouping.
- `--budget USD` requests a guaranteed hard spending limit. No current adapter supports that guarantee, so the command rejects the operation before dispatch. For strict budgets use provider-enforced controls.
- `--retries` defaults to zero. Set 1–3 for transient transport failures, timeouts and HTTP 5xx responses. Backoff begins at 500 ms and doubles. A configured stop threshold disables retries. `--timeout-seconds` defaults to 90 and accepts 1–900. An answer that stalls halfway counts as a timeout. A retry can cause duplicate provider work and billing.
- After HTTP 429 the same question is sent again when the provider takes requests, whatever `--retries` says. The wait is the time in `Retry-After`, in `X-RateLimit-Reset` (OpenRouter) or in `retryDelay` (Gemini). Without one of them, or when the named time was too short, the waits are 5, 10, 20, 40 and then 60 seconds. A question waits five minutes in total at most. Refused requests are not stored in the snapshot, and the latency begins with the request that was answered.
- HTTP 429 ends the capture at once where no wait helps: a longer named time, a used-up quota or spending limit (OpenAI and Anthropic) or a limit per day (Gemini).
- After other failures, valid HTTP `Retry-After` delays in seconds or HTTP dates are respected before retrying or sending the next prompt. A wait longer than 30 seconds or the request timeout ends dispatch for this capture. A stop during any wait sends nothing more.
- HTTP 401 or 403, HTTP 400 with the reason `API_KEY_INVALID` from Google, a response containing a configured credential, or three consecutive failures of the same transport, timeout or HTTP error type halt dispatch. Retries count. An unanswered request is a separate outcome from a request that was never sent. Evidence is retained, and an all-failed network capture exits unsuccessfully in the CLI. A stopped or wholly failed capture halts its foreground schedule.
- Ollama gives a model a context of 4,096 tokens on most computers, and some models then lose the start of a longer question without a word. Modelshot sends `truncate: false` and `shift: false`, so that a question that does not fit is refused. Ollama 0.40.25 does so. A version that does not know these two settings still shortens the question.
- Modelshot asks Ollama for enough context as `num_ctx`. It estimates the tokens of each question, a tenth more to be safe, adds the output cap and 256, and rounds up to a multiple of 4,096. Up to 2,048 tokens it leaves the choice to the server. If Ollama refuses the question all the same, Modelshot asks again with twice the context, up to the most that the model takes. Nothing is generated before a refusal, so these tries do not count toward `--max-requests` or `--retries`. A question can also fit and leave too little room for its answer. Ollama then cuts the answer off below the output cap. Modelshot asks once more with the context that the question and the whole cap need, if the model takes more. The answer that was cut off is recorded only if a stop or the request limit prevents the second request. It counts toward `--max-requests`.
- Every later question of the run names the context that the model is loaded with, which `GET /api/ps` shows, because each change loads the model again. A context that the server could not load is not kept, and a server error with more context than before does not count toward the three failures. A long question for which the computer lacks memory then costs no other question. The value is not part of the recorded configuration. A compatible server has the context that it was started with.
- A question that does not fit is recorded as a provider error with `HTTP 400 context_length_exceeded`, for every provider whose reply says so. After the first answer of a run it does not count toward the three failures.
- A compatible local endpoint can report `stop`, `eos` or `eos_token` for normal completion. Missing or unfamiliar finish reasons with answer text leave the text available for inspection and the response ungraded. Reasoning tokens may exhaust the output cap. Check truncations and graded coverage before comparing scores.
- No built-in tool invocation is enabled. Output caps default to 4,096 tokens, range 1–32,768. A saved default or a recheck of an earlier snapshot keeps its own cap. `--temperature`, `--top-p`, `--reasoning-effort` and `--system-file` are optional. Temperature goes from 0 to 2, and to 1 with Anthropic. A specific model may reject a supported adapter setting. An HTTP error is preserved as an unavailable observation. Modelshot does not silently change settings to make it work.
- `--reasoning-effort none` asks for an answer without reasoning. OpenAI and compatible servers receive `reasoning_effort: "none"`, OpenRouter `reasoning: {"effort": "none"}`, Ollama `think: false` and Anthropic `thinking: {"type": "disabled"}`. Ollama and Anthropic take no other level here. Gemini takes none, because only some of its models can turn reasoning off and the others do not say that they went on. A model that always reasons can refuse the request, which is recorded as an HTTP error, or reason all the same. Compare the reported reasoning tokens.

## Identity and provenance

Each response keeps the requested model on the run, plus the returned identifier, explicit model revision if provided, serving provider, request ID, system fingerprint, finish status, latency and available usage counters. Gemini exposes `modelVersion`. Ollama's native adapter queries local tags before and after generation and records a matching SHA-256 manifest digest when both agree, with the `quantization_level` that the tag has. A compatible endpoint may only report a backend fingerprint. When a provider gives an alias and no revision, the exact revision stays unknown. An alias, backend fingerprint or manifest digest cannot prove which weights served a request. If the returned name or version differs between two runs that requested the same model, the comparison counts those responses and shows both names.

Reasoning tokens are read where the provider counts them apart, and are otherwise unknown:

| Provider | Field |
| --- | --- |
| OpenAI, OpenRouter, compatible | `usage.completion_tokens_details.reasoning_tokens`, which a local server can omit |
| Anthropic | `usage.output_tokens_details.thinking_tokens`. Version 0.3.0-alpha.1 did not read it |
| Gemini | `usageMetadata.thoughtsTokenCount`. If it is absent, zero is recorded only when the other counts add up to `totalTokenCount` |
| Ollama | None. The output count includes them |

Manual records distinguish consumer chat, coding agents, API calls, local runs and unknown settings. A person-entered label cannot authenticate the service. Missing metadata stays missing. The live cloud adapters use text-only requests. OpenRouter, Ollama and the server of llama.cpp were tested with real models. The direct connections to Anthropic, OpenAI and Google were tested with fixtures only. See [current validation](PROJECT_STATUS.md).
