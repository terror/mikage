use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) struct Preferences {
  pub(crate) appearance: Appearance,
  pub(crate) collapsed_projects: BTreeSet<ProjectId>,
  pub(crate) dark_theme: String,
  pub(crate) details: Visibility,
  pub(crate) editor: Option<String>,
  pub(crate) file_tree: Visibility,
  pub(crate) follow_up: FollowUp,
  pub(crate) grouping: Grouping,
  pub(crate) ignore_whitespace: bool,
  pub(crate) inspector: Visibility,
  pub(crate) inspector_width: f32,
  pub(crate) latest_release: Option<Version>,
  pub(crate) light_theme: String,
  pub(crate) notifications: NotificationMode,
  pub(crate) project_scope: Option<ProjectId>,
  pub(crate) scope: Scope,
  pub(crate) scopes: BTreeMap<ThreadId, Scope>,
  pub(crate) send_key: SendKey,
  pub(crate) sidebar: Visibility,
  pub(crate) sidebar_width: f32,
  pub(crate) split: bool,
  pub(crate) test_files: Visibility,
  pub(crate) text_size: TextSize,
  pub(crate) update_check: UpdateCheck,
  pub(crate) update_checked: Option<i64>,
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
      dark_theme: Gallery::INK.into(),
      details: Visibility::Shown,
      editor: None,
      file_tree: Visibility::Hidden,
      follow_up: FollowUp::Steer,
      grouping: Grouping::Project,
      ignore_whitespace: true,
      inspector: Visibility::Hidden,
      inspector_width: inspector::WIDTH,
      latest_release: None,
      light_theme: Gallery::INK.into(),
      notifications: NotificationMode::Off,
      project_scope: None,
      scope: Scope::default(),
      scopes: BTreeMap::new(),
      send_key: SendKey::Enter,
      sidebar: Visibility::Shown,
      sidebar_width: sidebar::WIDTH,
      split: false,
      test_files: Visibility::Shown,
      text_size: TextSize::Medium,
      update_check: UpdateCheck::Daily,
      update_checked: None,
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

  pub(crate) fn theme(&self, tone: Tone) -> &str {
    match tone {
      Tone::Dark => &self.dark_theme,
      Tone::Light => &self.light_theme,
    }
  }

  pub(crate) fn theme_mut(&mut self, tone: Tone) -> &mut String {
    match tone {
      Tone::Dark => &mut self.dark_theme,
      Tone::Light => &mut self.light_theme,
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
      dark_theme: "foo".into(),
      details: Visibility::Hidden,
      editor: Some("Zed".into()),
      file_tree: Visibility::Shown,
      follow_up: FollowUp::Queue,
      grouping: Grouping::Flat,
      ignore_whitespace: false,
      inspector: Visibility::Shown,
      inspector_width: 400.0,
      latest_release: Some("1.2.3".parse().unwrap()),
      light_theme: "bar.json".into(),
      notifications: NotificationMode::NotificationsAndSound,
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
      test_files: Visibility::Hidden,
      text_size: TextSize::Larger,
      update_check: UpdateCheck::Manual,
      update_checked: Some(1),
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
          "dark-theme": "foo",
          "details": "hidden",
          "editor": "Zed",
          "file-tree": "shown",
          "follow-up": "queue",
          "grouping": "flat",
          "ignore-whitespace": false,
          "inspector": "shown",
          "inspector-width": 400.0,
          "latest-release": "1.2.3",
          "light-theme": "bar.json",
          "notifications": "notifications-and-sound",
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
          "test-files": "hidden",
          "text-size": "larger",
          "update-check": "manual",
          "update-checked": 1,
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
