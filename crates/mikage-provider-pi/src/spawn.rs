use super::*;

pub(crate) struct Spawn<'a> {
  pub(crate) args: Vec<String>,
  pub(crate) cwd: &'a Path,
  pub(crate) env: BTreeMap<String, String>,
  pub(crate) harness: &'a Harness,
  pub(crate) spawner: &'a Spawner,
  pub(crate) stderr: Stderr,
}
