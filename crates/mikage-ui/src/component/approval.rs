use super::*;

pub(crate) fn approval(
  s: &State,
  theme: &Theme,
  id: ApprovalId,
  approval: &Approval,
  now: i64,
) -> El {
  let p = theme.palette;

  let pending = s
    .model
    .pending_approvals()
    .filter(|(_, other)| {
      s.model
        .sessions()
        .get(&other.session)
        .map(|session| session.thread)
        == s
          .model
          .sessions()
          .get(&approval.session)
          .map(|session| session.thread)
    })
    .map(|(other, _)| *other)
    .collect::<Vec<ApprovalId>>();

  let mut meta = Vec::new();

  if pending.len() > 1 {
    let position = pending.iter().position(|other| *other == id).unwrap_or(0);
    meta.push((
      format!("{} of {}", position + 1, pending.len()),
      typography::MONO_SM,
    ));
  }

  if let Some(session) = s.model.sessions().get(&approval.session) {
    meta.push((session.harness.to_string(), typography::CAPTION));
  }

  if let Some(asked) = s.asked.get(&id) {
    meta.push((Elapsed::between(*asked, now).clock(), typography::MONO_SM));
  }

  let mut actions = row()
    .w_full()
    .justify_end()
    .center_y()
    .gap(space::SPACE_2)
    .child(more(theme, id, approval));

  let choices = approval
    .options
    .iter()
    .all(|option| option.kind == ApprovalOptionKind::Other);

  if choices {
    for option in &approval.options {
      actions = actions.child(option_button(
        id,
        option,
        ButtonVariant::Outline,
        &[],
        theme,
      ));
    }
  }

  if approval.input {
    actions = actions.child(
      Button::new(format!("approval-{id}-answer"), "Answer")
        .variant(ButtonVariant::Primary)
        .keys(&["↩"])
        .build(theme)
        .on_press(|s: &mut State| s.submit(false)),
    );
  }

  for (kind, variant, keys) in [
    (
      ApprovalOptionKind::RejectOnce,
      ButtonVariant::Ghost,
      ["⌘", "⌫"].as_slice(),
    ),
    (
      ApprovalOptionKind::AllowAlways,
      ButtonVariant::Outline,
      ["⌘", "↩"].as_slice(),
    ),
    (
      ApprovalOptionKind::AllowOnce,
      ButtonVariant::Primary,
      ["↩"].as_slice(),
    ),
  ] {
    for option in approval.options.iter().filter(|option| option.kind == kind) {
      actions = actions.child(option_button(id, option, variant, keys, theme));
    }
  }

  let meta = meta
    .into_iter()
    .enumerate()
    .flat_map(|(index, (part, font))| {
      let separator = (index > 0)
        .then(|| text(" · ").font(typography::CAPTION).color(p.ink_tertiary));

      separator
        .into_iter()
        .chain([text(part).font(font).color(p.ink_tertiary)])
    });

  col()
    .key(format!("approval-{id}"))
    .w_full()
    .padding(space::SPACE_4)
    .gap(space::SPACE_3)
    .child(
      el()
        .pin(Some(0.0), Some(0.0), Some(0.0), None)
        .h(space::SPACE_6)
        .corners([radius::XXL, radius::XXL, 0.0, 0.0])
        .fill(p.blush_wash)
        .mask_linear(PI, [(0.0, 1.0), (1.0, 0.0)]),
    )
    .child(
      row()
        .w_full()
        .gap(space::SPACE_2)
        .child(
          el()
            .h(22.0)
            .center()
            .child(status_glyph::status_glyph(theme, Status::NeedsYou)),
        )
        .child(
          text(approval.title.clone())
            .font(typography::TITLE)
            .color(p.ink_strong)
            .wrap()
            .grow(1.0)
            .shrink()
            .min_w(0.0),
        )
        .child(row().h(22.0).center_y().children(meta)),
    )
    .children(approval.input.then(|| answer(s, theme)))
    .child(actions)
}

fn answer(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let field = text_input(&s.composer, typography::BODY)
    .key("composer")
    .label("Answer")
    .placeholder("Type your answer", p.ink_tertiary)
    .color(p.ink)
    .w_full()
    .on_edit(|s: &mut State| &mut s.composer)
    .on_submit(|s: &mut State, _| s.submit(false));

  el()
    .w_full()
    .px(space::SPACE_1)
    .child(auto_grow(field, 1, 6))
}

fn more(theme: &Theme, id: ApprovalId, approval: &Approval) -> El {
  let key = format!("approval-{id}-more");

  let mut menu = PopupMenu::new();

  let mut responses = HashMap::new();

  let choices = approval
    .options
    .iter()
    .all(|option| option.kind == ApprovalOptionKind::Other);

  for option in approval.options.iter().filter(|option| {
    option.kind == ApprovalOptionKind::RejectAlways
      || (option.kind == ApprovalOptionKind::Other && !choices)
  }) {
    menu = menu.item(PopupItem::new(option.id.clone(), &option.name));
    responses.insert(
      option.id.clone(),
      ApprovalResponse::Selected {
        option: option.id.clone(),
      },
    );
  }

  menu = menu.item(PopupItem::new("decline", "Decline"));
  responses.insert("decline".to_owned(), ApprovalResponse::Declined);

  let anchor = key.clone();

  icon_button::icon_button(theme, key, &glyph::MORE, 28.0, "More options")
    .on_press(move |_: &mut State, tx: &mut Tx| {
      let responses = responses.clone();

      tx.popup_menu(
        menu.clone(),
        anchor.as_str(),
        move |s: &mut State, picked, _| {
          if let Some(response) =
            picked.and_then(|picked| responses.get(picked))
          {
            s.resolve(id, response.clone());
          }
        },
      );
    })
}

fn option_button(
  id: ApprovalId,
  option: &ApprovalOption,
  variant: ButtonVariant,
  keys: &'static [&'static str],
  theme: &Theme,
) -> El {
  let response = ApprovalResponse::Selected {
    option: option.id.clone(),
  };

  Button::new(format!("approval-{id}-{}", option.id), &option.name)
    .variant(variant)
    .keys(keys)
    .build(theme)
    .on_press(move |s: &mut State| s.resolve(id, response.clone()))
}
