use super::*;

pub(crate) fn approval(
  s: &State,
  theme: &Theme,
  id: ApprovalId,
  approval: &Approval,
) -> El {
  let p = theme.palette;

  let pending = s
    .model
    .pending_approvals()
    .filter(|(_, other)| other.session == approval.session)
    .map(|(other, _)| other)
    .collect::<Vec<ApprovalId>>();

  let count = (pending.len() > 1).then(|| {
    let position = pending.iter().position(|other| *other == id).unwrap_or(0);

    text(format!("{} of {}", position + 1, pending.len()))
      .font(typography::MONO_SM)
      .color(p.ink_tertiary)
  });

  let subject = subject(s, approval).map(|subject| {
    transcript::well(theme, format!("approval-{id}/subject"), subject)
  });

  let hint = (approval.detail.kind == ToolKind::Execute).then(|| {
    text("This command requires approval")
      .font(typography::CAPTION)
      .color(p.ink_tertiary)
  });

  let decline = approval
    .options
    .iter()
    .find(|option| option.kind == ApprovalOptionKind::RejectOnce)
    .map_or(ApprovalResponse::Declined, |option| {
      ApprovalResponse::Selected {
        option: option.id.clone(),
      }
    });

  let approve = approval
    .options
    .iter()
    .find(|option| option.kind == ApprovalOptionKind::AllowOnce)
    .map(|option| {
      let response = ApprovalResponse::Selected {
        option: option.id.clone(),
      };

      Button::new(format!("approval-{id}-{}", option.id), "Approve")
        .variant(ButtonVariant::Primary)
        .keys(&["↩"])
        .build(theme)
        .on_press(move |s: &mut State| s.resolve(id, response.clone()))
    });

  col()
    .key(format!("approval-{id}"))
    .w_full()
    .px(space::SPACE_4)
    .py(space::SPACE_3)
    .gap(space::SPACE_2_5)
    .radius(radius::LG)
    .border(1.0, p.line)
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
          text(heading(approval))
            .font(typography::UI_STRONG)
            .color(p.ink_strong)
            .wrap()
            .grow(1.0)
            .shrink()
            .min_w(0.0),
        )
        .children(count.map(|count| row().h(22.0).center_y().child(count))),
    )
    .children(subject)
    .children(hint)
    .child(
      row()
        .w_full()
        .justify_end()
        .center_y()
        .gap(space::SPACE_2)
        .child(
          Button::new(format!("approval-{id}-decline"), "Decline")
            .variant(ButtonVariant::Outline)
            .keys(&["⌘", "⌫"])
            .build(theme)
            .on_press(move |s: &mut State| s.resolve(id, decline.clone())),
        )
        .children(approve)
        .child(more(theme, id, approval)),
    )
}

pub(crate) fn asked(
  theme: &Theme,
  id: ApprovalId,
  approval: &Approval,
) -> Option<El> {
  let p = theme.palette;

  let answer = match &approval.state {
    ApprovalState::Expired { .. }
    | ApprovalState::Resolved {
      response: ApprovalResponse::Declined,
    } => return None,
    ApprovalState::Pending => None,
    ApprovalState::Resolved {
      response: ApprovalResponse::Answered { text },
    } => Some(text.clone()),
    ApprovalState::Resolved {
      response: ApprovalResponse::Selected { option },
    } => Some(
      approval
        .options
        .iter()
        .find(|candidate| candidate.id == *option)
        .map_or_else(|| option.clone(), |candidate| candidate.name.clone()),
    ),
  };

  let row = row()
    .key(format!("approval-{id}/asked"))
    .matched(format!("approval-{id}/asked"))
    .matched_crop()
    .w_full()
    .h(work::ROW)
    .gap(space::SPACE_2)
    .center_y()
    .child(icon(&glyph::MESSAGE, 14.0).color(p.ink_tertiary));

  Some(match answer {
    None => row.child(
      text("Input requested")
        .font(typography::UI)
        .color(p.ink_secondary),
    ),
    Some(answer) => row
      .child(
        text(line::flatten(&approval.title))
          .font(typography::UI)
          .color(p.ink_secondary)
          .truncate_fade()
          .shrink()
          .min_w(0.0),
      )
      .child(
        text(line::flatten(&answer))
          .font(typography::UI)
          .color(p.ink)
          .truncate_fade()
          .shrink()
          .min_w(0.0),
      ),
  })
}

fn heading(approval: &Approval) -> String {
  match approval.detail.kind {
    ToolKind::Delete | ToolKind::Edit | ToolKind::Move => {
      "File change approval".into()
    }
    ToolKind::Execute => "Command approval".into(),
    ToolKind::Read => "File read approval".into(),
    ToolKind::Fetch | ToolKind::Other | ToolKind::Search | ToolKind::Think => {
      approval.title.clone()
    }
  }
}

