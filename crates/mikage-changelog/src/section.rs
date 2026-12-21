use super::*;

pub(crate) struct Section {
  date: String,
  entries: BTreeMap<Kind, Vec<Entry>>,
  version: String,
}

impl Section {
  pub(crate) fn new(
    date: String,
    entries: impl Iterator<Item = Entry>,
    version: String,
  ) -> Self {
    let mut groups = BTreeMap::<Kind, Vec<Entry>>::new();

    for entry in entries {
      groups.entry(entry.kind()).or_default().push(entry);
    }

    Self {
      date,
      entries: groups,
      version,
    }
  }
}

impl Display for Section {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    writeln!(
      f,
      "## [{}](https://github.com/{REPOSITORY}/releases/tag/{}) - {}",
      self.version, self.version, self.date,
    )?;

    for (kind, entries) in &self.entries {
      write!(f, "\n### {kind}\n\n")?;

      for entry in entries {
        writeln!(f, "{entry}")?;
      }
    }

    Ok(())
  }
}
