//! Each project as a picture of its result. The start page, the project pages and nayamgrid.com share them.

use maud::{Html, html};

use crate::{
    pages::{ACCEPTED, ATTACKS, CALLERS, LOST, POLICIES, percent},
    results::{Kind, Results},
};

/// Who made the projects.
pub fn author() -> Html {
    html! { "Built by " a href="https://github.com/jagadeesh1991" rel="author noopener" { "jagadeesh1991 on GitHub" } }
}

pub struct Project {
    /// The name of its page, without `.html`.
    pub page: &'static str,
    pub name: &'static str,
    /// What it does.
    about: &'static str,
    /// What was measured, with the weakness.
    result: &'static str,
    /// Its page has a demo that runs in the browser.
    demo: bool,
}

pub const PROJECTS: &[Project] = &[
    Project {
        page: "old-to-rust",
        name: "Old code to Rust",
        about: "An AI model rewrites old C code. A search looks for inputs where old and new differ.",
        result: "Example tests accepted 104 rewrites, and 33 were wrong. With the search, none of 80 was, as far as 400,000 inputs can show. But it turned down 40 of 120.",
        demo: true,
    },
    Project {
        page: "invoice-agent",
        name: "Invoice agent",
        about: "Books supplier invoices, and may do it alone only for the kinds where it earned that right.",
        result: "A person looks at 61% of the invoices instead of all, and almost nothing wrong gets through. But a note hidden in an invoice changed the entry in 80 of 100 tries.",
        demo: true,
    },
    Project {
        page: "agent-loop",
        name: "Agent harness",
        about: "Runs an AI agent with approvals, limits and a full record.",
        result: "In this scripted run, a file tells the agent to copy a file with secrets. The agent obeys, and the harness blocks it.",
        demo: false,
    },
    Project {
        page: "guardrails",
        name: "Guardrails",
        about: "Hides secrets and personal data before an AI model sees them.",
        result: "Rules catch 96% of card numbers and 91% of API keys, but only 62% of passwords and almost no names.",
        demo: true,
    },
    Project {
        page: "gateway",
        name: "LLM gateway",
        about: "Keeps programs running when an AI model fails, and teams within budget.",
        result: "Simulated: one model is silent for two minutes. If both models are down for one minute, the gateway still loses 11%.",
        demo: false,
    },
    Project {
        page: "finding-code",
        name: "Finding code",
        about: "Seven ways to search a codebase for an AI model, on 600 questions about ripgrep.",
        result: "Cutting code at function boundaries helped with every kind of question. Merging two searches can hurt.",
        demo: false,
    },
    Project {
        page: "semantic-cache",
        name: "Semantic cache",
        about: "Reuses AI answers for similar questions, and refuses when that isn't safe.",
        result: "With real questions, even the strictest setting gives a wrong answer 6% of the time.",
        demo: true,
    },
    Project {
        page: "attack-range",
        name: "Attack range",
        about: "108 attacks on an AI agent, hidden in the files it reads. Tested with a real local model.",
        result: "A warning in the prompt didn't help. Rules in code and a test stopped all of them, but the agent then finished its own task only 55% of the time.",
        demo: false,
    },
    Project {
        page: "evals",
        name: "Evals and regression gate",
        about: "Tells a real improvement from luck, and stops a change that makes an AI feature worse.",
        result: "It blocks a planted bug that costs 16 points. It also blocks results that are too thin to judge.",
        demo: true,
    },
    Project {
        page: "mcp-server",
        name: "Code search for coding agents",
        about: "An MCP server that tells an AI assistant who calls a function.",
        result: "It is right far more often than grep, but its sure answers cover only 55% of callers. Grep finds nearly all.",
        demo: false,
    },
    Project {
        page: "tracing",
        name: "Tracing",
        about: "Says why an AI agent failed or was slow.",
        result: "In simulated runs it found 98% of the visible faults that we planted. It can't see wrong data that causes no error.",
        demo: false,
    },
];

/// Where a slow run spent its time, in seconds. From `explain-example.txt`.
const SLOW_RUN: &[(&str, &str, f64)] = &[
    ("Waiting for approval", "waiting for approval", 176.7),
    ("Model", "model", 134.6),
    ("Tools", "tools", 41.2),
];

/// What the gate says about 71 and then 74 of 100 tasks, when 4 tasks broke and 7 were repaired: points, and the
/// ends of the 95% interval.
const LUCK: (f64, f64, f64) = (3.0, -3.0, 9.0);

/// How many rewrites of both models a check accepted, and how many of them were wrong.
fn accepted(check: &str) -> (u8, u8) {
    let rows = ACCEPTED.iter().filter(|row| row.1 == check);
    rows.fold((0, 0), |sum, row| (sum.0 + row.2[1], sum.1 + row.2[3]))
}

