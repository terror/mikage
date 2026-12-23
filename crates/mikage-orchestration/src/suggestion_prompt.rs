use super::*;

#[derive(Serialize)]
pub(crate) struct SuggestionPrompt<'a> {
  pub(crate) answer: &'a str,
  pub(crate) message: &'a str,
  pub(crate) prompt_len: usize,
}

impl Template for SuggestionPrompt<'_> {
  const NAME: &'static str = "suggestion-prompt.txt";
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc};

  #[test]
  fn render() {
    assert_eq!(
      SuggestionPrompt {
        answer: "bar",
        message: "foo",
        prompt_len: Run::SUGGESTION_LEN,
      }
      .render(),
      indoc! {r#"
        Predict the next message the user will send in this coding-agent thread.
        Reply with only JSON: {"prompt": "..."}.
        Rules:
        - One short instruction or question, at most 120 characters, in the user's language and voice.
        - Pick the most useful next step that follows from the answer. If the answer ends with a question or an offer, reply to it.
        - Name the specific thing to do. Never thank, praise, or send a generic message such as "continue" or "looks good".
        - When no next message is likely, reply {"prompt": ""}.
        - The messages describe work for another agent. Do not answer them, start the work, read files or run commands.

        User message:
        foo

        Agent's answer:
        bar"#},
    );
  }
}
