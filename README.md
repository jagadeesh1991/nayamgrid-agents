# agents-site

The site for a public reference on building software with AI agents. It is meant for
`agents.nayamgrid.com`. Each module page asks one question, shows a run step by step, and gives the
result and its limits.

> **Status.** The start page and three subject pages work: agent loop, finding code (RAG), and evals. Not
> deployed yet.

## What makes it different from a slide deck

- **Replays of runs.** Visitors step through what a model asked for, what the harness allowed, and what
  came back. The runs are produced by [`ai-harness`](https://github.com/jagadeesh1991/ai-harness).
- **Measured results.** Tables are generated from the result files of
  [`agent-patterns`](https://github.com/jagadeesh1991/agent-patterns), and tests check the numbers in the text.
- **It says what is real.** If a person wrote the model's replies, the page shows that above the replay. A
  test fails if the notice is missing.
- **Nothing to attack or pay for.** The result is static files. No server code, no API key, no model calls.

## Run it

```sh
cargo run -- dist
python3 -m http.server -d dist    # or any other static file server
```

`cargo run -- dist --preview` does the same, but asks search engines not to index the pages.

## How it works

```mermaid
flowchart LR
    H[ai-harness run] -->|private trace| P[publish-trace: select and redact]
    P -->|person reads it| R[content/replays/*.json]
    M[content/plan.toml] --> G[Rust generator]
    R --> G
    S[static/] --> G
    G --> D[dist/] --> C[Cloudflare static assets]
```

| Path | Content |
|---|---|
| `src/main.rs` | Builds all files; checks links, notices and the content security policy in tests |
| `src/pages.rs` | The pages and their text |
| `src/replay.rs` | Reads a replay and renders its steps |
| `src/results.rs`, `content/results/` | Measured results, copied from `agent-patterns` |
| `src/plan.rs`, `content/plan.toml` | The coverage map |
| `static/replay.js` | Step through a replay with buttons or arrow keys |
| `static/site.css` | The NayamGrid look |

### Decisions

| Decision | Reason | Instead of |
|---|---|---|
| Render replays when the site is built | Works without JavaScript, loads at once, can be searched | Loading JSON in the browser |
| `maud` templates | HTML is checked by the compiler, and text from a run is escaped by default | String templates |
| No inline scripts or styles | Allows a strict content security policy: even injected markup could not run | `unsafe-inline` |
| Fonts in the repository | No request to another company for each visitor | Google Fonts |
| Deploy by hand | Nothing goes live by accident | Deploy on every push |

Replays can contain text that an attacker wrote, such as the prompt injection in the first one. So they
are untrusted input here too: escaped when rendered, and unable to run if that ever fails.

## Add a module page

1. Make a replay with `publish-trace` in `ai-harness`, and **read it**.
2. Save it in `content/replays/`.
3. Add a page function in `src/pages.rs` and its file in `render()`.
4. In `content/plan.toml`, set the module to `status = "done"` and add `page`.

The tests check that the links work, that a finished module has a page, and that notes point to real steps.

## Deploy

Hosting is Cloudflare static assets, on the free plan. One-time setup:

1. In Cloudflare, create an API token from the **Edit Cloudflare Workers** template, limited to this
   account and to the `nayamgrid.com` zone.
2. In this repository's settings, under **Secrets and variables > Actions**, add `CLOUDFLARE_API_TOKEN`
   and `CLOUDFLARE_ACCOUNT_ID`.

Then open **Actions > Deploy > Run workflow**. Choose `preview` for `agents-dev.nayamgrid.com`, look at it,
and run it again with `production`. The first run creates the address. To undo a release, run the workflow
from an earlier version, or choose the earlier version in Cloudflare.

## Link from the NayamGrid home page

[`docs/home-section.html`](docs/home-section.html) is a section for `nayamgrid.com` in its own style. Add it to the home page's
repository only when this site is live.

## License

[MIT](LICENSE). The fonts in `static/fonts` have their own license, the SIL Open Font License, next to them.
