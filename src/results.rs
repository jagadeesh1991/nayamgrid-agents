//! Results of the retrieval experiment, from `results/retrieval.json` in agent-patterns.

use std::collections::BTreeMap;

use serde::Deserialize;

#[derive(Deserialize)]
pub struct Results {
    pub corpus: Corpus,
    pub budget_chars: usize,
    pub systems: Vec<System>,
}

#[derive(Deserialize)]
pub struct Corpus {
    pub lines: usize,
}

#[derive(Deserialize)]
pub struct System {
    name: String,
    found: BTreeMap<Kind, Estimate>,
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "tests check the text against it")
    )]
    change: BTreeMap<Kind, Estimate>,
}

#[derive(Clone, Copy, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Meaning,
    Name,
    Usage,
}

impl Kind {
    pub const ALL: [Self; 3] = [Self::Meaning, Self::Name, Self::Usage];

    pub fn label(self) -> &'static str {
        match self {
            Self::Meaning => "By meaning",
            Self::Name => "By name",
            Self::Usage => "Who uses it?",
        }
    }
}

/// A share with its 95% interval.
#[derive(Clone, Copy, Deserialize)]
pub struct Estimate {
    pub mean: f64,
    pub low: f64,
    pub high: f64,
}

impl Results {
    pub fn parse(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    /// Panics if the results lack the system or kind, which stops the build of the site.
    pub fn found(&self, system: &str, kind: Kind) -> Estimate {
        self.system(system).found[&kind]
    }

    #[cfg(test)]
    pub fn change(&self, system: &str, kind: Kind) -> Estimate {
        self.system(system).change[&kind]
    }

    fn system(&self, name: &str) -> &System {
        let system = self.systems.iter().find(|system| system.name == name);
        system.unwrap_or_else(|| panic!("no result for {name}"))
    }

    /// Whether the system has the highest score, or the same after rounding.
    pub fn is_best(&self, system: &str, kind: Kind) -> bool {
        let rounded = |s: &System| (100.0 * s.found[&kind].mean).round();
        let best = self.systems.iter().map(rounded).fold(0.0, f64::max);
        rounded(self.system(system)) == best
    }
}
