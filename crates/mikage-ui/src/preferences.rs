use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) struct Preferences {
  pub(crate) appearance: Appearance,
  pub(crate) collapsed_projects: BTreeSet<ProjectId>,
  pub(crate) details: Visibility,
  pub(crate) editor: Option<String>,
  pub(crate) finished_toasts: Visibility,
  pub(crate) follow_up: FollowUp,
  pub(crate) grouping: Grouping,
  pub(crate) ignore_whitespace: bool,
  pub(crate) inspector: Visibility,
  pub(crate) inspector_width: f32,
  pub(crate) project_scope: Option<ProjectId>,
  pub(crate) scope: Scope,
  pub(crate) scopes: BTreeMap<ThreadId, Scope>,
  pub(crate) send_key: SendKey,
  pub(crate) sidebar: Visibility,
  pub(crate) sidebar_width: f32,
  pub(crate) split: bool,
  pub(crate) toasts: Visibility,
  pub(crate) wrap: bool,
}

#[cfg(not(target_arch = "wasm32"))]
impl ConfigFile for Preferences {
  const FILE: &'static str = "settings.json";

  const NAME: &'static str = "settings";
}

impl Default for Preferences {
  fn default() -> Self {
    Self {
      appearance: Appearance::System,
      collapsed_projects: BTreeSet::new(),
      details: Visibility::Shown,
      editor: None,
      finished_toasts: Visibility::Hidden,
      follow_up: FollowUp::Steer,
      grouping: Grouping::Project,
      ignore_whitespace: true,
      inspector: Visibility::Hidden,
      inspector_width: inspector::WIDTH,
      project_scope: None,
      scope: Scope::default(),
      scopes: BTreeMap::new(),
      send_key: SendKey::Enter,
      sidebar: Visibility::Shown,
      sidebar_width: sidebar::WIDTH,
      split: false,
      toasts: Visibility::Shown,
      wrap: true,
    }
  }
}

impl Preferences {
  pub(crate) fn pick(&mut self, thread: ThreadId, scope: Scope) {
    self.scopes.insert(thread, scope);

    if scope.remembered() {
      self.scope = scope;
    }
  }

  pub(crate) fn scope(&self, thread: ThreadId) -> Scope {
    self.scopes.get(&thread).copied().unwrap_or(self.scope)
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

    let base = Preferences::default();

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
      finished_toasts: Visibility::Shown,
      follow_up: FollowUp::Queue,
      grouping: Grouping::Flat,
      ignore_whitespace: false,
      inspector: Visibility::Shown,
      inspector_width: 400.0,
      project_scope: Some(
        "00000000-0000-0000-0000-000000000003".parse().unwrap(),
      ),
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
      toasts: Visibility::Hidden,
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
          "finished-toasts": "shown",
          "follow-up": "queue",
          "grouping": "flat",
          "ignore-whitespace": false,
          "inspector": "shown",
          "inspector-width": 400.0,
          "project-scope": "00000000-0000-0000-0000-000000000003",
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
          "toasts": "hidden",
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

  #[test]
  fn pick() {
    let mut preferences = Preferences::default();

    let thread = ThreadId::generate();

    let other = ThreadId::generate();

    let run = RunId::generate();

    preferences.pick(thread, Scope::Turn { run });

    assert_eq!(preferences.scope(thread), Scope::Turn { run });

    assert_eq!(preferences.scope(other), Scope::Changes);

    preferences.pick(thread, Scope::Latest);

    assert_eq!(preferences.scope(other), Scope::Latest);
  }
}
