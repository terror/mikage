use super::*;

pub(crate) const MIGRATIONS: &[Migration] = &[
  Migration::Events(probe_options),
  Migration::Additive,
  Migration::Additive,
  Migration::Events(steering),
  Migration::Additive,
  Migration::Events(probe_health),
  Migration::Additive,
  Migration::Additive,
  Migration::Events(automation_config),
];

pub(crate) const OLDEST: i64 = 4;

fn automation_config(event: &mut Value) {
  if !matches!(
    event["type"].as_str(),
    Some("automation-created" | "automation-updated")
  ) {
    return;
  }

  if let Some(spec) = event["spec"].as_object_mut() {
    spec
      .entry("config")
      .or_insert_with(|| Value::Object(serde_json::Map::new()));
  }
}

fn probe_health(event: &mut Value) {
  if event["type"] != "harness-probed" {
    return;
  }

  let Some(probe) = event["probe"].as_object_mut() else {
    return;
  };

  probe.insert("account".into(), Value::Null);

  probe.insert("support".into(), Value::Null);

  if let Some(methods) = probe.get_mut("auth").and_then(Value::as_array_mut) {
    for method in methods.iter_mut().filter_map(Value::as_object_mut) {
      method.insert("kind".into(), Value::String("agent".into()));
    }
  }
}

fn probe_options(event: &mut Value) {
  if event["type"] != "harness-probed" {
    return;
  }

  if let Some(probe) = event["probe"].as_object_mut() {
    probe
      .entry("options")
      .or_insert_with(|| Value::Array(Vec::new()));
  }
}

fn steering(event: &mut Value) {
  let (field, value) = match event["type"].as_str() {
    Some("run-queued") => ("steer", Value::Bool(false)),
    Some("session-started") => ("capabilities", Value::Array(Vec::new())),
    _ => return,
  };

  if let Some(event) = event.as_object_mut() {
    event.insert(field.into(), value);
  }
}
