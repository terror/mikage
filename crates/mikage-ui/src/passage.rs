use super::*;

#[derive(Debug)]
pub(crate) struct Passage {
  at: i64,
  author: Author,
  lower: Option<String>,
  rendered: Rendered,
  site: String,
  pub(crate) thread: ThreadId,
}

impl Passage {
  pub(crate) fn find(&self, query: &str) -> Option<Mention> {
    if query.is_ascii()
      && self
        .lower
        .as_ref()
        .is_some_and(|lower| !lower.contains(query))
    {
      return None;
    }

    let snippet = self
      .rendered
      .texts()
      .find_map(|text| Snippet::new(text, query))?;

    Some(Mention {
      at: self.at,
      author: self.author,
      site: self.site.clone(),
      snippet,
      thread: self.thread,
    })
  }

  fn plain(c: char) -> bool {
    c.is_ascii()
      || matches!(
        c,
        '\u{2010}'..='\u{2027}'
          | '\u{2190}'..='\u{21ff}'
          | '\u{2500}'..='\u{257f}'
      )
  }
}

impl From<&Said<'_>> for Passage {
  fn from(said: &Said) -> Self {
    let rendered = Rendered::new(said.text);

    let lower = rendered
      .texts()
      .all(|text| text.chars().all(Self::plain))
      .then(|| {
        rendered
          .texts()
          .map(str::to_ascii_lowercase)
          .collect::<Vec<String>>()
          .join("\n")
      });

    Self {
      at: said.at,
      author: said.author,
      lower,
      rendered,
      site: said.site.clone(),
      thread: said.thread,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn plain() {
    let ascii = ('\0'..='\x7f').collect::<String>();

    for c in ('\u{80}'..=char::MAX).filter(|c| Passage::plain(*c)) {
      assert_eq!(
        ascii
          .chars()
          .filter(|query| {
            !Fold::default()
              .find(&c.to_string(), &query.to_string())
              .is_empty()
          })
          .collect::<String>(),
        "",
        "{c:?}",
      );
    }
  }
}
