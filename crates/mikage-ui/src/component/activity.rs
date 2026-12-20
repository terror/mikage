use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Activity {
  pub(crate) fetches: usize,
  pub(crate) others: usize,
  pub(crate) reads: usize,
  pub(crate) runs: usize,
  pub(crate) searches: usize,
}

impl Activity {
  pub(crate) fn add(&mut self, kind: WorkKind) {
    match kind {
      WorkKind::Edit | WorkKind::Other => self.others += 1,
      WorkKind::Fetch => self.fetches += 1,
      WorkKind::Read => self.reads += 1,
      WorkKind::Run => self.runs += 1,
      WorkKind::Search => self.searches += 1,
    }
  }

  fn count(n: usize, one: &str, many: &str) -> Option<String> {
    (n > 0).then(|| Count::new(n, one, many).to_string())
  }

  pub(crate) fn icon(self) -> &'static Icon {
    if self.runs > 0 {
      &glyph::TERMINAL
    } else if self.reads > 0 {
      &glyph::EYE
    } else if self.searches > 0 {
      &glyph::SEARCH
    } else if self.fetches > 0 {
      &glyph::GLOBE
    } else {
      &glyph::WRENCH
    }
  }

  pub(crate) fn label(self) -> String {
    let tools = Self::count(self.others, "tool", "tools");

    if self.runs > 0 {
      let rest = [
        Self::count(self.reads, "read", "reads"),
        Self::count(self.searches, "search", "searches"),
        Self::count(self.fetches, "fetch", "fetches"),
        tools,
      ]
      .into_iter()
      .flatten()
      .collect::<Vec<String>>();

      let ran = format!(
        "Ran {}",
        Self::count(self.runs, "command", "commands").unwrap_or_default()
      );

      if rest.is_empty() {
        return ran;
      }

      return format!("{ran} · {}", rest.join(", "));
    }

    let explored = [
      Self::count(self.reads, "file", "files"),
      Self::count(self.searches, "search", "searches"),
      Self::count(self.fetches, "page", "pages"),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<String>>();

    match (explored.is_empty(), tools) {
      (true, Some(tools)) => format!("Used {tools}"),
      (true, None) => String::new(),
      (false, Some(tools)) => {
        format!("Explored {} · {tools}", explored.join(", "))
      }
      (false, None) => format!("Explored {}", explored.join(", ")),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn label() {
    #[track_caller]
    fn case(kinds: &[WorkKind], expected: &str) {
      let mut activity = Activity::default();

      for kind in kinds {
        activity.add(*kind);
      }

      assert_eq!(activity.label(), expected);
    }

    use WorkKind::{Fetch, Other, Read, Run, Search};

    case(
      &[Run, Run, Run, Read, Read, Search],
      "Ran 3 commands · 2 reads, 1 search",
    );
    case(&[Run], "Ran 1 command");
    case(
      &[Read, Read, Read, Read, Search, Search],
      "Explored 4 files, 2 searches",
    );
    case(&[Read, Fetch, Other], "Explored 1 file, 1 page · 1 tool");
    case(&[Other, Other, Other], "Used 3 tools");
    case(&[], "");
  }
}
