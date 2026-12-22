use {super::*, mikage_provider_acp::fake::Fake};

#[must_use]
pub struct Setup {
  harnesses: Vec<Harness>,
  timing: Timing,
  tools: Option<Arc<dyn ToolServer>>,
}

impl Setup {
  pub fn harnesses(self, harnesses: Vec<Harness>) -> Self {
    Self { harnesses, ..self }
  }

  #[must_use]
  pub fn open(self) -> Fixture {
    Fixture::serve(Fake::acp(), self.harnesses, self.timing, self.tools)
  }

  pub fn timing(self, timing: Timing) -> Self {
    Self { timing, ..self }
  }

  pub fn tools(self, tools: Arc<dyn ToolServer>) -> Self {
    Self {
      tools: Some(tools),
      ..self
    }
  }
}

impl Default for Setup {
  fn default() -> Self {
    Self {
      harnesses: vec![
        Fixture::harness("foo", &[]),
        Fixture::harness("bar", &[]),
        Fixture::harness(
          "auth",
          &[(
            "FAKE_AGENT_ERROR",
            r#"{"code":-32000,"message":"Authentication required"}"#,
          )],
        ),
      ],
      timing: Timing::default(),
      tools: None,
    }
  }
}
