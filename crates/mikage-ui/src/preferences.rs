use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) struct Preferences {
  pub(crate) appearance: Appearance,
  pub(crate) collapsed_projects: BTreeSet<ProjectId>,
  pub(crate) details: Visibility,
  pub(crate) editor: Option<String>,
  pub(crate) favorites: BTreeSet<Favorite>,
  pub(crate) grouping: Grouping,
  pub(crate) ignore_whitespace: bool,
  pub(crate) inspector: Visibility,
  pub(crate) inspector_width: f32,
  pub(crate) scope: Scope,
  pub(crate) scopes: BTreeMap<ThreadId, Scope>,
  pub(crate) send_key: SendKey,
  pub(crate) sidebar: Visibility,
  pub(crate) sidebar_width: f32,
  pub(crate) split: bool,
  pub(crate) wrap: bool,
}

impl ConfigFile for Preferences {
  const FILE: &'static str = "settings.json";

  const NAME: &'static str = "settings";
}

impl Preferences {
  pub(crate) fn apply(self, state: &mut State) {
    let Self {
      appearance,
      collapsed_projects,
      details,
      editor,
      favorites,
      grouping,
      ignore_whitespace,
      inspector,
      inspector_width,
      scope,
      scopes,
      send_key,
      sidebar,
      sidebar_width,
      split,
      wrap,
    } = self;

    state.appearance = appearance;

    state.collapsed_projects = collapsed_projects;

    state.details = details;

    if let Some(index) = editor.and_then(|editor| {
      state
        .editors
        .iter()
        .position(|installed| installed.name == editor)
    }) {
      state.editor = index;
    }

    state.favorites = favorites;

    state.grouping = grouping;

    state.diff.options.ignore_whitespace = ignore_whitespace;

    state.inspector = inspector;

    state.inspector_width = inspector_width;

    state.diff.default = scope;

    state.diff.scopes = scopes;

    state.send_key = send_key;

    state.sidebar = sidebar;

    state.sidebar_width = sidebar_width;

    state.diff.state.set_mode(if split {
      DiffMode::Split
    } else {
      DiffMode::Unified
    });

    state.diff.state.set_wrap(wrap);
  }

  pub(crate) fn of(state: &State) -> Self {
    Self {
      appearance: state.appearance,
      collapsed_projects: state.collapsed_projects.clone(),
      details: state.details,
      editor: state
        .editors
        .get(state.editor)
        .map(|editor| editor.name.to_owned()),
      favorites: state.favorites.clone(),
      grouping: state.grouping,
      ignore_whitespace: state.diff.options.ignore_whitespace,
      inspector: state.inspector,
      inspector_width: state.inspector_width,
      scope: state.diff.default,
      scopes: state.diff.scopes.clone(),
      send_key: state.send_key,
      sidebar: state.sidebar,
      sidebar_width: state.sidebar_width,
      split: state.diff.state.mode() == DiffMode::Split,
      wrap: state.diff.state.wrap(),
    }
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

    let base = Preferences::of(&State::new());

    assert_eq!(Preferences::load(&path, &base).unwrap(), None);

    let parent = path.parent().unwrap();

    std::fs::create_dir(parent).unwrap();

    assert_eq!(
      Preferences::load(parent, &base).unwrap_err().to_string(),
      format!("failed to read settings `{parent}`"),
    );

    let preferences = Preferences {
      appearance: Appearance::Light,
      collapsed_projects: ["00000000-0000-0000-0000-000000000002"
        .parse()
        .unwrap()]
      .into(),
      details: Visibility::Hidden,
      editor: Some("Zed".into()),
      favorites: [Favorite {
        harness: "foo".parse().unwrap(),
        model: "bar".into(),
      }]
      .into(),
      grouping: Grouping::Flat,
      ignore_whitespace: false,
      inspector: Visibility::Shown,
      inspector_width: 400.0,
      scope: Scope::Latest,
      scopes: [(
        "00000000-0000-0000-0000-000000000000".parse().unwrap(),
        Scope::Turn {
          run: "00000000-0000-0000-0000-000000000001".parse().unwrap(),
        },
      )]
      .into(),
      send_key: SendKey::CommandEnter,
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
          "collapsed-projects": [
            "00000000-0000-0000-0000-000000000002"
          ],
          "details": "hidden",
          "editor": "Zed",
          "favorites": [
            {
              "harness": "foo",
              "model": "bar"
            }
          ],
          "grouping": "flat",
          "ignore-whitespace": false,
          "inspector": "shown",
          "inspector-width": 400.0,
          "scope": "latest",
          "scopes": {
            "00000000-0000-0000-0000-000000000000": {
              "turn": {
                "run": "00000000-0000-0000-0000-000000000001"
              }
            }
          },
          "send-key": "command-enter",
          "sidebar": "hidden",
          "sidebar-width": 300.0,
          "split": true,
          "wrap": false
        }
      "#},
    );

    assert_eq!(
      Preferences::load(&path, &base).unwrap(),
      Some(preferences.clone()),
    );

    std::fs::write(&path, r#"{"wrap": true}"#).unwrap();

    assert_eq!(
      Preferences::load(&path, &preferences).unwrap(),
      Some(Preferences {
        wrap: true,
        ..preferences.clone()
      }),
    );

    std::fs::write(&path, "[]").unwrap();

    assert_eq!(
      Preferences::load(&path, &preferences)
        .unwrap_err()
        .to_string(),
      format!("failed to parse settings `{path}`"),
    );
  }
}
