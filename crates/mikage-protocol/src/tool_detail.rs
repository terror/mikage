use super::*;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct ToolDetail {
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub content: Vec<ToolContent>,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub input: Option<String>,
  #[serde(default)]
  pub kind: ToolKind,
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub locations: Vec<Utf8PathBuf>,
}

impl ToolDetail {
  pub fn is_empty(&self) -> bool {
    *self == Self::default()
  }

  pub fn merge(&mut self, update: Self) {
    if !update.content.is_empty() {
      self.content = update.content;
    }

    if update.input.is_some() {
      self.input = update.input;
    }

    if update.kind != ToolKind::Other {
      self.kind = update.kind;
    }

    if !update.locations.is_empty() {
      self.locations = update.locations;
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn merge() {
    let mut detail = ToolDetail {
      content: vec![ToolContent::Text { text: "foo".into() }],
      input: Some("bar".into()),
      kind: ToolKind::Edit,
      locations: vec!["/baz".into()],
    };

    detail.merge(ToolDetail::default());

    assert_eq!(
      detail,
      ToolDetail {
        content: vec![ToolContent::Text { text: "foo".into() }],
        input: Some("bar".into()),
        kind: ToolKind::Edit,
        locations: vec!["/baz".into()],
      },
    );

    detail.merge(ToolDetail {
      content: vec![ToolContent::Terminal { id: "qux".into() }],
      input: Some("quux".into()),
      kind: ToolKind::Execute,
      locations: vec!["/bob".into()],
    });

    assert_eq!(
      detail,
      ToolDetail {
        content: vec![ToolContent::Terminal { id: "qux".into() }],
        input: Some("quux".into()),
        kind: ToolKind::Execute,
        locations: vec!["/bob".into()],
      },
    );
  }
}
