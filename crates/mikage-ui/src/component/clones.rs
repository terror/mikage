use super::*;

pub(crate) fn clones(s: &State, theme: &Theme) -> Vec<El> {
  s.model
    .clones()
    .iter()
    .enumerate()
    .map(|(index, (id, clone))| {
      let id = *id;

      let (glyph, notice, action) = match &clone.state {
        CloneState::Cloning { percent, stage } => (
          banner::breathing(theme),
          [
            Some(format!("Cloning {}", clone.name())),
            Some(stage_name(*stage).to_owned()),
            percent.map(|percent| format!("{percent}%")),
          ]
          .into_iter()
          .flatten()
          .collect::<Vec<String>>()
          .join(" \u{b7} "),
          "Cancel",
        ),
        CloneState::Failed { message } => (
          icon(&glyph::CROSS, 12.0).color(theme.palette.danger),
          format!(
            "Failed to clone {}: {}",
            clone.name(),
            message
              .lines()
              .flat_map(|line| {
                line.trim().trim_start_matches("fatal: ").split_whitespace()
              })
              .collect::<Vec<&str>>()
              .join(" "),
          ),
          "Dismiss",
        ),
      };

      banner::pill(
        theme,
        format!("clone-{index}"),
        glyph,
        notice,
        Button::new(format!("clone-{index}-cancel"), action)
          .size(ButtonSize::Sm)
          .build(theme)
          .on_press(move |s: &mut State| {
            s.run(Command::CancelClone { clone: id });
          }),
      )
    })
    .chain(s.cloned.iter().enumerate().map(|(index, project)| {
      let project = *project;

      banner::pill(
        theme,
        format!("cloned-{index}"),
        icon(&glyph::CHECK, 12.0).color(theme.palette.ink_secondary),
        format!("Cloned {}", s.project_name(project)),
        row()
          .gap(space::SPACE_1)
          .child(
            Button::new(format!("cloned-{index}-dismiss"), "Dismiss")
              .size(ButtonSize::Sm)
              .build(theme)
              .on_press(move |s: &mut State| {
                s.cloned.retain(|cloned| *cloned != project);
              }),
          )
          .child(
            Button::new(format!("cloned-{index}-open"), "Open project")
              .size(ButtonSize::Sm)
              .build(theme)
              .on_press(move |s: &mut State| {
                s.select(Selection::Project(project));
              }),
          ),
      )
    }))
    .collect()
}

fn stage_name(stage: CloneStage) -> &'static str {
  match stage {
    CloneStage::CheckingOut => "Checking out files",
    CloneStage::Connecting => "Connecting",
    CloneStage::Counting => "Counting objects",
    CloneStage::Receiving => "Receiving objects",
    CloneStage::Resolving => "Resolving deltas",
  }
}
