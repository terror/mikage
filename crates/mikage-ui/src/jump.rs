use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Jump {
  Goto(&'static str),
  Line(&'static str),
  LineColumn(&'static str),
  None,
  Suffix(&'static str),
}

impl Jump {
  const GOTO_TOOLS: &'static str = "Contents/Resources/app/bin";

  const LINE_COLUMN_TOOLS: &'static str = "Contents/MacOS";

  pub(crate) fn launch(
    self,
    bundle: &Utf8Path,
    base: &[&str],
    target: &Target,
  ) -> Option<Launch> {
    let position = target.position?;

    let path = target.path.as_str();

    let (program, arguments) = match self {
      Self::Goto(tool) => {
        if path.contains(':') {
          return None;
        }

        (
          [tool, "code"]
            .into_iter()
            .map(|tool| bundle.join(Self::GOTO_TOOLS).join(tool))
            .find(|tool| tool.exists())?,
          vec!["--goto".into(), format!("{path}{}", position.suffix())],
        )
      }
      Self::Line(tool) => (
        bundle.join(tool),
        vec!["--line".into(), position.line.to_string(), path.into()],
      ),
      Self::LineColumn(tool) => (
        bundle.join(Self::LINE_COLUMN_TOOLS).join(tool),
        target
          .root
          .iter()
          .map(Utf8PathBuf::to_string)
          .chain(["--line".into(), position.line.to_string()])
          .chain(position.column.into_iter().flat_map(|column| {
            ["--column".into(), (column.get() - 1).to_string()]
          }))
          .chain([path.into()])
          .collect(),
      ),
      Self::None => return None,
      Self::Suffix(tool) => (
        bundle.join(tool),
        vec![format!("{path}{}", position.suffix())],
      ),
    };

    program.exists().then(|| Launch {
      arguments: base
        .iter()
        .map(|argument| (*argument).into())
        .chain(arguments)
        .collect(),
      program,
    })
  }
}
