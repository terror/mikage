macro_rules! id {
  ($name:ident) => {
    #[derive(
      Clone,
      Copy,
      Debug,
      Deserialize,
      Eq,
      Hash,
      Ord,
      PartialEq,
      PartialOrd,
      Serialize,
    )]
    #[serde(transparent)]
    pub struct $name(Uuid);

    impl $name {
      pub fn generate() -> Self {
        Self(Uuid::now_v7())
      }
    }

    impl Display for $name {
      fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
      }
    }

    impl FromStr for $name {
      type Err = uuid::Error;

      fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse().map(Self)
      }
    }
  };
}
