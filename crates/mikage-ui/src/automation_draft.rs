use super::*;

static INSTRUCTIONS: LazyLock<String> =
  LazyLock::new(|| AutomationInstructions.render());

#[derive(Debug, Default)]
pub(crate) struct AutomationDraft {
  pub(crate) attachments: Vec<Attachment>,
  pub(crate) config: BTreeMap<String, String>,
  pub(crate) harness: Option<HarnessName>,
  pub(crate) project: Option<ProjectId>,
  pub(crate) prompt: TextEdit,
  pub(crate) scratch: bool,
}

impl AutomationDraft {
  pub(crate) fn request(text: &str) -> Option<&str> {
    text
      .split_once(INSTRUCTIONS.as_str())
      .and_then(|(request, _)| request.strip_suffix("\n\n"))
  }

  pub(crate) fn setup(
    request: &str,
    harness: &HarnessName,
    options: &BTreeMap<String, String>,
  ) -> String {
    AutomationSetup {
      harness,
      options,
      request,
    }
    .render()
  }
}
