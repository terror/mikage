use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct Drafts {
  pub(crate) comments: BTreeMap<ThreadId, Vec<ReviewComment>>,
  pub(crate) hero: Option<Prompt>,
  pub(crate) threads: BTreeMap<ThreadId, Prompt>,
}

impl ConfigFile for Drafts {
  const FILE: &'static str = "drafts.json";

  const NAME: &'static str = "drafts";

  fn path() -> Result<Utf8PathBuf> {
    Ok(mikage_client::data_dir()?.join(Self::FILE))
  }
}

impl Drafts {
  pub(crate) fn apply(self, state: &mut State) {
    let Self {
      comments,
      hero,
      threads,
    } = self;

    state.drafts.extend(
      hero
        .map(|prompt| (DraftKey::Hero, prompt))
        .into_iter()
        .chain(
          threads
            .into_iter()
            .map(|(thread, prompt)| (DraftKey::Thread(thread), prompt)),
        )
        .map(|(key, prompt)| (key, Draft::from(prompt))),
    );

    for (thread, comments) in comments {
      state
        .drafts
        .entry(DraftKey::Thread(thread))
        .or_default()
        .review
        .comments = comments;
    }
  }

  pub(crate) fn attachments(self) -> impl Iterator<Item = Attachment> {
    self
      .hero
      .into_iter()
      .chain(self.threads.into_values())
      .flat_map(|prompt| prompt.attachments)
  }

  pub(crate) fn of(state: &State) -> Self {
    let kept = state
      .drafts
      .iter()
      .filter(|(_, draft)| draft.fresh || draft.has_message());

    Self {
      comments: state
        .drafts
        .iter()
        .filter_map(|(key, draft)| match key {
          DraftKey::Thread(thread) if !draft.review.comments.is_empty() => {
            Some((*thread, draft.review.comments.clone()))
          }
          _ => None,
        })
        .collect(),
      hero: kept
        .clone()
        .find(|(key, _)| **key == DraftKey::Hero)
        .map(|(_, draft)| draft.prompt()),
      threads: kept
        .filter_map(|(key, draft)| match key {
          DraftKey::Answer(_)
          | DraftKey::Automation
          | DraftKey::Hero
          | DraftKey::Queued(_) => None,
          DraftKey::Thread(thread) => Some((*thread, draft.prompt())),
        })
        .collect(),
    }
  }
}
