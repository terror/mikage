use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Editor {
  pub(crate) app: &'static str,
  pub(crate) name: &'static str,
}

impl Editor {
  const ALL: &[Self] = &[
    Self {
      app: "Zed",
      name: "Zed",
    },
    Self {
      app: "Cursor",
      name: "Cursor",
    },
    Self {
      app: "Visual Studio Code",
      name: "VS Code",
    },
    Self {
      app: "Xcode",
      name: "Xcode",
    },
    Self {
      app: "Finder",
      name: "Finder",
    },
  ];

  pub(crate) fn installed() -> Vec<Self> {
    const ROOTS: [&str; 3] = [
      "/Applications",
      "/System/Applications",
      "/System/Library/CoreServices",
    ];

    Self::ALL
      .iter()
      .copied()
      .filter(|editor| {
        ROOTS.iter().any(|root| {
          Utf8Path::new(root)
            .join(format!("{}.app", editor.app))
            .exists()
        })
      })
      .collect()
  }

  pub(crate) fn open(self, path: &Utf8Path) {
    let mut command = std::process::Command::new("open");

    command.args(["-a", self.app]).arg(path);

    std::thread::spawn(move || command.status());
  }
}