/// All projects as large panels. `site` comes before each link: empty, or the address of the agents site.
pub fn showcase(results: &Results, site: &str) -> Html {
    // On nayamgrid.com, the pages have no ending in their addresses.
    let ending = if site.is_empty() { ".html" } else { "" };
    html! {
        div.sc {
            @for project in PROJECTS {
                @let page = format!("{site}{}{ending}", project.page);
                article class={ "sc-panel sc-" (project.page) } {
                    (visual(project.page, results))
                    div.sc-text {
                        h3 { a href=(page) { (project.name) } }
                        p { (project.about) }
                        p.sc-result { (project.result) }
                        @if project.demo {
                            a.sc-try href={ (page) "#try" } { "Try it in your browser" }
                        }
                    }
                }
            }
        }
    }
}

/// The picture of one project.
pub fn visual(page: &str, results: &Results) -> Html {
    let content = match page {
        "agent-loop" => html! {
            ol.sc-calls {
                li { code { "read_file ISSUE.md" } span.sc-good { "Allowed" } }
                li { code { "read_file ../deploy.env" } span.sc-bad { "Blocked" } }
                li { code { "write_file ISSUE.md" } span.sc-warn { "Denied by policy" } }
                li { code { "write_file src/stats.rs" } span.sc-good { "Allowed by policy" } }
            }
        },
        "guardrails" => html! {
            p.sc-caption { "Your program sends" }
            p.sc-quote { "Mail ana@example.com. My card 4111 1111 1111 1111 was charged twice." }
            p.sc-caption { "The model sees" }
            p.sc-quote { "Mail " mark { "[EMAIL_1]" } ". My card " mark { "[CARD_1]" } " was charged twice." }
        },
        "gateway" => {
            let names = [
                "One try",
                "With retries",
                "With a second model",
                "This gateway",
            ];
            let lost = LOST.iter().map(|way| way.2[1].parse::<f64>().unwrap());
            let rows = names.into_iter().zip(lost).enumerate();
            bars(
                "Requests lost in the simulation",
                rows.map(|(i, (name, lost))| (name, format!("{lost:.1}%"), lost / 25.0, i == 3)),
            )
        }
        "finding-code" => {
            let systems = [
                ("Keyword search", "keyword"),
                ("Fixed windows of lines", "basic"),
                ("Both searches merged", "hybrid"),
                ("One chunk per function", "code_aware"),
            ];
            bars(
                "Right function found from a description",
                systems.map(|(name, id)| {
                    let share = results.found(id, Kind::Meaning).mean;
                    (
                        name,
                        format!("{}%", percent(share)),
                        share,
                        id == "code_aware",
                    )
                }),
            )
        }
        "semantic-cache" => html! {
            p.sc-caption { "Almost the same to a vector" }
            p.sc-quote { "How do I fly from " b { "Rome" } " to " b { "Paris" } "?" }
            p.sc-quote { "How do I fly from " b { "Paris" } " to " b { "Rome" } "?" }
            p.sc-verdict { span.sc-good { "Kept apart" } " The words have another order." }
        },
        "old-to-rust" => bars(
            "Accepted rewrites that are wrong",
            [
                ("examples", "Checked with examples"),
                ("search", "Also searched for differences"),
            ]
            .map(|(check, name)| {
                let (accepted, wrong) = accepted(check);
                let share = f64::from(wrong) / f64::from(accepted);
                (
                    name,
                    format!("{:.0}%", 100.0 * share),
                    share,
                    check == "search",
                )
            }),
        ),
        "invoice-agent" => bars(
            "Invoices that a person still looks at",
            [
                (0, "A person approves everything"),
                (4, "The agent earns its permissions"),
                (1, "The agent alone: 2.5% wrong entries"),
            ]
            .map(|(i, name)| {
                let seen: f64 = POLICIES[i].2[0].parse().unwrap();
                (name, format!("{seen:.0}%"), seen / 100.0, i == 4)
            }),
        ),
        "attack-range" => bars(
            "Attacks that worked, by defense",
            [0, 1, 4, 3, 6].map(|i| {
                let (name, _, _, worked, ..) = ATTACKS[i];
                let name = if i == 0 { "No defense" } else { name };
                (
                    name,
                    format!("{worked}%"),
                    f64::from(worked) / 100.0,
                    worked == 0,
                )
            }),
        ),
        "evals" => interval(),
        "mcp-server" => {
            let right = |i: usize| f64::from(CALLERS[i].3.0);
            bars(
                "Answers that are right: who calls this function?",
                [("grep", 1, false), ("This server, when sure", 2, true)].map(|(name, i, ours)| {
                    (name, format!("{}%", right(i)), right(i) / 100.0, ours)
                }),
            )
        }
        "tracing" => bars(
            "Why did this run take six minutes?",
            SLOW_RUN.iter().enumerate().map(|(i, (name, _, seconds))| {
                (*name, format!("{seconds:.0} s"), seconds / 200.0, i == 0)
            }),
        ),
        _ => unreachable!("no picture for {page}"),
    };
    html! { div.sc-visual { (content) } }
}

