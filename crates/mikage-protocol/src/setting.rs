use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "key")]
pub enum Setting {
  Config {
    harness: HarnessName,
    option: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    value: Option<String>,
  },
  Harness {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    value: Option<HarnessName>,
  },
  Reprobe {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    minutes: Option<NonZeroU32>,
  },
}
