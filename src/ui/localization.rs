use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Language {
    #[default]
    English,
    Italian,
}
impl Language {
    pub fn tr(self, en: &'static str, it: &'static str) -> &'static str {
        match self {
            Self::English => en,
            Self::Italian => it,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Italian => "Italiano",
        }
    }
}
