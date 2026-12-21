macro_rules! id {
  ($name:ident) => {
    id!($name {});
  };
  ($name:ident { $($methods:tt)* }) => {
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
      $($methods)*

      pub fn generate() -> Self {
        Self(Uuid::now_v7())
      }

      pub fn generate_at(unix_ms: u64) -> Self {
        Self(Uuid::new_v7(uuid::Timestamp::from_unix(
          uuid::NoContext,
          unix_ms / 1000,
          u32::try_from(unix_ms % 1000).unwrap() * 1_000_000,
        )))
      }

      #[must_use]
      pub fn unix_ms(&self) -> Option<i64> {
        let (seconds, nanos) = self.0.get_timestamp()?.to_unix();

        i64::try_from(seconds)
          .ok()
          .map(|seconds| seconds * 1000 + i64::from(nanos / 1_000_000))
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
