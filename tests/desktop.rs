use super::*;

#[must_use]
pub(crate) struct Desktop {
  process: Process,
  tree: PathBuf,
}

impl Desktop {
  #[track_caller]
  pub(crate) fn finish(self) -> Tree {
    let (_, stderr) = self.process.output();

    assert_eq!(
      stderr
        .lines()
        .filter(|line| !line.starts_with("rune: "))
        .collect::<Vec<&str>>(),
      Vec::<&str>::new(),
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
