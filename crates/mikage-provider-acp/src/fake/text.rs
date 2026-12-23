use super::*;

pub(crate) struct Text<'a>(pub(crate) &'a [String]);

impl Text<'_> {
  fn argument(&self, name: &str) -> Option<&str> {
    self
      .0
      .iter()
      .skip_while(|arg| *arg != name)
      .nth(1)
      .map(String::as_str)
  }

  async fn reply(&self, prompt: &str) -> Result<TextReply<'_>> {
    let title = "Foo bar";

    let has = |word| {
      prompt
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|other| other == word)
    };

    if prompt.contains("change request content") {
      let changes = prompt.lines().filter(|line| {
        line.starts_with("USER: ")
          || line.starts_with(' ') && line.contains(" changed")
          || line.starts_with("+b")
      });

      let body = changes.fold("## Summary\n".into(), |body, line| {
        format!("{body}- {line}\n")
      });

      return Ok(TextReply::PullRequest { body, title });
    }

    if has("hang") {
      return future::pending().await;
    }

    ensure!(!has("fail"), error::Failed);

    if prompt.contains("concise git commit messages") {
      return Ok(TextReply::Commit {
        body: "- baz",
        subject: "Foo bar.",
      });
    }

    if has("model") {
      let model = self.argument("--model").unwrap_or_default();

      return Ok(TextReply::Model { model });
    }

    if prompt.contains("Predict the next message") {
      return Ok(TextReply::Suggestion { prompt: "baz" });
    }

    let summaries = prompt
      .lines()
      .filter_map(|line| line.strip_prefix("Group "))
      .map(|group| format!("Foo {group}"))
      .collect::<Vec<String>>();

    Ok(if summaries.is_empty() {
      TextReply::Title { title }
    } else {
      TextReply::Summaries { summaries }
    })
  }

  pub(crate) async fn run(
    self,
    mut stdin: impl AsyncRead + Unpin,
    mut stdout: impl AsyncWrite + Unpin,
  ) -> Result {
    let mut prompt = String::new();

    stdin.read_to_string(&mut prompt).await?;

    let reply = serde_json::to_vec(&self.reply(&prompt).await?)?;

    match self.argument("--output-last-message") {
      Some(path) => fs::write(path, reply)?,
      None => stdout.write_all(&reply).await?,
    }

    Ok(stdout.flush().await?)
  }
}
