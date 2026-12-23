use super::*;

const WIDTH: f32 = 560.0;

fn agent(
  s: &State,
  theme: &Theme,
  info: &HarnessInfo,
  readiness: Readiness,
) -> El {
  let p = theme.palette;

  let name = &info.name;

  let key = format!("agent-{name}");

  let probe = s.model.harnesses().get(name);

  let caption = |caption: String, color: Color| {
    text(caption.clone())
      .font(typography::CAPTION)
      .color(color)
      .truncate_fade()
      .help(caption)
  };

  let (detail, trailing) = match readiness {
    Readiness::Attention => (
      probe.map(|probe| {
        caption(
          probe
            .message
            .clone()
            .unwrap_or_else(|| providers::status(probe)),
          p.ink_secondary,
        )
      }),
      vec![
        Button::new(format!("{key}-details"), "Details")
          .size(ButtonSize::Sm)
          .variant(ButtonVariant::Outline)
          .build(theme)
          .on_press(|s: &mut State| {
            s.modal = Some(Modal::Settings(Pane::Providers));
          }),
      ],
    ),
    Readiness::Checking => (
      None,
      vec![caption("Checking\u{2026}".into(), p.ink_tertiary)],
    ),
    Readiness::Missing => (
      Some(caption(
        format!("`{}` is not on your PATH", info.program),
        p.ink_secondary,
      )),
      Vec::new(),
    ),
    Readiness::Ready => (
      probe
        .and_then(|probe| probe.account.clone())
        .map(|account| caption(account, p.ink_secondary)),
      vec![
        row()
          .gap(space::SPACE_1_5)
          .center_y()
          .child(icon(&glyph::CHECK, 12.0).color(p.ink_secondary))
          .child(caption("Ready".into(), p.ink_secondary)),
      ],
    ),
    Readiness::SignedOut => {
      let auth = probe.map_or(&[][..], |probe| probe.auth.as_slice());

      let agent = auth.iter().find(|method| method.kind == AuthKind::Agent);

      let terminal = auth.iter().find_map(|method| match &method.kind {
        AuthKind::Agent => None,
        AuthKind::Terminal { command } => Some(command),
      });

      let detail = match (agent, terminal) {
        (None, Some(command)) => format!("Run `{command}` in a terminal"),
        (Some(_), _) | (None, None) => "Not signed in".into(),
      };

      (
        Some(caption(detail, p.ink_secondary)),
        agent
          .map(|method| {
            let harness = name.clone();

            let method = method.id.clone();

            Button::new(format!("{key}-sign-in"), "Sign in")
              .size(ButtonSize::Sm)
              .variant(ButtonVariant::Outline)
              .build(theme)
              .on_press(move |s: &mut State| {
                s.sign_in(harness.clone(), method.clone());
              })
          })
          .into_iter()
          .collect(),
      )
    }
  };

  line(
    theme,
    key,
    brand::mark(theme, name, 18.0),
    &info.label,
    detail,
  )
  .children(trailing)
}

fn agents(s: &State) -> Vec<(&HarnessInfo, Readiness)> {
  let mut agents = s
    .harnesses
    .iter()
    .filter(|info| info.enabled)
    .filter_map(|info| {
      Some((info, Readiness::of(s.model.harnesses().get(&info.name))?))
    })
    .collect::<Vec<(&HarnessInfo, Readiness)>>();

  agents.sort_by_key(|(_, readiness)| readiness.rank());

  agents
}

fn line(
  theme: &Theme,
  key: String,
  leading: El,
  name: &str,
  detail: Option<El>,
) -> El {
  row()
    .key(key)
    .w_full()
    .min_h(40.0)
    .px(space::SPACE_3)
    .gap(space::SPACE_3)
    .center_y()
    .radius(radius::MD)
    .child(el().size(18.0, 18.0).center().child(leading))
    .child(
      text(name.to_owned())
        .font(typography::ROW_STRONG)
        .color(theme.palette.ink),
    )
    .child(
      row()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .children(detail.map(|detail| detail.shrink().min_w(0.0))),
    )
}

fn section(theme: &Theme, label: &str, action: Option<El>, body: El) -> El {
  col()
    .w_full()
    .child(
      row()
        .w_full()
        .min_h(28.0)
        .px(space::SPACE_3)
        .center_y()
        .child(
          text(label.to_owned())
            .font(typography::LABEL)
            .color(theme.palette.ink_tertiary),
        )
        .child(el().grow(1.0))
        .children(action),
    )
    .child(body)
}

fn summary(agents: &[Readiness]) -> Option<(&'static str, String)> {
  let ready = agents
    .iter()
    .filter(|readiness| **readiness == Readiness::Ready)
    .count();

  match ready {
    0 if agents.is_empty() => None,
    0 if agents.contains(&Readiness::Checking) => {
      Some(("Looking for your agents\u{2026}", String::new()))
    }
    0 => Some(("Set up your agents.", " Install one or sign in.".into())),
    1 => Some(("You're set.", " 1 agent ready.".into())),
    _ => Some(("You're set.", format!(" {ready} agents ready."))),
  }
}

