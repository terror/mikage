use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Linked {
  Placed(usize),
  Waiting(LinkedPrompt),
}

impl Linked {
  pub(crate) fn text(&self) -> String {
    match self {
      Self::Placed(0) => {
        "Prompt added from a link. Read it before you send.".into()
      }
      Self::Placed(hidden) => format!(
        "Prompt added from a link. It had {hidden} hidden {}, which mikage \
         removed: it may be malicious. Read it before you send.",
        if *hidden == 1 {
          "character"
        } else {
          "characters"
        },
      ),
      Self::Waiting(_) => "This thread already has a draft. Replace it with \
                           the linked prompt?"
        .into(),
    }
  }
}
