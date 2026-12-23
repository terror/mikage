use super::*;

#[derive(Default)]
pub(crate) struct Review {
  pub(crate) comments: Vec<ReviewComment>,
  pub(crate) writing: Option<CommentBox>,
}

impl Review {
  pub(crate) fn before(self, later: Self) -> Self {
    Self {
      comments: self.comments.into_iter().chain(later.comments).collect(),
      writing: later.writing.or(self.writing),
    }
  }

  pub(crate) fn busy(&self) -> bool {
    self.writing.as_ref().is_some_and(|writing| {
      !writing.is_blank()
        && self
          .comment(writing.id)
          .is_none_or(|comment| comment.text != writing.text.text.trim())
    })
  }

  pub(crate) fn comment(&self, id: ReviewCommentId) -> Option<&ReviewComment> {
    self.comments.iter().find(|comment| comment.id == id)
  }

  pub(crate) fn place(
    &mut self,
    files: &[diff::FileDiff],
    scope: Option<Scope>,
  ) -> (Vec<Annotation>, Option<LineRange>) {
    let mut places = BTreeMap::new();

    for comment in &mut self.comments {
      if let Some(lines) = comment.quote.place(files, scope) {
        places.insert(comment.id, lines);
      }
    }

    let selection = self.writing.as_mut().and_then(|writing| {
      let lines = writing.quote.place(files, scope)?;

      places.insert(writing.id, lines);

      Some(lines)
    });

    let annotations = places
      .into_iter()
      .map(|(id, lines)| Annotation::new(lines.file, lines.end, id.to_string()))
      .collect();

    (annotations, selection)
  }

  pub(crate) fn prompt(&self, request: &str) -> String {
    Some(request.to_owned())
      .filter(|request| !request.is_empty())
      .into_iter()
      .chain(self.comments.iter().map(ToString::to_string))
      .collect::<Vec<String>>()
      .join("\n\n")
  }

  pub(crate) fn remove(&mut self, id: ReviewCommentId) {
    self.comments.retain(|comment| comment.id != id);

    self.writing.take_if(|writing| writing.id == id);
  }

  pub(crate) fn save(&mut self) -> bool {
    let Some(CommentBox { id, quote, text }) =
      self.writing.take_if(|writing| !writing.is_blank())
    else {
      return false;
    };

    let comment = ReviewComment {
      id,
      quote,
      text: text.text.trim().to_owned(),
    };

    match self.comments.iter_mut().find(|comment| comment.id == id) {
      Some(saved) => *saved = comment,
      None => self.comments.push(comment),
    }

    true
  }
}
