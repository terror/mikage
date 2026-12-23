use super::*;

#[derive(Serialize)]
#[serde(untagged)]
pub(crate) enum TextReply<'a> {
  Commit { body: &'a str, subject: &'a str },
  Model { model: &'a str },
  PullRequest { body: String, title: &'a str },
  Suggestion { prompt: &'a str },
  Summaries { summaries: Vec<String> },
  Title { title: &'a str },
}
