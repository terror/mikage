use super::*;

const INPUT: f32 = 280.0;

const NAME: f32 = 160.0;

const TITLE: TextStyle = TextStyle::new(14.0, 500.0).lh(20.0);

fn add(theme: &Theme, key: String, label: &'static str) -> El {
  Button::new(key, label)
    .size(ButtonSize::Sm)
    .variant(ButtonVariant::Outline)
    .build(theme)
}

fn arguments<L>(theme: &Theme, prefix: &str, draft: &Instance, lens: &L) -> El
where
  L: for<'a> Fn(&'a mut State) -> &'a mut Instance + Clone + 'static,
{
  let rows = draft.args.iter().enumerate().map(|(index, arg)| {
    let edit = lens.clone();

    let drop = lens.clone();

    row()
      .w_full()
      .gap(space::SPACE_2)
      .center_y()
      .child(
        input(
          theme,
          format!("{prefix}/arg-{index}"),
          "Argument",
          arg,
          "",
          move |s: &mut State| edit(s).arg(index),
        )
        .grow(1.0)
        .shrink(),
      )
      .child(
        remove(theme, format!("{prefix}/arg-{index}/remove")).on_press(
          move |s: &mut State| {
            let instance = drop(s);

            if index < instance.args.len() {
              instance.args.remove(index);
            }
          },
        ),
      )
  });

  let push = lens.clone();

  block(
    theme,
    "Launch arguments",
    "One literal argument per row, in launch order.",
    col().w_full().gap(space::SPACE_2).children(rows).child(
      row().child(
        add(theme, format!("{prefix}/add-argument"), "Add argument").on_press(
          move |s: &mut State| push(s).args.push(TextEdit::default()),
        ),
      ),
    ),
  )
}

pub(crate) fn block(
  theme: &Theme,
  title: &str,
  description: &str,
  control: El,
) -> El {
  let p = theme.palette;

  col()
    .w_full()
    .px(space::SPACE_4)
    .py(space::SPACE_3)
    .gap(space::SPACE_2)
    .child(text(title.to_owned()).font(TITLE).color(p.ink))
    .child(
      text(description.to_owned())
        .font(typography::CAPTION)
        .color(p.ink_secondary)
        .wrap()
        .w_full(),
    )
    .child(control)
}

