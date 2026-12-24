use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MenuBar(Vec<(Menu, Vec<MenuRow>)>);

impl MenuBar {
  pub(crate) fn items(&self) -> Vec<MenuItem<State>> {
    self
      .0
      .iter()
      .flat_map(|(menu, rows)| {
        rows.iter().enumerate().flat_map(|(index, row)| {
          let separated = match index.checked_sub(1) {
            Some(previous) => rows[previous].section != row.section,
            None => *menu == Menu::App,
          };

          separated
            .then(MenuItem::separator)
            .into_iter()
            .chain([row.item()])
            .map(|item| menu.place(item))
        })
      })
      .collect()
  }

  pub(crate) fn of(s: &State) -> Self {
    Self(
      Menu::ALL
        .into_iter()
        .map(|menu| {
          let mut rows = Action::ALL
            .into_iter()
            .filter_map(|action| {
              let (place, section) = action.menu()?;

              (place == menu).then(|| MenuRow::new(action, section, s))
            })
            .collect::<Vec<MenuRow>>();

          rows.sort_by_key(|row| row.section);

          (menu, rows)
        })
        .collect(),
    )
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc};

  fn lines(rows: &[MenuRow], indent: &str) -> Vec<String> {
    rows
      .iter()
      .enumerate()
      .flat_map(|(index, row)| {
        let separated = index > 0 && rows[index - 1].section != row.section;

        let keys = row
          .chord
          .map_or_default(|chord| format!("  {}", chord.keys().concat()));

        let line = if row.enabled {
          format!("{indent}{}{keys}", row.title)
        } else {
          format!("{indent}({}){keys}", row.title)
        };

        separated
          .then(|| format!("{indent}-"))
          .into_iter()
          .chain([line])
          .chain(lines(&row.children, &format!("{indent}  ")))
      })
      .collect()
  }

  #[test]
  fn model() {
    #[track_caller]
    fn case(scene: fn(&mut State), expected: &str) {
      let mut state = State::new();

      scene(&mut state);

      let actual = MenuBar::of(&state)
        .0
        .iter()
        .flat_map(|(menu, rows)| {
          iter::once(menu.name().to_owned()).chain(lines(rows, "  "))
        })
        .collect::<Vec<String>>()
        .join("\n");

      assert_eq!(actual, expected.trim_end());
    }

    case(
      scene::demo,
      indoc! {"
        mikage
          (Check for updates)
          -
          Settings…  ⌘,
        File
          New thread in mikage  ⌘N
          New thread in...
          New thread without a project  ⌥⌘N
          -
          Add project  ⌘O
          -
          (Remove project)
        View
          Toggle sidebar  ⌘B
          Scope sidebar to a project
          Ungroup sidebar threads
          -
          Toggle thread details
          Toggle diff panel  ⌘D
          Toggle terminal  ⌘J
          -
          Search  ⌘K
          -
          Go back  ⌘[
          (Go forward)  ⌘]
          Previous thread  ⇧⌘[
          Next thread  ⇧⌘]
          -
          Go to what needs you  ⇧⌘A
          Open inbox  ⌘I
          Open scheduled tasks
          Open usage  ⌘U
          -
          Change appearance  ⌥⇧⌘A
          Change theme  ⌥⌘A
          -
          (Actual size)  ⌘0
          Zoom in  ⌘=
          Zoom out  ⌘-
        Thread
          (Retry failed run)  ⌘R
          Fork from last response
          -
          Find in thread  ⌘F
          Go to file  ⌘P
          Previous turn
          (Next turn)
          -
          Rename thread  F2
          Pin thread  ⇧⌘P
          Settle thread  ⇧⌘S
          Snooze thread
          (Wake thread)
          (Mark unread)
          -
          Copy thread  ⇧⌘C
          Copy link
          Copy other
            Thread ID
            Branch
            Path
          (Open in editor)
          -
          (Archive thread)
          (Delete thread)
        Help
          Open documentation
          Open keyboard shortcuts
      "},
    );

    case(
      |state| {
        scene::demo(state);

        state.overlays.open(Modal::Settings(Pane::General));
      },
      indoc! {"
        mikage
          (Check for updates)
          -
          Settings…  ⌘,
        File
          (New thread in mikage)  ⌘N
          (New thread in...)
          (New thread without a project)  ⌥⌘N
          -
          Add project  ⌘O
          -
          (Remove project)
        View
          (Toggle sidebar)  ⌘B
          (Scope sidebar to a project)
          (Ungroup sidebar threads)
          -
          (Toggle thread details)
          (Toggle diff panel)  ⌘D
          (Toggle terminal)  ⌘J
          -
          Search  ⌘K
          -
          (Go back)  ⌘[
          (Go forward)  ⌘]
          (Previous thread)  ⇧⌘[
          (Next thread)  ⇧⌘]
          -
          (Go to what needs you)  ⇧⌘A
          (Open inbox)  ⌘I
          Open scheduled tasks
          Open usage  ⌘U
          -
          Change appearance  ⌥⇧⌘A
          Change theme  ⌥⌘A
          -
          (Actual size)  ⌘0
          Zoom in  ⌘=
          Zoom out  ⌘-
        Thread
          (Retry failed run)  ⌘R
          (Fork from last response)
          -
          (Find in thread)  ⌘F
          (Go to file)  ⌘P
          (Previous turn)
          (Next turn)
          -
          (Rename thread)  F2
          (Pin thread)  ⇧⌘P
          (Settle thread)  ⇧⌘S
          (Snooze thread)
          (Wake thread)
          (Mark unread)
          -
          (Copy thread)  ⇧⌘C
          (Copy link)
          (Copy other)
            (Thread ID)
            (Branch)
            (Path)
          (Open in editor)
          -
          (Archive thread)
          (Delete thread)
        Help
          Open documentation
          Open keyboard shortcuts
      "},
    );
  }

  #[test]
  fn shortcuts() {
    let mut state = State::new();

    scene::demo(&mut state);

    for row in MenuBar::of(&state).0.iter().flat_map(|(_, rows)| rows) {
      if let Some(chord) = row.chord.filter(|_| row.enabled) {
        TestApp::scene(scene::demo)
          .update(|s, _| s.connection = Connection::Pending)
          .takes(chord.key.key(), chord.mods())
          .update(|s, _| s.error = None);
      }
    }

    TestApp::scene(scene::demo).update(|s, tx| {
      s.overlays.dialog = Some(Dialog::Confirm(Confirm::DeleteThreads(vec![
        s.thread().unwrap(),
      ])));

      assert!(!Action::ToggleSidebar.pick(s, tx));

      s.close_top();

      assert!(Action::ToggleSidebar.pick(s, tx));
    });
  }
}
