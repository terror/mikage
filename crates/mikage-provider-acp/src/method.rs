use super::*;

pub trait Method: Serialize {
  const NAME: &'static str;

  type Response: DeserializeOwned;
}

impl Method for v1::AuthStatusRequest {
  const NAME: &'static str = AGENT_METHOD_NAMES.auth_status;

  type Response = v1::AuthStatusResponse;
}

impl Method for v1::AuthenticateRequest {
  const NAME: &'static str = AGENT_METHOD_NAMES.authenticate;

  type Response = v1::AuthenticateResponse;
}

impl Method for v1::InitializeRequest {
  const NAME: &'static str = AGENT_METHOD_NAMES.initialize;

  type Response = v1::InitializeResponse;
}

impl Method for v1::LoadSessionRequest {
  const NAME: &'static str = AGENT_METHOD_NAMES.session_load;

  type Response = v1::LoadSessionResponse;
}

impl Method for v1::NewSessionRequest {
  const NAME: &'static str = AGENT_METHOD_NAMES.session_new;

  type Response = v1::NewSessionResponse;
}

impl Method for v1::PromptRequest {
  const NAME: &'static str = AGENT_METHOD_NAMES.session_prompt;

  type Response = v1::PromptResponse;
}

impl Method for v1::SetSessionConfigOptionRequest {
  const NAME: &'static str = AGENT_METHOD_NAMES.session_set_config_option;

  type Response = v1::SetSessionConfigOptionResponse;
}

impl Method for v1::SetSessionModeRequest {
  const NAME: &'static str = AGENT_METHOD_NAMES.session_set_mode;

  type Response = v1::SetSessionModeResponse;
}
