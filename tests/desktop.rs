use super::*;

#[must_use]
pub(crate) struct Desktop {
  process: Process,
  tree: PathBuf,
}

impl Desktop {
  #[track_caller]
  pub(crate) fn finish(mut self) -> Tree {
    let (code, _, stderr) = self.process.end();

    assert_eq!(
      (
        code,
        stderr
          .lines()
          .filter(|line| !line.starts_with("rune: "))
          .collect::<Vec<&str>>(),
      ),
      (Some(0), Vec::new()),
    );

    Tree::new(
      serde_json::from_str(&fs::read_to_string(self.tree).unwrap()).unwrap(),
    )
  }

  #[track_caller]
  pub(crate) fn mark(self, name: &str) -> Self {
    Self {
      process: self.process.line(&format!("rune-mark {name} ")),
      ..self
    }
  }

  pub(crate) fn new(process: Process, tree: PathBuf) -> Self {
    Self { process, tree }
  }
}
