use super::*;

pub trait Method: Serialize {
  const NAME: &'static str;

  type Response: DeserializeOwned;
}

impl Method for v1::InitializeRequest {
  const NAME: &'static str = AGENT_METHOD_NAMES.initialize;

  type Response = v1::InitializeResponse;
}

impl Method for v1::NewSessionRequest {
  const NAME: &'static str = AGENT_METHOD_NAMES.session_new;

  type Response = v1::NewSessionResponse;
}

impl Method for v1::PromptRequest {
  const NAME: &'static str = AGENT_METHOD_NAMES.session_prompt;

  type Response = v1::PromptResponse;
}