pub(crate) fn card(s: &State, theme: &Theme, info: &HarnessInfo) -> El {
  let p = theme.palette;

  let harness = info.name.clone();

  let text_model = s.model.settings().text_model(None, &harness);

  let fresh;

  let draft = if let Some(draft) = s.draft(&harness) {
    draft
  } else {
    fresh = Instance::new(info, text_model.as_deref());
    &fresh
  };

  let probe = s.model.harnesses().get(&harness);

  let brand = info.base.as_ref().unwrap_or(&harness);

  let configured = s
    .model
    .settings()
    .values(mikage_protocol::Scope::Global)
    .any(|(key, _)| {
      key.harness() == Some(&harness)
        && !matches!(key, SettingKey::Option { .. })
    });

  let action = if info.builtin {
    configured.then(|| {
      let harness = harness.clone();

      Button::new("instance-reset", "Reset")
        .size(ButtonSize::Sm)
        .variant(ButtonVariant::Outline)
        .build(theme)
        .on_press(move |s: &mut State| {
          s.confirming = Some((harness.clone(), ProviderAction::Reset));
        })
    })
  } else {
    let harness = harness.clone();

    Some(
      Button::new("instance-remove", "Remove")
        .size(ButtonSize::Sm)
        .variant(ButtonVariant::Danger)
        .build(theme)
        .on_press(move |s: &mut State| {
          s.confirming = Some((harness.clone(), ProviderAction::Remove));
        }),
    )
  };

  let header = row()
    .w_full()
    .px(space::SPACE_4)
    .py(space::SPACE_3)
    .gap(space::SPACE_2_5)
    .center_y()
    .child(brand::mark(theme, brand, 18.0))
    .child(
      text(info.label.clone())
        .font(TextStyle::new(16.0, 600.0).lh(24.0))
        .color(p.ink)
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .truncate_fade(),
    )
    .children(
      probe
        .and_then(|probe| probe.version.as_ref())
        .map(|version| {
          text(format!("v{version}"))
            .font(typography::CAPTION)
            .color(p.ink_tertiary)
        }),
    )
    .children(action);

  let methods = probe
    .filter(|probe| probe.status == ProbeStatus::Unauthenticated)
    .map_or_else(Vec::new, |probe| probe.auth.clone())
    .into_iter()
    .map(|method| providers::sign_in(s, theme, "instance", &harness, method));

  let status = col()
    .w_full()
    .px(space::SPACE_4)
    .py(space::SPACE_3)
    .gap(space::SPACE_1)
    .child(text("Status").font(TITLE).color(p.ink))
    .child(
      text(probe.map_or_else(
        || "Waiting for the server".to_owned(),
        providers::status,
      ))
      .key("instance-status")
      .font(typography::CAPTION)
      .color(p.ink_secondary),
    )
    .children(
      probe
        .and_then(|probe| probe.message.clone())
        .map(|message| {
          text(message)
            .font(typography::CAPTION)
            .color(p.ink_tertiary)
            .wrap()
            .w_full()
        }),
    )
    .children(methods);

  let lens = {
    let harness = harness.clone();
    lens(move |s: &mut State| s.edit_instance(&harness))
  };

  let label = {
    let lens = lens.clone();

    block(
      theme,
      "Display name",
      "Shown in the provider list and the model picker.",
      input(
        theme,
        "instance-label".into(),
        "Display name",
        &draft.label,
        &harness.to_string(),
        move |s: &mut State| &mut lens(s).label,
      ),
    )
  };

  let model = {
    let lens = lens.clone();

    block(
      theme,
      "Text generation model",
      "The model that writes titles, summaries and commit messages. Empty, \
       the harness's default applies.",
      input(
        theme,
        "instance-text-model".into(),
        "Text generation model",
        &draft.text_model,
        "Default",
        move |s: &mut State| &mut lens(s).text_model,
      ),
    )
  };

  let dirty = s.draft(&harness).is_some_and(|draft| {
    draft.error.is_some()
      || draft
        .changes(info, text_model.as_deref())
        .is_ok_and(|changes| !changes.is_empty())
  });

  let save = dirty.then(|| {
    row()
      .key("instance-save-bar")
      .w_full()
      .px(space::SPACE_4)
      .py(space::SPACE_3)
      .gap(space::SPACE_2)
      .center_y()
      .child(
        text(draft.error.clone().unwrap_or_default())
          .key("instance-error")
          .font(typography::CAPTION)
          .color(p.danger)
          .grow(1.0)
          .shrink()
          .min_w(0.0)
          .wrap(),
      )
      .child(
        Button::new("instance-discard", "Discard")
          .size(ButtonSize::Sm)
          .variant(ButtonVariant::Quiet)
          .build(theme)
          .on_press(|s: &mut State| s.discard_instance()),
      )
      .child(
        Button::new("instance-save", "Save")
          .size(ButtonSize::Sm)
          .variant(ButtonVariant::Primary)
          .build(theme)
          .on_press(|s: &mut State| s.save_instance()),
      )
  });

  col()
    .key(format!("instance-{harness}"))
    .w_full()
    .gap(space::SPACE_3)
    .child(settings::group(theme, [header, status, label]))
    .child(settings::group(
      theme,
      [
        program(theme, "instance", draft, &lens, info),
        arguments(theme, "instance", draft, &lens),
        variables(theme, "instance", draft, &lens),
        model,
      ],
    ))
    .children(save)
    .child(models(s, theme, &harness))
}

pub(crate) fn confirm(s: &State, theme: &Theme, width: f32) -> Option<El> {
  let (harness, action) = s.confirming.as_ref()?;

  let p = theme.palette;

  let label = s.label(harness);

  let (title, description, button) = match action {
    ProviderAction::Remove => (
      format!("Remove the {label} provider?"),
      "Its saved settings, including its binary path, arguments and \
       variables, are removed. Threads that used it keep their history.",
      "Remove",
    ),
    ProviderAction::Reset => (
      format!("Reset the {label} provider to its defaults?"),
      "Its label, binary path, arguments, variables and model preferences \
       return to the built-in ones.",
      "Reset",
    ),
  };

  let card = el()
    .key("instance-confirm")
    .w(480.0_f32.min(width - space::SPACE_8))
    .radius(radius::XL)
    .fill(p.surface_float)
    .elevate(&shadow::overlay(theme.dark))
    .child(
      col()
        .w_full()
        .clip_rounded(radius::XL)
        .child(
          col()
            .w_full()
            .px(space::SPACE_6)
            .py(space::SPACE_6)
            .gap(space::SPACE_2)
            .child(
              text(title)
                .font(TextStyle::new(20.0, 600.0).lh(27.5))
                .color(p.ink)
                .wrap()
                .w_full(),
            )
            .child(
              text(description)
                .font(TextStyle::new(14.0, 400.0).lh(20.0))
                .color(p.ink_secondary)
                .wrap()
                .w_full(),
            ),
        )
        .child(hairline(p.line))
        .child(
          row()
            .w_full()
            .px(space::SPACE_6)
            .py(space::SPACE_4)
            .gap(space::SPACE_2)
            .justify_end()
            .fill(p.ink.alpha(0.022))
            .child(
              Button::new("instance-confirm-cancel", "Cancel")
                .variant(ButtonVariant::Outline)
                .build(theme)
                .on_press(|s: &mut State| s.confirming = None),
            )
            .child(
              Button::new("instance-confirm-ok", button)
                .variant(ButtonVariant::Danger)
                .build(theme)
                .on_press(|s: &mut State| s.confirm_provider()),
            ),
        ),
    );

  Some(
    el()
      .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
      .center()
      .child(
        el()
          .key("instance-confirm-scrim")
          .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
          .fill(p.scrim)
          .on_press(|s: &mut State| s.confirming = None),
      )
      .child(card),
  )
}

