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
  let label = if s.copied(key, s.clock.now()) {
    "Copied"
  } else {
    label
  };

  Button::new(key, label)
    .size(ButtonSize::Sm)
    .variant(variant)
    .build(theme)
    .on_press(move |s: &mut State, tx: &mut Tx| {
      let now = s.clock.now();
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

  let description = match (update, &command, &s.updates) {
    (Some(version), Some(command), _) => {
      format!("Update {version} available. Run this to install it:\n{command}")
    }
    (
      _,
      None,
      Updates::Downloading {
        percent: Some(percent),
        version,
      },
    ) => format!("Downloading {version}… {percent}%"),
    (
      _,
      None,
      Updates::Downloading {
        percent: None,
        version,
      },
    ) => format!("Downloading {version}…"),
    (_, None, Updates::Ready(version)) => format!("{version} is ready."),
    (Some(_), None, Updates::Refused(reason)) => reason.clone(),
    (_, None, Updates::Restarting(version)) => {
      format!("Restarting into {version}…")
    }
    (Some(version), None, _) => format!("Update {version} available."),
    (None, _, Updates::Failed) => "Couldn't check for updates.".into(),
    (None, _, _) => "Current version of the application.".into(),
  };

  let primary = |label: &str| {
    Button::new(KEY, label)
      .size(ButtonSize::Sm)
      .variant(ButtonVariant::Primary)
      .build(theme)
  };

  let check = |label: &str| {
    button(theme, KEY.into(), label).on_press(|s: &mut State, tx: &mut Tx| {
      Action::CheckForUpdates.perform(None, s, tx);
    })
  };

  let control = match (update, &s.updates) {
    (Some(_), _) if let Some(command) = command => self::copy(
      s,
      theme,
      KEY,
      "Copy command",
      ButtonVariant::Primary,
      command,
    ),
    (_, Updates::Downloading { .. }) => {
      button(theme, KEY.into(), "Cancel").on_press(State::cancel_update)
    }
    (_, Updates::Ready(_)) => {
      primary("Restart to update").on_press(State::restart)
    }
    (_, Updates::Restarting(_)) => el(),
    (
      Some(_),
      Updates::Checked | Updates::Checking | Updates::Failed | Updates::Idle,
    ) if s.updater.is_some() => primary("Update").on_press(State::download),
    (Some(version), _) => {
      primary("Download").on_press(move |_: &mut State, tx: &mut Tx| {
        tx.open_url(&version.release()).ok();
      })
    }
    (None, _) if s.releases.is_none() => el(),
    (None, Updates::Checked) => check("Up to date"),
    (None, Updates::Checking) => text("Checking…")
      .key(KEY)
      .font(typography::UI)
      .color(p.ink_tertiary),
    (None, Updates::Failed) => check("Try again"),
    (None, Updates::Idle | Updates::Refused(_)) => check("Check for updates"),
  };

  settings::setting(
    theme,
    &format!("Version {}", s.version),
    &description,
    control,
  )
}
