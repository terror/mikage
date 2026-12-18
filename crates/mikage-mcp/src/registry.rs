use super::*;

#[derive(Clone, Default)]
pub struct Registry(BTreeMap<String, Arc<dyn Tool>>);

impl Registry {
  pub fn definitions(&self) -> Vec<rmcp::model::Tool> {
    self.0.values().map(|tool| tool.definition()).collect()
  }

  pub fn get(&self, name: &str) -> Option<&Arc<dyn Tool>> {
    self.0.get(name)
  }

  #[must_use]
  pub fn register(mut self, tool: Arc<dyn Tool>) -> Self {
    self.0.insert(tool.definition().name.to_string(), tool);
    self
  }
}
