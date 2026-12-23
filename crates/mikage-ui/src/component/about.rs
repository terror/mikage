use super::*;

const CHANGELOG: &str = "https://terror.github.io/mikage/changelog/";

pub(crate) fn about(s: &State, theme: &Theme) -> El {
  let automatic = s.releases.is_some().then(|| {
    const TITLE: &str = "Check for updates automatically";

    settings::setting(
      theme,
      TITLE,
      "Ask GitHub once a day whether a newer release exists. Nothing about \
       you or your work is sent.",
      switch::switch(
        theme,
        "update-check".into(),
        s.preferences.update_check == UpdateCheck::Daily,
        TITLE,
      )
      .on_press(|s: &mut State| {
        s.preferences.update_check = s.preferences.update_check.toggle();
      }),
    )
  });

  let links = [
    (
      "documentation",
      "Documentation",
      "Guides for getting started and everyday use.",
      action::DOCUMENTATION,
    ),
    (
      "changelog",
      "Changelog",
      "What changed in each release.",
      CHANGELOG,
    ),
    (
      "releases",
      "Releases",
      "Every release and its downloads, on GitHub.",
      Version::RELEASES,
    ),
  ]
  .map(|(key, title, description, url)| {
    settings::setting(
      theme,
      title,
      description,
      button(theme, format!("about-{key}"), "Open").on_press(
        move |_: &mut State, tx: &mut Tx| {
          tx.open_url(url).ok();
        },
      ),
    )
  });

  let folders = s.folders.as_ref().map(|folders| {
    let rows = if folders.config == folders.data {
      vec![("data", "Data and config folder", &folders.data)]
    } else {
      vec![
        ("data", "Data folder", &folders.data),
        ("config", "Config folder", &folders.config),
      ]
    };

    settings::group(
      theme,
      rows.into_iter().map(|(key, title, path)| {
        let target = path.clone();

        settings::setting(
          theme,
          title,
          path.as_str(),
          button(theme, format!("about-{key}"), "Reveal").on_press(
            move |_: &mut State, tx: &mut Tx| {
              tx.reveal_path(&target).ok();
            },
          ),
        )
      }),
    )
  });

  col()
    .w_full()
    .gap(space::SPACE_3)
    .child(settings::heading(theme, Pane::About.setting()))
    .child(settings::group(
      theme,
      [version(s, theme), build(s, theme)]
        .into_iter()
        .chain(automatic),
    ))
    .child(settings::heading(theme, "Links").pt(space::SPACE_4))
    .child(settings::group(theme, links))
    .children(
      folders
        .is_some()
        .then(|| settings::heading(theme, "Folders").pt(space::SPACE_4)),
    )
    .children(folders)
}

fn build(s: &State, theme: &Theme) -> El {
  const KEY: &str = "about-build";

  let build = format!("{}-{}", std::env::consts::ARCH, std::env::consts::OS);

  let copy = format!("mikage {} ({build})", s.version);

  settings::setting(
    theme,
    "Build",
    &build,
    self::copy(s, theme, KEY, "Copy", ButtonVariant::Outline, copy),
  )
}

fn button(theme: &Theme, key: String, label: &str) -> El {
  Button::new(key, label)
    .size(ButtonSize::Sm)
    .variant(ButtonVariant::Outline)
    .build(theme)
}

fn copy(
  s: &State,
  theme: &Theme,
  key: &'static str,
  label: &str,
  variant: ButtonVariant,
  content: String,
) -> El {
  let label = if s.copied(key, unix_ms()) {
    "Copied"
  } else {
    label
  };

  Button::new(key, label)
    .size(ButtonSize::Sm)
    .variant(variant)
    .build(theme)
    .on_press(move |s: &mut State, tx: &mut Tx| {
      let now = unix_ms();
      tx.copy(content.clone());
      tx.wake_at_unix(now + State::COPIED);
      s.copied = Some((key.into(), now));
    })
}

fn version(s: &State, theme: &Theme) -> El {
  const KEY: &str = "about-update";

  let p = theme.palette;

  let update = s.update();

  let command = update.and_then(|version| s.install.command(version));

  let description = match (update, &command) {
    (Some(version), Some(command)) => {
      format!("Update {version} available. Run this to install it:\n{command}")
    }
    (Some(version), None) => format!("Update {version} available."),
    (None, _) => "Current version of the application.".into(),
  };

  let check = |label: &str| {
    button(theme, KEY.into(), label).on_press(|s: &mut State, tx: &mut Tx| {
      Action::CheckForUpdates.perform(None, s, tx);
    })
  };

  let control = match (update, s.updates) {
    (Some(_), _) if let Some(command) = command => self::copy(
      s,
      theme,
      KEY,
      "Copy command",
      ButtonVariant::Primary,
      command,
    ),
    (Some(version), _) => Button::new(KEY, "Download")
      .size(ButtonSize::Sm)
      .variant(ButtonVariant::Primary)
      .build(theme)
      .on_press(move |_: &mut State, tx: &mut Tx| {
        tx.open_url(&version.release()).ok();
      }),
    (None, _) if s.releases.is_none() => el(),
    (None, Updates::Checked) => check("Up to date"),
    (None, Updates::Checking) => text("Checking…")
      .key(KEY)
      .font(typography::UI)
      .color(p.ink_tertiary),
    (None, Updates::Idle) => check("Check for updates"),
  };

  settings::setting(
    theme,
    &format!("Version {}", s.version),
    &description,
    control,
  )
}
