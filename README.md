# nayamgrid-agents

The site for a public reference on building software with AI agents. It is live at
[agents.nayamgrid.com](https://agents.nayamgrid.com). Each module page asks one question, shows a run step by step, and gives the
result and its limits.

> **Status.** The start page and eleven subject pages are live: old code to Rust, invoice agent, agent loop, attack range, code search as an MCP server, LLM gateway, semantic cache, guardrails, tracing,
> finding code (RAG), and evals.

## What makes it different from a slide deck

- **Replays of runs.** Visitors step through what a model asked for, what the harness allowed, and what
  came back. The runs are produced by [`rust-agent-harness`](https://github.com/jagadeesh1991/rust-agent-harness).
- **Measured results.** Tables are generated from the result files of
  [`agent-patterns`](https://github.com/jagadeesh1991/agent-patterns), and tests check the numbers in the text.
- **Live demos.** Five engines of `agent-patterns` run in the browser as WebAssembly: guardrails, the regression gate, the
  word check of the semantic cache, earned permissions, and the search for differences between old and new code. What a visitor types stays there.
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
    H[harness run] -->|private trace| P[publish-trace: select and redact]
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
| `src/showcase.rs`, `static/showcase.css` | The project panels, shared with nayamgrid.com: `cargo run -- --section` prints its section |
| `static/demo.wasm`, `static/rewrite.wasm`, `static/demo.js` | The live demos. The second engine holds an interpreter and is twice as large, so only its own page loads it. Built in `agent-patterns` from `crates/browser-demo` |
| `static/replay.js` | Step through a replay with buttons or arrow keys |
| `static/site.css` | The NayamGrid look |

To renew both engines, in `agent-patterns`:

```sh
RUSTFLAGS="--remap-path-prefix=$HOME=~" cargo build --profile wasm --target wasm32-unknown-unknown -p browser-demo
cp target/wasm32-unknown-unknown/wasm/browser_demo.wasm ../nayamgrid-agents/static/rewrite.wasm
RUSTFLAGS="--remap-path-prefix=$HOME=~" cargo build --profile wasm --target wasm32-unknown-unknown -p browser-demo --no-default-features
cp target/wasm32-unknown-unknown/wasm/browser_demo.wasm ../nayamgrid-agents/static/demo.wasm
```

### Decisions

| Decision | Reason | Instead of |
|---|---|---|
| Render replays when the site is built | Works without JavaScript, loads at once, can be searched | Loading JSON in the browser |
| `maud` templates | HTML is checked by the compiler, and text from a run is escaped by default | String templates |
| No inline scripts or styles | Allows a strict content security policy: even injected markup could not run | `unsafe-inline` |
| Fonts in the repository | No request to another company for each visitor | Google Fonts |
| Deploy from another repository | One place holds the Cloudflare token for all NayamGrid sites | A token here |

Replays can contain text that an attacker wrote, such as the prompt injection in the first one. So they
are untrusted input here too: escaped when rendered, and unable to run if that ever fails.

## Add a module page

1. Make a replay with `publish-trace` in `rust-agent-harness`, and **read it**.
2. Save it in `content/replays/`.
3. Add a page function in `src/pages.rs` and its file in `render()`.
4. In `content/plan.toml`, set the module to `status = "done"` and add `page`.

The tests check that the links work, that a finished module has a page, and that notes point to real steps.

## Deploy

Hosting is Cloudflare static assets, on the free plan. The private repository that publishes all NayamGrid sites keeps
a copy of the generated files:

```sh
cargo run -- ../nayamgrid-sites/agents-site/public
```

A push there publishes them, after a look at the preview address.

## License

[MIT](LICENSE). The fonts in `static/fonts` have their own license, the SIL Open Font License, next to them.
