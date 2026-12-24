use super::*;

macro_rules! forms {
  ($($form:ident in $dialog:ident,)+) => {
    $(
      impl DialogForm for $form {
        fn of(dialog: &mut Dialog) -> Option<&mut Self> {
          let Dialog::$dialog(form) = dialog else {
            return None;
          };

          Some(form)
        }
      }
    )+
  };
}

pub(crate) trait DialogForm {
  fn of(dialog: &mut Dialog) -> Option<&mut Self>;
}

forms! {
  AddProject in AddProject,
  AddProvider in AddProvider,
  CommitDialog in Commit,
  McpForm in McpServer,
  SnoozeForm in Snooze,
}
