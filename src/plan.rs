//! The coverage map, from `content/plan.toml`.

use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    #[serde(rename = "area")]
    pub areas: Vec<Area>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Area {
    pub name: String,
    pub about: String,
    pub modules: Vec<Module>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Module {
    pub id: String,
    pub name: String,
    pub question: String,
    pub status: Status,
    pub page: Option<String>,
}

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Done,
    Next,
    Planned,
    Optional,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Self::Done => "Done",
            Self::Next => "Next",
            Self::Planned => "Planned",
            Self::Optional => "Optional",
        }
    }
}

impl Plan {
    pub fn parse(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    pub fn count(&self, status: Status) -> usize {
        let modules = self.areas.iter().flat_map(|area| &area.modules);
        modules.filter(|module| module.status == status).count()
    }

    pub fn total(&self) -> usize {
        self.areas.iter().map(|area| area.modules.len()).sum()
    }
}