pub(crate) fn welcome(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let agents = agents(s);

  let summary = summary(
    &agents
      .iter()
      .map(|(_, readiness)| *readiness)
      .collect::<Vec<Readiness>>(),
  );

  let (found, missing) = agents
    .into_iter()
    .partition::<Vec<(&HarnessInfo, Readiness)>, _>(|(_, readiness)| {
      *readiness != Readiness::Missing
    });

  let expanded = found.is_empty() || s.uninstalled == Visibility::Shown;

  let more = (!missing.is_empty()).then(|| {
    let label = row()
      .key("agents-more")
      .w_full()
      .min_h(32.0)
      .px(space::SPACE_3)
      .gap(space::SPACE_1_5)
      .center_y()
      .radius(radius::MD)
      .child(
        text(format!("{} not installed", missing.len()))
          .font(typography::CAPTION)
          .color(p.ink_tertiary),
      );

    if found.is_empty() {
      return label;
    }

    label
      .hover_fill(p.fill_hover)
      .press_fill(p.fill_press)
      .child(
        icon(&glyph::CHEVRON, 12.0)
          .color(p.ink_tertiary)
          .rotate(if expanded { FRAC_PI_2 } else { 0.0 }),
      )
      .on_press(|s: &mut State| s.uninstalled = s.uninstalled.toggle())
  });

  let listed = (!found.is_empty() || !missing.is_empty()).then(|| {
    section(
      theme,
      "Agents",
      Some(
        Button::new("agents-refresh", "Refresh")
          .size(ButtonSize::Sm)
          .variant(ButtonVariant::Ghost)
          .build(theme)
          .on_press(|s: &mut State| s.probe(None)),
      ),
      col()
        .key("agents")
        .w_full()
        .children(
          found
            .into_iter()
            .map(|(info, readiness)| agent(s, theme, info, readiness)),
        )
        .children(more)
        .children(
          missing
            .into_iter()
            .filter(|_| expanded)
            .map(|(info, readiness)| agent(s, theme, info, readiness)),
        ),
    )
  });

  let sources = col()
    .w_full()
    .child(
      text(
        "mikage runs coding agents in your projects. \
         Each thread gets its own worktree.",
      )
      .font(typography::CAPTION)
      .color(p.ink_secondary)
      .wrap()
      .w_full()
      .px(space::SPACE_3)
      .pb(space::SPACE_2),
    )
    .children(ProjectSource::ALL.into_iter().enumerate().map(
      |(index, source)| {
        line(
          theme,
          format!("welcome-source-{index}"),
          icon(source.glyph(), 16.0).color(p.ink_secondary),
          source.name(),
          Some(
            text(source.detail())
              .font(typography::CAPTION)
              .color(p.ink_secondary)
              .truncate_fade(),
          ),
        )
        .hover_fill(p.fill_hover)
        .press_fill(p.fill_press)
        .label(source.name())
        .child(icon(&glyph::CHEVRON, 12.0).color(p.ink_tertiary))
        .on_press(move |s: &mut State, tx: &mut Tx| source.open(s, tx))
      },
    ))
    .child(
      row().w_full().px(space::SPACE_1).pt(space::SPACE_2).child(
        Button::new("start-scratch", "Start without a project")
          .variant(ButtonVariant::Quiet)
          .keys(s.keymap.keys(Action::NewScratchThread))
          .build(theme)
          .on_press(|s: &mut State| s.start_scratch()),
      ),
    );

  col()
    .w_full()
    .grow(1.0)
    .shrink()
    .min_h(0.0)
    .scroll(ScrollSpec::default())
    .child(
      col()
        .w_full()
        .px(space::SPACE_6)
        .py(space::SPACE_10)
        .items_center()
        .child(
          col()
            .key("empty")
            .w_full()
            .max_w(WIDTH)
            .gap(space::SPACE_8)
            .child(
              col()
                .w_full()
                .px(space::SPACE_3)
                .child(logo::logo(48.0, p.ink_strong, p.bg_page, p.logo_cheek))
                .child(
                  text("Point me at a folder.")
                    .font(typography::DISPLAY)
                    .color(p.ink_strong)
                    .mt(space::SPACE_5),
                )
                .children(summary.map(|(lead, rest)| {
                  row()
                    .key("agents-summary")
                    .w_full()
                    .flex_wrap()
                    .mt(space::SPACE_1)
                    .child(text(lead).font(typography::BODY).color(p.ink))
                    .child(
                      text(rest).font(typography::BODY).color(p.ink_secondary),
                    )
                })),
            )
            .children(listed)
            .child(section(theme, "Projects", None, sources)),
        ),
    )
}
