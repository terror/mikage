use super::*;

const DAYS: u64 = 8;

fn commit(
  s: &mut State,
  scope: mikage_protocol::Scope,
  key: SettingKey,
  current: u64,
) {
  let Some(edit) = s.days.get_mut(&(scope, key.clone())) else {
    return;
  };

  let value = key.value(edit.text.trim());

  if !key.definition().kind.accepts(&value) {
    edit.text = current.to_string();
    edit.anchor = edit.text.len();
    edit.focus = edit.text.len();
    return;
  }

  if value != SettingValue::Integer(current) {
    set(s, scope, key, Some(value));
  }
}

pub(crate) fn days(
  s: &State,
  theme: &Theme,
  scope: mikage_protocol::Scope,
  key: SettingKey,
  days: Option<u64>,
) -> El {
  let p = theme.palette;

  let definition = key.definition();

  let id = definition
    .key
    .split_once('.')
    .map_or(definition.key, |(_, id)| id);

  let next = match days {
    Some(_) => definition
      .default
      .map(|_| mikage_protocol::Kind::OFF.into()),
    None => Some(
      definition
        .default_value()
        .unwrap_or(SettingValue::Integer(DAYS)),
    ),
  };

  let toggle =
    switch::switch(theme, id.into(), days.is_some(), definition.label)
      .on_press({
        let key = key.clone();

        move |s: &mut State| {
          s.days.clear();
          set(s, scope, key.clone(), next.clone());
        }
      });

  let Some(days) = days else {
    return row()
      .gap(space::SPACE_3)
      .center_y()
      .child(text("Off").font(typography::UI).color(p.ink_tertiary))
      .child(toggle);
  };

  let edit = s
    .days
    .get(&(scope, key.clone()))
    .filter(|edit| edit.focused)
    .cloned()
    .unwrap_or_else(|| TextEdit::new(days.to_string()));

  row()
    .gap(space::SPACE_3)
    .center_y()
    .child(
      field::field(theme)
        .w(88.0)
        .gap(space::SPACE_1_5)
        .on_focus_within_change({
          let key = key.clone();

          move |s: &mut State, focused: bool, _: &mut Tx| {
            if !focused {
              commit(s, scope, key.clone(), days);
            }
          }
        })
        .child(
          text_input(&edit, typography::UI)
            .single_line()
            .key(format!("{id}-days"))
            .label("Days")
            .color(p.ink)
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .on_edit({
              let key = key.clone();

              move |s: &mut State| {
                let id = (scope, key.clone());

                if s.days.get(&id).is_some_and(|edit| !edit.focused) {
                  s.days.clear();
                }

                s.days.entry(id, || TextEdit::new(days.to_string()))
              }
            })
            .on_submit(move |s: &mut State, _: &mut Tx| {
              commit(s, scope, key.clone(), days);
            }),
        )
        .child(text("days").font(typography::UI).color(p.ink_tertiary)),
    )
    .child(toggle)
}

fn set(
  s: &mut State,
  scope: mikage_protocol::Scope,
  key: SettingKey,
  value: Option<SettingValue>,
) {
  s.configure_settings(vec![mikage_protocol::Change { key, scope, value }]);
}
