use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Editor {
  Antigravity,
  Aqua,
  CLion,
  Cursor,
  DataGrip,
  DataSpell,
  Devin,
  Finder,
  GoLand,
  IntelliJ,
  Kiro,
  PhpStorm,
  PyCharm,
  Rider,
  RubyMine,
  RustRover,
  Trae,
  VsCode,
  VsCodeInsiders,
  VsCodium,
  WebStorm,
  Xcode,
  Zed,
}

impl Editor {
  pub(crate) const ALL: [Self; 23] = all![
    Self::Cursor,
    Self::Trae,
    Self::Kiro,
    Self::VsCode,
    Self::VsCodeInsiders,
    Self::VsCodium,
    Self::Zed,
    Self::Antigravity,
    Self::Devin,
    Self::IntelliJ,
    Self::Aqua,
    Self::CLion,
    Self::DataGrip,
    Self::DataSpell,
    Self::GoLand,
    Self::PhpStorm,
    Self::PyCharm,
    Self::Rider,
    Self::RubyMine,
    Self::RustRover,
    Self::WebStorm,
    Self::Xcode,
    Self::Finder,
  ];

  const OPEN: &'static str = "/usr/bin/open";

  const ROOTS: [&'static str; 3] = [
    "/Applications",
    "/System/Applications",
    "/System/Library/CoreServices",
  ];

  fn bundle(self, roots: &[Utf8PathBuf]) -> Option<Utf8PathBuf> {
    self
      .spec()
      .apps
      .iter()
      .flat_map(|app| {
        roots
          .iter()
          .map(move |root| root.join(format!("{app}.app")))
      })
      .find(|bundle| bundle.exists())
  }

  pub(crate) fn installed() -> Vec<Self> {
    let roots = Self::roots();

    Self::ALL
      .into_iter()
      .filter(|editor| editor.bundle(&roots).is_some())
      .collect()
  }

  fn launch(self, bundle: &Utf8Path, target: &Target) -> Launch {
    let spec = self.spec();

    spec
      .jump
      .launch(bundle, spec.arguments, target)
      .unwrap_or_else(|| Launch {
        arguments: vec![
          "-a".into(),
          bundle.to_string(),
          target.path.to_string(),
        ],
        program: Self::OPEN.into(),
      })
  }