fn more(theme: &Theme, id: ApprovalId, approval: &Approval) -> El {
  let key = format!("approval-{id}-more");

  let mut menu = PopupMenu::new().item(PopupItem::new("cancel", "Cancel"));

  let mut responses =
    HashMap::from([("cancel".to_owned(), ApprovalResponse::Declined)]);

  for option in &approval.options {
    let item = match option.kind {
      ApprovalOptionKind::AllowAlways => {
        PopupItem::new(option.id.clone(), "Always allow this session")
          .key_equivalent("mod+enter".parse::<Shortcut>().unwrap())
      }
      ApprovalOptionKind::Other | ApprovalOptionKind::RejectAlways => {
        PopupItem::new(option.id.clone(), &option.name)
      }
      ApprovalOptionKind::AllowOnce | ApprovalOptionKind::RejectOnce => {
        continue;
      }
    };

    menu = menu.item(item);

    responses.insert(
      option.id.clone(),
      ApprovalResponse::Selected {
        option: option.id.clone(),
      },
    );
  }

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

pub(crate) fn question(
  s: &State,
  theme: &Theme,
  id: ApprovalId,
  approval: &Approval,
  field: bool,
) -> El {
  let p = theme.palette;

  let key = format!("question-{id}/collapsed");

  let collapsed = s.expanded.contains(&key);

  let header = row()
    .key(format!("question-{id}/header"))
    .w_full()
    .h(32.0)
    .px(space::SPACE_3)
    .gap(space::SPACE_2)
    .center_y()
    .radius(radius::MD)
    .hover_fill(p.fill_hover)
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .label(if collapsed {
      "Show the question and its options"
    } else {
      "Hide the question and its options"
    })
    .child(
      text(if collapsed {
        format!("Question · {}", line::flatten(&approval.title))
      } else {
        "Question".to_owned()
      })
      .font(typography::UI)
      .color(p.ink_secondary)
      .truncate_fade()
      .grow(1.0)
      .shrink()
      .min_w(0.0),
    )
    .child(
      icon(
        if collapsed {
          &glyph::CHEVRON_UP
        } else {
          &glyph::CHEVRON_DOWN
        },
        14.0,
      )
      .color(p.ink_tertiary),
    )
    .on_press(move |s: &mut State| s.toggle(&key));

  let body = (!collapsed).then(|| {
    col()
      .w_full()
      .px(space::SPACE_3)
      .pb(space::SPACE_2)
      .gap(space::SPACE_1)
      .child(
        text(approval.title.clone())
          .font(typography::BODY)
          .color(p.ink)
          .wrap()
          .w_full()
          .pb(space::SPACE_1),
      )
      .children(approval.options.iter().enumerate().map(|(index, option)| {
        let keys = (index < 9)
          .then(|| keycap::keycap(theme, &["⌥", &(index + 1).to_string()]));

        row()
          .key(format!("question-{id}/option-{index}"))
          .w_full()
          .h(32.0)
          .mx(-space::SPACE_2)
          .px(space::SPACE_2)
          .gap(space::SPACE_2_5)
          .center_y()
          .radius(radius::MD)
          .hover_fill(p.fill_hover)
          .press_fill(p.fill_press)
          .hover_motion(Anim::INSTANT, Anim::INSTANT)
          .label(option.name.clone())
          .child(
            el()
              .size(16.0, 16.0)
              .radius(radius::FULL)
              .border(1.5, p.line_strong),
          )
          .child(
            text(option.name.clone())
              .font(typography::BODY)
              .color(p.ink)
              .truncate_fade()
              .grow(1.0)
              .shrink()
              .min_w(0.0),
          )
          .children(keys)
          .on_press(move |s: &mut State| {
            s.pick(index);
          })
      }))
      .children((field && approval.input).then(|| answer(s, theme, id)))
  });

  col()
    .key(format!("question-{id}"))
    .w_full()
    .padding(space::SPACE_1)
    .child(header)
    .children(body)
}

fn answer(s: &State, theme: &Theme, id: ApprovalId) -> El {
  let p = theme.palette;

  let field = text_input(&s.composed().text, typography::BODY)
    .key("composer")
    .label("Answer")
    .placeholder("Type your answer", p.ink_tertiary)
    .color(p.ink)
    .w_full()
    .on_edit(|s: &mut State| &mut s.composed_mut().text)
    .on_submit(|s: &mut State, _| s.submit(false));

  col()
    .w_full()
    .gap(space::SPACE_2)
    .pt(space::SPACE_2)
    .child(auto_grow(field, 1, 6))
    .child(
      row().w_full().justify_end().child(
        Button::new(format!("question-{id}/submit"), "Submit")
          .variant(ButtonVariant::Primary)
          .keys(&["↩"])
          .build(theme)
          .on_press(|s: &mut State| s.submit(false)),
      ),
    )
}

fn subject(s: &State, approval: &Approval) -> Option<String> {
  let detail = &approval.detail;

  let thread = s
    .model
    .sessions()
    .get(&approval.session)
    .map(|session| session.thread);

  match detail.kind {
    ToolKind::Delete | ToolKind::Edit | ToolKind::Move | ToolKind::Read => {
      Some(if detail.locations.is_empty() {
        approval.title.clone()
      } else {
        detail
          .locations
          .iter()
          .map(|path| s.relative(thread, path).to_string())
          .collect::<Vec<String>>()
          .join("\n")
      })
    }
    ToolKind::Execute => Some(Detail::command(
      detail
        .input
        .as_deref()
        .and_then(|input| serde_json::from_str::<Value>(input).ok())
        .as_ref(),
      &approval.title,
    )),
    ToolKind::Fetch | ToolKind::Other | ToolKind::Search | ToolKind::Think => {
      None
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn subject_in_inbox() {
    let mut state = State::new();

    scene::inbox(&mut state);

    let (_, approval) = state.model.pending_approvals().next().unwrap();

    let thread = state.model.sessions()[&approval.session].thread;

    let approval = Approval {
      detail: ToolDetail {
        kind: ToolKind::Edit,
        locations: vec![state.model.threads()[&thread].worktree.join("foo")],
        ..ToolDetail::default()
      },
      ..approval.clone()
    };

    assert_eq!(subject(&state, &approval), Some("foo".into()));
  }
}
