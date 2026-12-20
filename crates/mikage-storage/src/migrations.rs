use super::*;

pub(crate) const MIGRATIONS: &[Migration] = &[
  Migration::Events(probe_options),
  Migration::Additive,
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
