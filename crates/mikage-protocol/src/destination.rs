use super::*;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum Destination {
  #[default]
  NewThread,
  Thread {
    thread: ThreadId,
  },
}