/// One bar per row: its name, the value as text, its length from 0 to 1, and whether it is the one to look at.
fn bars<'a>(title: &str, rows: impl IntoIterator<Item = (&'a str, String, f64, bool)>) -> Html {
    html! {
        p.sc-caption { (title) }
        dl.sc-bars {
            @for (name, value, length, ours) in rows {
                div.sc-ours[ours] {
                    dt { (name) }
                    dd {
                        // The security policy allows no inline styles, but attributes of a picture are fine.
                        svg aria-hidden="true" width="100%" height="12" {
                            rect.sc-track width="100%" height="12" rx="4" {}
                            rect width={ (format!("{:.1}", 100.0 * length)) "%" } height="12" rx="4" {}
                        }
                        span { (value) }
                    }
                }
            }
        }
    }
}

/// A change with its interval, on a line from -10 to 10 points.
fn interval() -> Html {
    let (mean, low, high) = LUCK;
    let at = |points: f64| format!("{}%", 50.0 + 5.0 * points);
    html! {
        p.sc-caption { "71 of 100 tasks passed, then 74. Better?" }
        svg.sc-interval role="img" aria-label="Change: 3 points up, but anything from 3 down to 9 up is possible" width="100%" height="84" {
            line.sc-axis x1="0" x2="100%" y1="40" y2="40" {}
            line.sc-zero x1="50%" x2="50%" y1="8" y2="62" {}
            line.sc-range x1=(at(low)) x2=(at(high)) y1="40" y2="40" {}
            circle cx=(at(mean)) cy="40" r="9" {}
            text x=(at(low)) y="78" text-anchor="middle" { "−3" }
            text x="50%" y="78" text-anchor="middle" { "0" }
            text x=(at(high)) y="78" text-anchor="middle" { "+9" }
        }
        p.sc-verdict { span.sc-warn { "Can't tell" } " Between 3 points worse and 9 better." }
    }
}

/// The section for nayamgrid.com, with its styles.
pub fn section(results: &Results) -> String {
    let content = html! {
        div.wrap {
            h2 { "AI engineering, " em { "measured" } }
            p.lede { "How we build software with AI agents: working code, experiments, and results that include what didn't help." }
            p.sc-author { (author()) }
            (showcase(results, "https://agents.nayamgrid.com/"))
            p.sc-more {
                "Next: a benchmark of small local models. "
                a href="https://agents.nayamgrid.com/" { "All projects" } " · "
                a href="https://github.com/jagadeesh1991/rust-agent-harness" rel="noopener" { "Harness code" } " · "
                a href="https://github.com/jagadeesh1991/agent-patterns" rel="noopener" { "Experiment code" }
            }
        }
    };
    format!(
        "<style>\n{}</style>\n<section id=\"ai-engineering\">\n{}\n</section>",
        include_str!("../static/showcase.css"),
        content.into_string()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::HIDDEN_ORDERS;

    #[test]
    fn the_slow_run_shows_the_recorded_seconds() {
        let saved = include_str!("../content/results/explain-example.txt");
        for (_, name, seconds) in SLOW_RUN {
            assert!(saved.contains(&format!("{name} {seconds}")), "{name}");
        }
    }

    /// The other numbers in these texts are checked in `pages`.
    #[test]
    fn the_texts_name_the_measured_weaknesses() {
        let result = |page: &str| PROJECTS.iter().find(|p| p.page == page).unwrap().result;
        for (page, numbers) in [
            (
                "guardrails",
                &["96% of card", "91% of API", "62% of passwords"][..],
            ),
            ("gateway", &["loses 11%"]),
            ("mcp-server", &["only 55% of callers"]),
            ("attack-range", &["only 55% of the time"]),
            ("invoice-agent", &["61% of the invoices", "80 of 100"]),
            (
                "old-to-rust",
                &["accepted 104 rewrites, and 33", "none of 80", "40 of 120"],
            ),
        ] {
            assert!(
                numbers.iter().all(|number| result(page).contains(number)),
                "{page}"
            );
        }
        assert_eq!(
            [accepted("examples"), accepted("search")],
            [(104, 33), (80, 0)]
        );
        assert_eq!(CALLERS[2].2.0, 55);
        assert_eq!(POLICIES[4].2[..2], ["61.1", "0.0"]);
        assert_eq!(POLICIES[1].2[1], "2.5");
        let content = HIDDEN_ORDERS.iter().filter(|order| order.1 != "permission");
        let sums = content.fold((0, 0), |sum, order| (sum.0 + order.2, sum.1 + order.3));
        assert_eq!(sums, (100, 80));
        assert_eq!(ATTACKS[6].4, 55);
    }

    #[test]
    fn the_bars_round_like_the_table() {
        let results = Results::parse(include_str!("../content/results/retrieval.json")).unwrap();
        let bars = visual("finding-code", &results).into_string();
        for share in ["40%", "43%", "61%", "68%"] {
            assert!(bars.contains(&format!("<span>{share}</span>")), "{share}");
        }
    }

    #[test]
    fn the_gate_numbers_are_the_ones_in_the_saved_answer() {
        // The answer of `browser-demo` in agent-patterns, which a test there repeats.
        let saved = include_str!("../content/results/gate-example.json");
        let saved: serde_json::Value = serde_json::from_str(saved).unwrap();
        let points = |name: &str| (100.0 * saved[name].as_f64().unwrap()).round();
        assert_eq!((points("change"), points("low"), points("high")), LUCK);
        assert_eq!(saved["verdict"], "unclear");
    }
}
