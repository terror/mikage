use super::*;

#[test]
fn layers() {
  let root = Path::new(env!("CARGO_MANIFEST_DIR"));

  let mut manifests = vec![root.join("Cargo.toml")];

  for entry in fs::read_dir(root.join("crates")).unwrap() {
    manifests.push(entry.unwrap().path().join("Cargo.toml"));
  }

  let mut edges = BTreeSet::new();

  for manifest in manifests {
    let manifest = fs::read_to_string(manifest)
      .unwrap()
      .parse::<toml::Table>()
      .unwrap();

    let package = manifest["package"]["name"].as_str().unwrap();

    let mut tables = vec![&manifest];

    if let Some(targets) =
      manifest.get("target").and_then(toml::Value::as_table)
    {
      tables.extend(targets.values().filter_map(toml::Value::as_table));
    }

    for table in tables {
      for (kind, dev) in [("dependencies", false), ("dev-dependencies", true)] {
        let Some(dependencies) =
          table.get(kind).and_then(toml::Value::as_table)
        else {
          continue;
        };

        for (name, dependency) in dependencies {
          if !name.starts_with("mikage") {
            continue;
          }

          let mut labels = Vec::new();

          if dev {
            labels.push("dev".to_owned());
          }

          if dependency.get("optional").and_then(toml::Value::as_bool)
            == Some(true)
          {
            labels.push("optional".into());
          }

          if let Some(features) =
            dependency.get("features").and_then(toml::Value::as_array)
          {
            labels.extend(
              features
                .iter()
                .map(|feature| feature.as_str().unwrap().into()),
            );
          }

          let edge = format!(
            "{} -> {}",
            package.trim_start_matches("mikage-"),
            name.trim_start_matches("mikage-"),
          );

          edges.insert(if labels.is_empty() {
            edge
          } else {
            format!("{edge} ({})", labels.join(", "))
          });
        }
      }
    }
  }

  assert_eq!(
    edges.into_iter().collect::<Vec<String>>(),
    [
      "client -> orchestration (dev, fixture)",
      "client -> protocol",
      "client -> server (dev)",
      "desktop -> ui",
      "mcp -> protocol",
      "mikage -> client",
      "mikage -> mcp",
      "mikage -> orchestration",
      "mikage -> protocol",
      "mikage -> provider",
      "mikage -> provider-acp",
      "mikage -> provider-pi",
      "mikage -> server",
      "mikage -> tools",
      "orchestration -> prompts",
      "orchestration -> protocol",
      "orchestration -> provider",
      "orchestration -> provider-acp (dev)",
      "orchestration -> provider-acp (optional)",
      "orchestration -> provider-pi (dev)",
      "orchestration -> storage",
      "provider -> protocol",
      "provider-acp -> protocol",
      "provider-acp -> provider",
      "provider-acp -> provider (dev, conformance)",
      "provider-pi -> protocol",
      "provider-pi -> provider",
      "provider-pi -> provider (dev, conformance)",
      "server -> orchestration",
      "server -> orchestration (dev, fixture)",
      "server -> protocol",
      "storage -> protocol",
      "tools -> mcp",
      "tools -> orchestration",
      "tools -> orchestration (dev, fixture)",
      "tools -> prompts",
      "tools -> protocol",
      "ui -> client",
      "ui -> prompts",
      "ui -> protocol",
      "web -> ui",
    ],
  );
}