pub(crate) fn fields<L>(
  theme: &Theme,
  prefix: &str,
  draft: &Instance,
  lens: &L,
  info: &HarnessInfo,
) -> [El; 3]
where
  L: for<'a> Fn(&'a mut State) -> &'a mut Instance + Clone + 'static,
{
  [
    program(theme, prefix, draft, lens, info),
    arguments(theme, prefix, draft, lens),
    variables(theme, prefix, draft, lens),
  ]
}

pub(crate) fn input(
  theme: &Theme,
  key: String,
  label: &str,
  edit: &TextEdit,
  placeholder: &str,
  lens: impl for<'a> Fn(&'a mut State) -> &'a mut TextEdit + 'static,
) -> El {
  let p = theme.palette;

  row()
    .w(INPUT)
    .h(32.0)
    .px(space::SPACE_2_5)
    .center_y()
    .radius(radius::MD)
    .fill(p.fill_hover)
    .focus_within_ring(0.5, -0.5, p.focus)
    .child(
      text_input(edit, typography::UI)
        .key(key)
        .label(label.to_owned())
        .placeholder(placeholder.to_owned(), p.ink_tertiary)
        .color(p.ink)
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .on_edit(lens),
    )
}

pub(crate) fn lens<L>(lens: L) -> L
where
  L: for<'a> Fn(&'a mut State) -> &'a mut Instance + Clone + 'static,
{
  lens
}

fn models(s: &State, theme: &Theme, harness: &HarnessName) -> El {
  let p = theme.palette;

  let values = s
    .catalog(harness)
    .iter()
    .find(|option| option.category.as_deref() == Some("model"))
    .map_or_else(Vec::new, |option| option.values.clone());

  let count = match values.len() {
    1 => "1 model".to_owned(),
    count => format!("{count} models"),
  };

  let rows = values.into_iter().map(|value| {
    let favorite = s.favorite(harness, &value.value);

    let shown = !s.hidden(harness, &value.value);

    let label = if favorite {
      "Remove from favorites"
    } else {
      "Add to favorites"
    };

    let star = {
      let harness = harness.clone();
      let model = value.value.clone();

      el()
        .key(format!("instance-star-{}", value.value))
        .size(24.0, 24.0)
        .center()
        .radius(radius::XS)
        .hover_fill(p.fill_hover)
        .hover_motion(Anim::INSTANT, Anim::INSTANT)
        .label(label)
        .help(label)
        .child(
          icon(
            if favorite {
              &glyph::STAR_FILLED
            } else {
              &glyph::STAR
            },
            14.0,
          )
          .color(if favorite { p.ink } else { p.ink_tertiary }),
        )
        .on_press(move |s: &mut State| {
          s.toggle_favorite(harness.clone(), model.clone());
        })
    };

    let toggle = {
      let harness = harness.clone();
      let model = value.value.clone();

      switch::switch(
        theme,
        format!("instance-shown-{}", value.value),
        shown,
        "Show in picker",
      )
      .on_press(move |s: &mut State| {
        s.toggle_hidden(harness.clone(), model.clone());
      })
    };

    row()
      .w_full()
      .px(space::SPACE_4)
      .py(space::SPACE_2)
      .gap(space::SPACE_2_5)
      .center_y()
      .child(star)
      .child(text(value.name.clone()).font(typography::UI).color(p.ink))
      .child(
        text(value.value.clone())
          .font(typography::MONO_SM)
          .color(p.ink_tertiary)
          .grow(1.0)
          .shrink()
          .min_w(0.0)
          .truncate_fade(),
      )
      .child(toggle)
  });

  let mut rows = rows.peekable();

  let empty = rows.peek().is_none().then(|| {
    text("No models reported for this provider yet.")
      .font(typography::UI)
      .color(p.ink_tertiary)
      .px(space::SPACE_4)
      .py(space::SPACE_3)
  });

  col()
    .key("instance-models")
    .w_full()
    .gap(space::SPACE_3)
    .child(
      row()
        .w_full()
        .center_y()
        .child(settings::heading(theme, "Models").grow(1.0))
        .child(
          text(count)
            .key("instance-model-count")
            .font(typography::CAPTION)
            .color(p.ink_tertiary)
            .px(space::SPACE_4),
        ),
    )
    .child(
      text(
        "Favorites sort first in the model picker, and hidden models leave \
         it. Saved on the server and shared with every connected app.",
      )
      .font(typography::CAPTION)
      .color(p.ink_secondary)
      .wrap()
      .w_full()
      .px(space::SPACE_4),
    )
    .child(settings::group(theme, rows.chain(empty)))
}

