//! Generates the site: `cargo run -- <out-dir> [--preview]`.
//!
//! `--preview` asks search engines not to index the result. `cargo run -- --section` prints the section with the same
//! projects for nayamgrid.com.

mod pages;
mod plan;
mod replay;
mod results;
mod showcase;

use std::{error::Error, fs, path::Path, process::ExitCode};

use plan::Plan;
use replay::Replay;
use results::Results;

const STATIC_FILES: &[(&str, &[u8])] = &[
    ("site.css", include_bytes!("../static/site.css")),
    ("showcase.css", include_bytes!("../static/showcase.css")),
    ("replay.js", include_bytes!("../static/replay.js")),
    ("demo.js", include_bytes!("../static/demo.js")),
    ("demo.wasm", include_bytes!("../static/demo.wasm")),
    ("rewrite.wasm", include_bytes!("../static/rewrite.wasm")),
    ("favicon.svg", include_bytes!("../static/favicon.svg")),
    ("_headers", include_bytes!("../static/_headers")),
    (
        "fonts/outfit.woff2",
        include_bytes!("../static/fonts/outfit.woff2"),
    ),
    (
        "fonts/outfit-LICENSE.txt",
        include_bytes!("../static/fonts/outfit-LICENSE.txt"),
    ),
    (
        "fonts/inter.woff2",
        include_bytes!("../static/fonts/inter.woff2"),
    ),
    (
        "fonts/inter-LICENSE.txt",
        include_bytes!("../static/fonts/inter-LICENSE.txt"),
    ),
    (
        "fonts/instrument-serif-italic.woff2",
        include_bytes!("../static/fonts/instrument-serif-italic.woff2"),
    ),
    (
        "fonts/instrument-serif-LICENSE.txt",
        include_bytes!("../static/fonts/instrument-serif-LICENSE.txt"),
    ),
];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (out, preview) = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["--section"] => {
            let results = include_str!("../content/results/retrieval.json");
            let results = Results::parse(results).expect("the tests read this file too");
            println!("{}", showcase::section(&results));
            return ExitCode::SUCCESS;
        }
        [out] => (out, false),
        [out, "--preview"] => (out, true),
        _ => {
            eprintln!("usage: agents-site <out-dir> [--preview] | --section");
            return ExitCode::from(2);
        }
    };
    match build(Path::new(out), preview) {
        Ok(files) => {
            eprintln!("{files} files in {out}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

/// A path in the site and its content.
type File = (&'static str, Vec<u8>);

/// Everything the site consists of.
fn render(preview: bool) -> Result<Vec<File>, Box<dyn Error>> {
    let plan = Plan::parse(include_str!("../content/plan.toml"))?;
    let agent_loop = Replay::parse(include_str!("../content/replays/agent-loop.json"))?;
    let retrieval = Results::parse(include_str!("../content/results/retrieval.json"))?;
    let page = |html: maud::Html| html.into_string().into_bytes();

    let mut files = vec![
        ("index.html", page(pages::home(&plan, &retrieval, preview))),
        (
            "agent-loop.html",
            page(pages::agent_loop(&agent_loop, &retrieval, preview)),
        ),
        (
            "finding-code.html",
            page(pages::finding_code(&retrieval, preview)),
        ),
        ("evals.html", page(pages::evals(&retrieval, preview))),
        (
            "mcp-server.html",
            page(pages::mcp_server(&retrieval, preview)),
        ),
        ("gateway.html", page(pages::gateway(&retrieval, preview))),
        (
            "semantic-cache.html",
            page(pages::semantic_cache(&retrieval, preview)),
        ),
        (
            "guardrails.html",
            page(pages::guardrails(&retrieval, preview)),
        ),
        (
            "old-to-rust.html",
            page(pages::old_to_rust(&retrieval, preview)),
        ),
        (
            "invoice-agent.html",
            page(pages::invoice_agent(&retrieval, preview)),
        ),
        (
            "attack-range.html",
            page(pages::attack_range(&retrieval, preview)),
        ),
        ("tracing.html", page(pages::tracing(&retrieval, preview))),
        ("404.html", page(pages::not_found())),
    ];
    files.extend(
        STATIC_FILES
            .iter()
            .map(|(path, data)| (*path, data.to_vec())),
    );
    Ok(files)
}

fn build(out: &Path, preview: bool) -> Result<usize, Box<dyn Error>> {
    let files = render(preview)?;
    fs::create_dir_all(out.join("fonts"))?;
    for (path, data) in &files {
        fs::write(out.join(path), data)?;
    }
    Ok(files.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(files: &[File], path: &str) -> String {
        let (_, data) = files.iter().find(|(p, _)| *p == path).expect(path);
        String::from_utf8(data.clone()).unwrap()
    }

    /// The values of `name="…"` in `html`.
    fn attributes<'a>(html: &'a str, name: &str) -> Vec<&'a str> {
        let start = format!(" {name}=\"");
        html.split(&start)
            .skip(1)
            .map(|rest| rest.split('"').next().unwrap())
            .collect()
    }

    #[test]
    fn local_links_and_files_exist() {
        let files = render(false).unwrap();
        for (page, _) in files.iter().filter(|(p, _)| p.ends_with(".html")) {
            let html = text(&files, page);
            let mut links = attributes(&html, "href");
            links.extend(attributes(&html, "src"));
            for link in links.into_iter().filter(|l| !l.starts_with("https://")) {
                let (path, anchor) = link.split_once('#').unwrap_or((link, ""));
                let path = match path.trim_start_matches('/') {
                    "" if anchor.is_empty() => "index.html",
                    "" => page,
                    path => path,
                };
                assert!(files.iter().any(|(p, _)| *p == path), "{page}: {link}");
                if !anchor.is_empty() {
                    let ids = text(&files, path);
                    assert!(attributes(&ids, "id").contains(&anchor), "{page}: {link}");
                }
            }
        }
    }

    #[test]
    fn a_done_module_has_a_page_and_no_other_does() {
        let plan = Plan::parse(include_str!("../content/plan.toml")).unwrap();
        for module in plan.areas.iter().flat_map(|area| &area.modules) {
            let is_done = module.status == plan::Status::Done;
            assert_eq!(module.page.is_some(), is_done, "{}", module.id);
        }
    }

    #[test]
    fn only_previews_are_hidden_from_search() {
        for preview in [true, false] {
            let html = text(&render(preview).unwrap(), "index.html");
            assert_eq!(html.contains("noindex"), preview);
        }
    }

    #[test]
    fn scripted_replays_are_marked() {
        let html = text(&render(false).unwrap(), "agent-loop.html");
        assert!(html.contains(pages::SCRIPTED_NOTE));
    }

    #[test]
    fn pages_have_no_inline_code() {
        // The content security policy blocks it.
        let files = render(false).unwrap();
        for (page, _) in files.iter().filter(|(p, _)| p.ends_with(".html")) {
            let html = text(&files, page);
            assert!(
                !html.contains(" style=") && !html.contains("<style"),
                "{page}"
            );
            assert!(
                !html.contains("<script>") && !html.contains(" onclick="),
                "{page}"
            );
        }
    }
}
