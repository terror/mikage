use super::*;

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct Drafts {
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
    let Self { hero, threads } = self;

    state.drafts.extend(
      hero
        .map(|prompt| (None, prompt))
        .into_iter()
        .chain(
          threads
            .into_iter()
            .map(|(thread, prompt)| (Some(thread), prompt)),
        )
        .map(|(thread, prompt)| (thread, Draft::from(prompt))),
    );

    state.unstash();
  }

  pub(crate) fn of(state: &State) -> Self {
    let current = Draft {
      attachments: state.attachments.clone(),
      text: state.composer.clone(),
    };

    let drafts = state
      .drafts
      .iter()
      .map(|(thread, draft)| (*thread, draft.prompt()))
      .chain((!current.is_empty()).then(|| (state.thread(), current.prompt())))
      .collect::<Vec<(Option<ThreadId>, Prompt)>>();

    Self {
      hero: drafts
        .iter()
        .find(|(thread, _)| thread.is_none())
        .map(|(_, prompt)| prompt.clone()),
      threads: drafts
        .into_iter()
        .filter_map(|(thread, prompt)| Some((thread?, prompt)))
        .collect(),
    }
  }
}
