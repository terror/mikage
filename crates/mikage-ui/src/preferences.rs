use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) struct Preferences {
  pub(crate) appearance: Appearance,
  pub(crate) details: Visibility,
  pub(crate) editor: Option<String>,
  pub(crate) ignore_whitespace: bool,
  pub(crate) inspector: Visibility,
  pub(crate) inspector_width: f32,
  pub(crate) sidebar: Visibility,
  pub(crate) sidebar_width: f32,
  pub(crate) split: bool,
  pub(crate) wrap: bool,
}

impl Preferences {
  #[cfg(not(target_arch = "wasm32"))]
  const FILE: &str = "settings.json";

  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) fn apply(self, state: &mut State) {
    let Self {
      appearance,
      details,
      editor,
      ignore_whitespace,
      inspector,
      inspector_width,
      sidebar,
      sidebar_width,
      split,
      wrap,
    } = self;

    state.appearance = appearance;

    state.details = details;

    if let Some(index) = editor.and_then(|editor| {
      state
        .editors
        .iter()
        .position(|installed| installed.name == editor)
    }) {
      state.editor = index;
    }

    state.diff.options.ignore_whitespace = ignore_whitespace;

    state.inspector = inspector;

    state.inspector_width = inspector_width;

    state.sidebar = sidebar;

    state.sidebar_width = sidebar_width;

    state.diff.state.set_mode(if split {
      DiffMode::Split
    } else {
      DiffMode::Unified
    });

    state.diff.state.set_wrap(wrap);
  }

  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) fn load(path: &Utf8Path) -> Result<Option<Self>> {
    let json = match std::fs::read_to_string(path) {
      Ok(json) => json,
      Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
      Err(error) => {
        return Err(error).context(error::PreferencesRead { path });
      }
    };

    serde_json::from_str(&json)
      .map(Some)
      .context(error::PreferencesParse { path })
  }

  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) fn of(state: &State) -> Self {
    Self {
      appearance: state.appearance,
      details: state.details,
      editor: state
        .editors
        .get(state.editor)
        .map(|editor| editor.name.to_owned()),
      ignore_whitespace: state.diff.options.ignore_whitespace,
      inspector: state.inspector,
      inspector_width: state.inspector_width,
      sidebar: state.sidebar,
      sidebar_width: state.sidebar_width,
      split: state.diff.state.mode() == DiffMode::Split,
      wrap: state.diff.state.wrap(),
    }
  }

  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) fn path() -> Result<Utf8PathBuf> {
    if let Ok(config) = env::var("MIKAGE_CONFIG") {
      return Ok(Utf8PathBuf::from(config).join(Self::FILE));
    }

    Utf8PathBuf::try_from(dirs::config_dir().context(error::ConfigDir)?)
      .context(error::ConfigDirUtf8)
      .map(|config| config.join("mikage").join(Self::FILE))
  }

  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) fn save(&self, path: &Utf8Path) -> Result {
    if let Some(parent) = path.parent() {
      std::fs::create_dir_all(parent)
        .context(error::PreferencesWrite { path })?;
    }

    let json = serde_json::to_string_pretty(self)
      .context(error::PreferencesSerialize)?;

    std::fs::write(path, json + "\n").context(error::PreferencesWrite { path })
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc, tempfile::TempDir};

  #[test]
  fn load() {
    let dir = TempDir::new().unwrap();

    let path = Utf8Path::from_path(dir.path())
      .unwrap()
      .join("foo/bar.json");

    assert_eq!(Preferences::load(&path).unwrap(), None);

    let parent = path.parent().unwrap();

    std::fs::create_dir(parent).unwrap();

    assert_eq!(
      Preferences::load(parent).unwrap_err().to_string(),
      format!("failed to read settings `{parent}`"),
    );

    let preferences = Preferences {
      appearance: Appearance::Light,
      details: Visibility::Hidden,
      editor: Some("Zed".into()),
      ignore_whitespace: false,
      inspector: Visibility::Shown,
      inspector_width: 400.0,
      sidebar: Visibility::Hidden,
      sidebar_width: 300.0,
      split: true,
      wrap: false,
    };

    preferences.save(&path).unwrap();

    assert_eq!(
      std::fs::read_to_string(&path).unwrap(),
      indoc! {r#"
        {
          "appearance": "light",
          "details": "hidden",
          "editor": "Zed",
          "ignore-whitespace": false,
          "inspector": "shown",
          "inspector-width": 400.0,
          "sidebar": "hidden",
          "sidebar-width": 300.0,
          "split": true,
          "wrap": false
        }
      "#},
    );

    assert_eq!(Preferences::load(&path).unwrap(), Some(preferences));

    std::fs::write(&path, "{}").unwrap();

    assert_eq!(
      Preferences::load(&path).unwrap_err().to_string(),
      format!("failed to parse settings `{path}`"),
    );
  }
}