fn program<L>(
  theme: &Theme,
  prefix: &str,
  draft: &Instance,
  lens: &L,
  info: &HarnessInfo,
) -> El
where
  L: for<'a> Fn(&'a mut State) -> &'a mut Instance + Clone + 'static,
{
  let lens = lens.clone();

  block(
    theme,
    "Binary path",
    "The executable to run, a name on PATH or a path.",
    input(
      theme,
      format!("{prefix}/program"),
      "Binary path",
      &draft.program,
      if info.program.is_empty() {
        "e.g. my-agent"
      } else {
        &info.program
      },
      move |s: &mut State| &mut lens(s).program,
    ),
  )
}

fn remove(theme: &Theme, key: String) -> El {
  icon_button::icon_button(theme, key, &glyph::CROSS, 28.0, "Remove")
    .radius(radius::MD)
}

fn variables<L>(theme: &Theme, prefix: &str, draft: &Instance, lens: &L) -> El
where
  L: for<'a> Fn(&'a mut State) -> &'a mut Instance + Clone + 'static,
{
  let p = theme.palette;

  let rows = draft.variables.iter().enumerate().map(|(index, variable)| {
    let name = {
      let lens = lens.clone();

      input(
        theme,
        format!("{prefix}/variable-{index}/name"),
        "Variable name",
        &variable.name,
        "NAME",
        move |s: &mut State| &mut lens(s).variable(index).name,
      )
      .w(NAME)
    };

    let value = if variable.secret {
      let lens = lens.clone();

      row()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h(32.0)
        .px(space::SPACE_2_5)
        .center_y()
        .radius(radius::MD)
        .fill(p.fill_hover)
        .focus_within_ring(0.5, -0.5, p.focus)
        .child(
          secret_input(&variable.hidden, typography::UI)
            .key(format!("{prefix}/variable-{index}/secret"))
            .label("Secret value")
            .placeholder("Stored on the server".to_owned(), p.ink_tertiary)
            .color(p.ink)
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .on_secret_edit(move |s: &mut State| {
              &mut lens(s).variable(index).hidden
            }),
        )
    } else {
      let lens = lens.clone();

      input(
        theme,
        format!("{prefix}/variable-{index}/value"),
        "Variable value",
        &variable.value,
        "Value",
        move |s: &mut State| &mut lens(s).variable(index).value,
      )
      .grow(1.0)
      .shrink()
    };

    let secret = {
      let lens = lens.clone();

      settings::choice(
        theme,
        format!("{prefix}/variable-{index}/toggle"),
        "Secret",
        variable.secret,
      )
      .help("Keep the value out of the event log")
      .on_press(move |s: &mut State| lens(s).variable(index).toggle())
    };

    let drop = lens.clone();

    row()
      .w_full()
      .gap(space::SPACE_2)
      .center_y()
      .child(name)
      .child(value)
      .child(secret)
      .child(
        remove(theme, format!("{prefix}/variable-{index}/remove")).on_press(
          move |s: &mut State| {
            let instance = drop(s);

            if index < instance.variables.len() {
              instance.variables.remove(index);
            }
          },
        ),
      )
  });

  let push = lens.clone();

  block(
    theme,
    "Variables",
    "API keys, base URLs and other settings for the provider's process. \
     Secret values stay on the server, out of the event log.",
    col()
      .w_full()
      .gap(space::SPACE_2)
      .children(rows)
      .child(row().child(
        add(theme, format!("{prefix}/add-variable"), "Add variable").on_press(
          move |s: &mut State| push(s).variables.push(Variable::default()),
        ),
      )),
  )
}
