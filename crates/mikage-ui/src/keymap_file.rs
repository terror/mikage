use super::*;

#[derive(Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(transparent)]
pub(crate) struct KeymapFile(pub(crate) BTreeMap<String, Option<String>>);

impl ConfigFile for KeymapFile {
  const FILE: &'static str = "keybindings.json";

  const NAME: &'static str = "keybindings";
}
