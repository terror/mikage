use super::*;

#[derive(Debug)]
pub(crate) struct BranchPicker {
  pub(crate) intent: BranchIntent,
  pub(crate) listing: Listing<Branches>,
  pub(crate) pick: Highlight,
  pub(crate) query: TextEdit,
  pub(crate) sent: Option<BranchChoice>,
  pub(crate) thread: ThreadId,
}

impl BranchPicker {
  pub(crate) const FIELD: &str = "branch-search";

  pub(crate) fn awaits(&self, branch: &str) -> bool {
    matches!(
      &self.sent,
      Some(BranchChoice::Create(sent) | BranchChoice::Switch(sent))
        if sent == branch,
    )
  }

  pub(crate) fn choices(&self) -> Vec<BranchChoice> {
    let name = Self::name(&self.query.text);

    let branches = self.listing.ready();

    let exists =
      branches.is_some_and(|branches| branches.names.contains(&name));

    let create = if name.is_empty() {
      None
    } else if exists {
      Some(BranchChoice::Exists(name.clone()))
    } else {
      Some(BranchChoice::Create(name.clone()))
    };

    let branches = match (self.intent, branches) {
      (BranchIntent::Commit | BranchIntent::Create, _) => {
        return create.into_iter().collect();
      }
      (BranchIntent::Switch, None) => return Vec::new(),
      (BranchIntent::Switch, Some(branches)) => branches,
    };

    let typed = self.query.text.trim().to_lowercase();

    let dashed = name.to_lowercase();

    let mut names = branches
      .names
      .iter()
      .filter(|branch| {
        let branch = branch.to_lowercase();

        branch.contains(&typed) || branch.contains(&dashed)
      })
      .collect::<Vec<&String>>();

    names.sort_by_key(|branch| {
      (
        branches.current.as_ref() != Some(*branch),
        branches.default.as_ref() != Some(*branch),
      )
    });

    let last = match create {
      Some(BranchChoice::Exists(_)) => None,
      Some(create) => Some(create),
      None => Some(BranchChoice::Name),
    };

    names
      .into_iter()
      .map(|branch| {
        if branches.current.as_ref() == Some(branch) {
          BranchChoice::Current(branch.clone())
        } else if branches.occupied.contains(branch) {
          BranchChoice::Occupied(branch.clone())
        } else {
          BranchChoice::Switch(branch.clone())
        }
      })
      .chain(last)
      .collect()
  }

  pub(crate) fn name(text: &str) -> String {
    text
      .split_ascii_whitespace()
      .collect::<Vec<&str>>()
      .join("-")
  }

  pub(crate) fn new(intent: BranchIntent, thread: ThreadId) -> Self {
    Self {
      intent,
      listing: Listing::Loading,
      pick: Highlight::default(),
      query: TextEdit::default(),
      sent: None,
      thread,
    }
  }

  pub(crate) fn query_mut(&mut self) -> Option<&mut TextEdit> {
    match self.sent {
      None => Some(&mut self.query),
      Some(_) => None,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn choices() {
    #[track_caller]
    fn case(intent: BranchIntent, query: &str, expected: &[BranchChoice]) {
      let picker = BranchPicker {
        listing: Listing::Ready(Branches {
          current: Some("bar".into()),
          default: Some("main".into()),
          names: ["foo", "Foo-Baz", "main", "bar", "qux"]
            .map(Into::into)
            .to_vec(),
          occupied: vec!["qux".into()],
        }),
        query: TextEdit::new(query),
        ..BranchPicker::new(intent, ThreadId::generate())
      };

      assert_eq!(picker.choices(), expected);
    }

    let create = |name: &str| BranchChoice::Create(name.into());

    let switch = |name: &str| BranchChoice::Switch(name.into());

    case(
      BranchIntent::Switch,
      "",
      &[
        BranchChoice::Current("bar".into()),
        switch("main"),
        switch("foo"),
        switch("Foo-Baz"),
        BranchChoice::Occupied("qux".into()),
        BranchChoice::Name,
      ],
    );
    case(
      BranchIntent::Switch,
      " foo  baz ",
      &[switch("Foo-Baz"), create("foo-baz")],
    );
    case(
      BranchIntent::Switch,
      "foo",
      &[switch("foo"), switch("Foo-Baz")],
    );
    case(BranchIntent::Create, "", &[]);
    case(BranchIntent::Create, "a b", &[create("a-b")]);
    case(
      BranchIntent::Commit,
      "main",
      &[BranchChoice::Exists("main".into())],
    );
  }
}
