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
  Migration::Events(setting_changed),
  Migration::Additive,
  Migration::Additive,
  Migration::Events(automation_thread),
  Migration::Additive,
  Migration::Additive,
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

fn automation_thread(event: &mut Value) {
  if !matches!(
    event["type"].as_str(),
    Some("automation-created" | "automation-updated")
  ) {
    return;
  }

  let Some(destination) = event["spec"]
    .as_object_mut()
    .and_then(|spec| spec.remove("destination"))
  else {
    return;
  };

  if event["type"] == "automation-created"
    && let Some(thread) = destination.get("thread")
    && let Some(event) = event.as_object_mut()
  {
    event.insert("thread".into(), thread.clone());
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

fn setting_changed(event: &mut Value) {
  if event["type"] != "settings-configured" {
    return;
  }

  let setting = &event["setting"];

  let (key, value) = match setting["key"].as_str() {
    Some("config") => (
      format!(
        "harness.{}.option.{}",
        setting["harness"].as_str().unwrap_or_default(),
        setting["option"].as_str().unwrap_or_default(),
      ),
      setting.get("value"),
    ),
    Some("harness") => ("thread.harness".into(), setting.get("value")),
    Some("reprobe") => ("harness.reprobe".into(), setting.get("minutes")),
    _ => return,
  };

  let value = value.cloned();

  let scope = event["project"]
    .as_str()
    .map_or_else(|| "global".into(), |project| format!("project:{project}"));

  let mut changed = Map::new();

  changed.insert("key".into(), key.into());

  changed.insert("scope".into(), scope.into());

  changed.insert("type".into(), "setting-changed".into());

  if let Some(value) = value {
    changed.insert("value".into(), value);
  }

  *event = Value::Object(changed);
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

#[cfg(test)]
mod tests {
  use {super::*, serde_json::json};

  #[test]
  fn automation_thread() {
    #[track_caller]
    fn case(mut event: Value, expected: &Value) {
      super::automation_thread(&mut event);
      assert_eq!(event, *expected);
    }

    case(
      json!({
        "type": "automation-created",
        "spec": {"destination": {"type": "thread", "thread": "foo"}, "title": "bar"},
      }),
      &json!({"type": "automation-created", "spec": {"title": "bar"}, "thread": "foo"}),
    );

    case(
      json!({
        "type": "automation-created",
        "spec": {"destination": {"type": "new-thread"}, "title": "bar"},
      }),
      &json!({"type": "automation-created", "spec": {"title": "bar"}}),
    );

    case(
      json!({
        "type": "automation-updated",
        "spec": {"destination": {"type": "thread", "thread": "foo"}, "title": "bar"},
      }),
      &json!({"type": "automation-updated", "spec": {"title": "bar"}}),
    );

    case(
      json!({"type": "thread-closed", "spec": {"destination": "foo"}}),
      &json!({"type": "thread-closed", "spec": {"destination": "foo"}}),
    );
  }

  #[test]
  fn setting_changed() {
    #[track_caller]
    fn case(mut event: Value, expected: &Value) {
      super::setting_changed(&mut event);
      assert_eq!(event, *expected);
    }

    case(
      json!({
        "type": "settings-configured",
        "project": "foo",
        "setting": {"key": "config", "harness": "bar", "option": "baz", "value": "qux"},
      }),
      &json!({
        "type": "setting-changed",
        "key": "harness.bar.option.baz",
        "scope": "project:foo",
        "value": "qux",
      }),
    );

    case(
      json!({"type": "settings-configured", "setting": {"key": "harness"}}),
      &json!({"type": "setting-changed", "key": "thread.harness", "scope": "global"}),
    );

    case(
      json!({"type": "settings-configured", "setting": {"key": "harness", "value": "foo"}}),
      &json!({
        "type": "setting-changed",
        "key": "thread.harness",
        "scope": "global",
        "value": "foo",
      }),
    );

    case(
      json!({"type": "settings-configured", "setting": {"key": "reprobe", "minutes": 5}}),
      &json!({
        "type": "setting-changed",
        "key": "harness.reprobe",
        "scope": "global",
        "value": 5,
      }),
    );

    case(
      json!({"type": "thread-closed"}),
      &json!({"type": "thread-closed"}),
    );
  }
}
