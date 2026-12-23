use super::*;

#[derive(Debug)]
pub(crate) struct Passages(Vec<Passage>);

impl Passages {
  const CHUNK: usize = 256;

  const SHOWN: usize = 10;

  fn first(mentions: impl IntoIterator<Item = Mention>) -> Vec<Mention> {
    let mut threads = HashSet::new();

    mentions
      .into_iter()
      .filter(|mention| threads.insert(mention.thread))
      .take(Self::SHOWN)
      .collect()
  }

  pub(crate) fn new(mut said: Vec<Said>) -> Self {
    said.reverse();

    said.sort_by_key(|said| (said.author == Author::Agent, Reverse(said.at)));

    Self(Self::parallel(&said, |said| {
      said.iter().map(Passage::from).collect()
    }))
  }

  fn parallel<T: Sync, U: Send>(
    items: &[T],
    f: impl Fn(&[T]) -> Vec<U> + Sync,
  ) -> Vec<U> {
    let chunk = items
      .len()
      .div_ceil(thread::available_parallelism().map_or(1, NonZero::get))
      .max(Self::CHUNK);

    if items.len() <= chunk {
      return f(items);
    }

    thread::scope(|scope| {
      items
        .chunks(chunk)
        .map(|items| scope.spawn(|| f(items)))
        .collect::<Vec<ScopedJoinHandle<Vec<U>>>>()
        .into_iter()
        .flat_map(|chunk| chunk.join().unwrap())
        .collect()
    })
  }

  pub(crate) fn search(
    &self,
    query: &str,
    listed: &HashSet<ThreadId>,
  ) -> Vec<Mention> {
    let query = query.to_ascii_lowercase();

    Self::first(Self::parallel(&self.0, |passages| {
      Self::first(
        passages
          .iter()
          .filter(|passage| !listed.contains(&passage.thread))
          .filter_map(|passage| passage.find(&query)),
      )
    }))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn search() {
    let threads = (0..14)
      .map(|_| ThreadId::generate())
      .collect::<Vec<ThreadId>>();

    let said =
      |thread: usize, author: Author, at: i64, text: &'static str| Said {
        at,
        author,
        site: text.into(),
        text,
        thread: threads[thread],
      };

    let passages = Passages::new(
      [
        said(0, Author::You, 1, "foo 0"),
        said(0, Author::You, 2, "**fo**o 1"),
        said(0, Author::Agent, 9, "foo 2"),
        said(1, Author::Agent, 7, "foo 3"),
        said(1, Author::Agent, 7, "Foo 4"),
        said(2, Author::You, 3, "fóo — 5"),
        said(3, Author::You, 8, "foo 6"),
        said(4, Author::You, 8, "bar"),
      ]
      .into_iter()
      .chain((5..14).map(|thread| said(thread, Author::Agent, 0, "foo 7")))
      .collect(),
    );

    assert_eq!(
      passages
        .search("FOO", &HashSet::from([threads[3]]))
        .into_iter()
        .map(|mention| (mention.thread, mention.site))
        .collect::<Vec<(ThreadId, String)>>(),
      [(2, "fóo — 5"), (0, "**fo**o 1"), (1, "Foo 4")]
        .into_iter()
        .chain((7..14).rev().map(|thread| (thread, "foo 7")))
        .map(|(thread, site)| (threads[thread], site.to_owned()))
        .collect::<Vec<(ThreadId, String)>>(),
    );
  }
}
