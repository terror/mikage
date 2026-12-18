use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum WorkKind {
  Edit,
  Fetch,
  Other,
  Read,
  Run,
  Search,
}

impl WorkKind {
  pub(crate) fn icon(self) -> &'static Icon {
    match self {
      Self::Edit => &glyph::PENCIL,
      Self::Fetch => &glyph::GLOBE,
      Self::Other => &glyph::SQUARE,
      Self::Read => &glyph::EYE,
      Self::Run => &glyph::TERMINAL,
      Self::Search => &glyph::SEARCH,
    }
  }

  pub(crate) fn infer(title: &str) -> Self {
    let title = title.trim();

    if title.starts_with('`') {
      return Self::Run;
    }

    let word = title
      .split_whitespace()
      .next()
      .unwrap_or_default()
      .to_lowercase();

    match word.as_str() {
      "apply" | "create" | "delete" | "edit" | "edited" | "move" | "patch"
      | "rename" | "update" | "write" | "wrote" => Self::Edit,
      "browse" | "curl" | "download" | "fetch" | "fetched" | "web" => {
        Self::Fetch
      }
      "cat" | "open" | "read" | "view" => Self::Read,
      "bash" | "execute" | "ran" | "run" | "running" | "shell" | "terminal" => {
        Self::Run
      }
      "find" | "glob" | "grep" | "list" | "ls" | "search" | "searched" => {
        Self::Search
      }
      _ => Self::Other,
    }
  }

  pub(crate) fn of(kind: ToolKind, title: &str) -> Self {
    match kind {
      ToolKind::Delete | ToolKind::Edit | ToolKind::Move => Self::Edit,
      ToolKind::Execute => Self::Run,
      ToolKind::Fetch => Self::Fetch,
      ToolKind::Other | ToolKind::Think => Self::infer(title),
      ToolKind::Read => Self::Read,
      ToolKind::Search => Self::Search,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn infer() {
    #[track_caller]
    fn case(title: &str, expected: WorkKind) {
      assert_eq!(WorkKind::infer(title), expected);
    }

    case("Read foo.rs", WorkKind::Read);
    case("Write foo.rs", WorkKind::Edit);
    case("Edit foo.rs", WorkKind::Edit);
    case("`cargo test`", WorkKind::Run);
    case("Terminal", WorkKind::Run);
    case("grep foo", WorkKind::Search);
    case("Fetch https://foo", WorkKind::Fetch);
    case("foo", WorkKind::Other);
    case("", WorkKind::Other);
  }

  #[test]
  fn of() {
    #[track_caller]
    fn case(kind: ToolKind, title: &str, expected: WorkKind) {
      assert_eq!(WorkKind::of(kind, title), expected);
    }

    case(ToolKind::Execute, "foo", WorkKind::Run);
    case(ToolKind::Other, "Read foo", WorkKind::Read);
  }
}
