# nayamgrid-agents

- The generator is Rust. HTML is written with `maud`, styles are plain CSS, and browser scripts stay small.
- The plan is `docs/PLAN.md` in the `rust-agent-harness` repository. `content/plan.toml` mirrors its modules.
- Before committing: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
- After a visual change, look at each changed page at 1360 and 390 pixels wide.
- Never state a result that was not measured. Scripted replays must be marked as such.
- Production needs the owner's explicit yes. Preview first.
