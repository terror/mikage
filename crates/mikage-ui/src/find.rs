use super::*;

#[derive(Debug, Default)]
pub(crate) struct Find {
  pub(crate) current: Option<Spot>,
  pub(crate) query: TextEdit,
  pub(crate) searched: Searched,
}

impl Find {
  pub(crate) const CURRENT: &str = "find-current";

  fn current(&self, site: &str, index: usize) -> bool {
    self
      .current
      .as_ref()
      .is_some_and(|spot| spot.index == index && spot.site == site)
  }

  pub(crate) fn highlights(
    &self,
    site: &str,
    source: &str,
  ) -> Vec<(Vec<Range<usize>>, markdown::Highlight)> {
    self
      .matches(source, true)
      .into_iter()
      .enumerate()
      .map(|(index, ranges)| {
        let highlight = if self.current(site, index) {
          markdown::Highlight::current().key(Self::CURRENT)
        } else {
          markdown::Highlight::new()
        };

        (ranges, highlight)
      })
      .collect()
  }

  pub(crate) fn hits(&self, sites: &[Site]) -> Vec<Hit> {
    sites
      .iter()
      .flat_map(|site| {
        self
          .matches(&site.text, site.markdown)
          .into_iter()
          .enumerate()
          .map(move |(index, ranges)| {
            let mut opens = site.opens.clone();

            if let Some((window, all)) = &site.window
              && ranges.iter().any(|range| {
                range.start < window.start || range.end > window.end
              })
            {
              opens.push(all.clone());
            }

            Hit {
              opens,
              spot: Spot {
                index,
                site: site.key.clone(),
              },
            }
          })
      })
      .collect()
  }

  pub(crate) fn mark(
    theme: &Theme,
    current: bool,
    range: Range<usize>,
  ) -> TextHighlight {
    let p = theme.palette;

    if current {
      TextHighlight::new(range, p.find_current).key(Self::CURRENT)
    } else {
      TextHighlight::new(range, p.find_match)
    }
  }

  pub(crate) fn marks(
    &self,
    theme: &Theme,
    site: &str,
    text: &str,
    window: &Range<usize>,
  ) -> Vec<TextHighlight> {
    self
      .ranges(site, text)
      .into_iter()
      .filter(|(_, range)| {
        window.start <= range.start && range.end <= window.end
      })
      .map(|(current, range)| {
        Self::mark(
          theme,
          current,
          range.start - window.start..range.end - window.start,
        )
      })
      .collect()
  }

  fn matches(&self, text: &str, markdown: bool) -> Vec<Vec<Range<usize>>> {
    let fold = Fold::default();

    if markdown {
      markdown::find(text, &self.query.text, Case::Folded(fold))
    } else {
      fold
        .find(text, &self.query.text)
        .into_iter()
        .map(|range| vec![range])
        .collect()
    }
  }

  pub(crate) fn ranges(
    &self,
    site: &str,
    text: &str,
  ) -> Vec<(bool, Range<usize>)> {
    self
      .matches(text, false)
      .into_iter()
      .enumerate()
      .flat_map(|(index, ranges)| {
        let current = self.current(site, index);

        ranges.into_iter().map(move |range| (current, range))
      })
      .collect()
  }
}
