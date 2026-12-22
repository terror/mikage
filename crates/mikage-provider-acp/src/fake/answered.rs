use super::*;

#[derive(Serialize)]
pub(crate) struct Answered {
  #[serde(flatten)]
  response: PromptResponse,
  usage: TokenUsage,
}

impl Answered {
  pub(crate) fn foo() -> Self {
    let usage = ModelUsage {
      model: "foo",
      token_count: TokenUsage::FOO,
    };

    let quota = Extra::Quota {
      model_usage: [usage],
    };

    Self {
      response: PromptResponse::new(StopReason::EndTurn).meta(quota),
      usage: TokenUsage::FOO,
    }
  }
}
