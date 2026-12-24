use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, VariantNames)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum Category {
  Mode,
  Model,
  ModelConfig,
  Speed,
  ThoughtLevel,
  #[serde(untagged)]
  Unknown(String),
}

impl Category {
  pub fn find<'a>(
    &self,
    options: &'a [ConfigOption],
  ) -> Option<&'a ConfigOption> {
    options
      .iter()
      .find(|option| option.category.as_ref() == Some(self))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn json() {
    #[track_caller]
    fn case(category: &Category, expected: &str) {
      let json = serde_json::to_value(category).unwrap();

      assert_eq!(json, expected);

      assert_eq!(serde_json::from_value::<Category>(json).unwrap(), *category);
    }

    case(&Category::Mode, "mode");
    case(&Category::Model, "model");
    case(&Category::ModelConfig, "model_config");
    case(&Category::Speed, "speed");
    case(&Category::ThoughtLevel, "thought_level");
    case(&Category::Unknown("foo".into()), "foo");
  }
}
