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
      Self::Other => &glyph::WRENCH,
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
      _ if Self::shell(&word, title) => Self::Run,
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

  fn shell(word: &str, title: &str) -> bool {
    const COMMANDS: &[&str] = &[
      "awk",
      "bun",
      "cargo",
      "cd",
      "chmod",
      "cp",
      "docker",
      "echo",
      "gh",
      "git",
      "go",
      "head",
      "jq",
      "just",
      "make",
      "mkdir",
      "mv",
      "node",
      "npm",
      "npx",
      "pnpm",
      "python",
      "python3",
      "rm",
      "rustc",
      "sed",
      "sh",
      "sort",
      "swift",
      "tail",
      "touch",
      "wc",
      "xcodebuild",
      "yarn",
      "zsh",
    ];

    COMMANDS.contains(&word)
      || [" && ", " || ", " | ", "; "]
        .iter()
        .any(|operator| title.contains(operator))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn of() {
    #[track_caller]
    fn case(kind: ToolKind, title: &str, expected: WorkKind) {
      assert_eq!(WorkKind::of(kind, title), expected);
    }

    case(ToolKind::Execute, "foo", WorkKind::Run);
    case(ToolKind::Other, "Read foo.rs", WorkKind::Read);
    case(ToolKind::Other, "Write foo.rs", WorkKind::Edit);
    case(ToolKind::Other, "Edit foo.rs", WorkKind::Edit);
    case(ToolKind::Other, "`cargo test`", WorkKind::Run);
    case(ToolKind::Other, "Terminal", WorkKind::Run);
    case(ToolKind::Other, "grep foo", WorkKind::Search);
    case(ToolKind::Other, "Fetch https://foo", WorkKind::Fetch);
    case(ToolKind::Other, "cd crates; cargo test", WorkKind::Run);
    case(ToolKind::Other, "cargo test", WorkKind::Run);
    case(ToolKind::Other, "foo && bar", WorkKind::Run);
    case(ToolKind::Other, "foo | bar", WorkKind::Run);
    case(ToolKind::Other, "foo", WorkKind::Other);
    case(ToolKind::Other, "", WorkKind::Other);
  }
}