  pub(crate) fn name(self) -> &'static str {
    self.spec().name
  }

  pub(crate) fn open(self, target: &Target) {
    if let Some(bundle) = self.bundle(&Self::roots()) {
      self.launch(&bundle, target).run();
    }
  }

  fn roots() -> Vec<Utf8PathBuf> {
    dirs::home_dir()
      .and_then(|home| Utf8PathBuf::try_from(home.join("Applications")).ok())
      .into_iter()
      .chain(Self::ROOTS.map(Utf8PathBuf::from))
      .collect()
  }

  fn spec(self) -> EditorSpec {
    const CLI: &str = "Contents/MacOS/cli";

    const XED: &str = "Contents/Developer/usr/bin/xed";

    match self {
      Self::Antigravity => EditorSpec::new(
        "Antigravity",
        &["Antigravity IDE"],
        Jump::Goto("antigravity-ide"),
      ),
      Self::Aqua => {
        EditorSpec::new("Aqua", &["Aqua"], Jump::LineColumn("aqua"))
      }
      Self::CLion => {
        EditorSpec::new("CLion", &["CLion"], Jump::LineColumn("clion"))
      }
      Self::Cursor => {
        EditorSpec::new("Cursor", &["Cursor"], Jump::Goto("cursor"))
          .arguments(&["--classic"])
      }
      Self::DataGrip => {
        EditorSpec::new("DataGrip", &["DataGrip"], Jump::LineColumn("datagrip"))
      }
      Self::DataSpell => EditorSpec::new(
        "DataSpell",
        &["DataSpell"],
        Jump::LineColumn("dataspell"),
      ),
      Self::Devin => {
        EditorSpec::new("Devin", &["Devin"], Jump::Goto("devin-desktop"))
      }
      Self::Finder => EditorSpec::new("Finder", &["Finder"], Jump::None),
      Self::GoLand => {
        EditorSpec::new("GoLand", &["GoLand"], Jump::LineColumn("goland"))
      }
      Self::IntelliJ => EditorSpec::new(
        "IntelliJ IDEA",
        &[
          "IntelliJ IDEA",
          "IntelliJ IDEA CE",
          "IntelliJ IDEA Ultimate",
        ],
        Jump::LineColumn("idea"),
      ),
      Self::Kiro => EditorSpec::new("Kiro", &["Kiro"], Jump::Goto("kiro")),
      Self::PhpStorm => {
        EditorSpec::new("PhpStorm", &["PhpStorm"], Jump::LineColumn("phpstorm"))
      }
      Self::PyCharm => EditorSpec::new(
        "PyCharm",
        &["PyCharm", "PyCharm CE"],
        Jump::LineColumn("pycharm"),
      ),
      Self::Rider => EditorSpec::new(
        "Rider",
        &["Rider", "JetBrains Rider"],
        Jump::LineColumn("rider"),
      ),
      Self::RubyMine => {
        EditorSpec::new("RubyMine", &["RubyMine"], Jump::LineColumn("rubymine"))
      }
      Self::RustRover => EditorSpec::new(
        "RustRover",
        &["RustRover"],
        Jump::LineColumn("rustrover"),
      ),
      Self::Trae => EditorSpec::new("Trae", &["Trae"], Jump::Goto("trae")),
      Self::VsCode => {
        EditorSpec::new("VS Code", &["Visual Studio Code"], Jump::Goto("code"))
      }
      Self::VsCodeInsiders => EditorSpec::new(
        "VS Code Insiders",
        &["Visual Studio Code - Insiders"],
        Jump::Goto("code-insiders"),
      ),
      Self::VsCodium => {
        EditorSpec::new("VSCodium", &["VSCodium"], Jump::Goto("codium"))
      }
      Self::WebStorm => {
        EditorSpec::new("WebStorm", &["WebStorm"], Jump::LineColumn("webstorm"))
      }
      Self::Xcode => EditorSpec::new("Xcode", &["Xcode"], Jump::Line(XED)),
      Self::Zed => EditorSpec::new(
        "Zed",
        &["Zed", "Zed Preview", "Zed Nightly", "Zed Dev"],
        Jump::Suffix(CLI),
      ),
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, tempfile::TempDir};

  #[test]
  fn bundle() {
    let dir = TempDir::new().unwrap();

    let root = Utf8Path::from_path(dir.path()).unwrap();

    let roots = [root.join("foo"), root.join("bar")];

    std::fs::create_dir_all(roots[0].join("Zed Preview.app")).unwrap();

    assert_eq!(
      Editor::Zed.bundle(&roots),
      Some(roots[0].join("Zed Preview.app")),
    );

    std::fs::create_dir_all(roots[1].join("Zed.app")).unwrap();

    assert_eq!(Editor::Zed.bundle(&roots), Some(roots[1].join("Zed.app")));

    assert_eq!(Editor::Cursor.bundle(&roots), None);
  }

  #[test]
  fn launch() {
    #[track_caller]
    fn case(
      editor: Editor,
      tool: Option<&str>,
      target: &Target,
      expected: &[&str],
    ) {
      let dir = TempDir::new().unwrap();

      let bundle = Utf8Path::from_path(dir.path()).unwrap();

      if let Some(tool) = tool {
        let tool = bundle.join(tool);

        std::fs::create_dir_all(tool.parent().unwrap()).unwrap();

        std::fs::write(tool, "").unwrap();
      }

      let launch = editor.launch(bundle, target);

      assert_eq!(
        iter::once(launch.program.as_str())
          .chain(launch.arguments.iter().map(String::as_str))
          .map(|argument| argument.replace(bundle.as_str(), "BUNDLE"))
          .collect::<Vec<String>>(),
        expected,
      );
    }

    let file = Target::new("/foo/bar.rs").root(Some("/foo".into()));

    let line = file.clone().position(Position::new(12, None));

    let column = file.clone().position(Position::new(12, Some(3)));

    case(
      Editor::Zed,
      Some("Contents/MacOS/cli"),
      &column,
      &["BUNDLE/Contents/MacOS/cli", "/foo/bar.rs:12:3"],
    );
    case(
      Editor::Zed,
      Some("Contents/MacOS/cli"),
      &line,
      &["BUNDLE/Contents/MacOS/cli", "/foo/bar.rs:12"],
    );
    case(
      Editor::Zed,
      Some("Contents/MacOS/cli"),
      &file,
      &["/usr/bin/open", "-a", "BUNDLE", "/foo/bar.rs"],
    );
    case(
      Editor::Zed,
      None,
      &column,
      &["/usr/bin/open", "-a", "BUNDLE", "/foo/bar.rs"],
    );
    case(
      Editor::Cursor,
      Some("Contents/Resources/app/bin/cursor"),
      &column,
      &[
        "BUNDLE/Contents/Resources/app/bin/cursor",
        "--classic",
        "--goto",
        "/foo/bar.rs:12:3",
      ],
    );
    case(
      Editor::VsCodeInsiders,
      Some("Contents/Resources/app/bin/code"),
      &line,
      &[
        "BUNDLE/Contents/Resources/app/bin/code",
        "--goto",
        "/foo/bar.rs:12",
      ],
    );
    case(
      Editor::VsCode,
      Some("Contents/Resources/app/bin/code"),
      &Target::new("/foo/bar:1.rs").position(Position::new(12, None)),
      &["/usr/bin/open", "-a", "BUNDLE", "/foo/bar:1.rs"],
    );
    case(
      Editor::RustRover,
      Some("Contents/MacOS/rustrover"),
      &column,
      &[
        "BUNDLE/Contents/MacOS/rustrover",
        "/foo",
        "--line",
        "12",
        "--column",
        "2",
        "/foo/bar.rs",
      ],
    );
    case(
      Editor::IntelliJ,
      Some("Contents/MacOS/idea"),
      &Target::new("/foo/bar.rs").position(Position::new(12, None)),
      &["BUNDLE/Contents/MacOS/idea", "--line", "12", "/foo/bar.rs"],
    );
    case(
      Editor::Xcode,
      Some("Contents/Developer/usr/bin/xed"),
      &column,
      &[
        "BUNDLE/Contents/Developer/usr/bin/xed",
        "--line",
        "12",
        "/foo/bar.rs",
      ],
    );
    case(
      Editor::Finder,
      None,
      &column,
      &["/usr/bin/open", "-a", "BUNDLE", "/foo/bar.rs"],
    );
  }
}
