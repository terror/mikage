use super::*;

pub(crate) const MIGRATIONS: &[Migration] = &[
  Migration::Events(probe_options),
  Migration::Additive,
  Migration::Additive,
  Migration::Events(steering),
  Migration::Additive,
];

pub(crate) const OLDEST: i64 = 4;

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
