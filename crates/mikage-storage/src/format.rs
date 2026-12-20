use {
  super::*,
  camino::Utf8PathBuf,
  std::{collections::BTreeSet, env, fs, io},
  tempfile::TempDir,
};

pub fn assert_format(file: &str, lines: &[String]) {
  let version = Store::version();

  let path = fixture(version, file);

  let actual = lines
    .iter()
    .flat_map(|line| [line.as_str(), "\n"])
    .collect::<String>();

  match fs::read_to_string(&path) {
    Ok(expected) if expected == actual => {}
    Ok(expected) => panic!(
      "the stored shape of `{file}` no longer matches schema version {version}: \
      add a migration for the old shape to \
      `crates/mikage-storage/src/migrations.rs`, then run `just bless` to write \
      `crates/mikage-storage/fixtures/v{}/{file}` (if \
      `crates/mikage-storage/fixtures/v{version}` is new in this change, delete \
      it and run `just bless` instead)\n{}",
      version + 1,
      diff(&expected, &actual),
    ),
    Err(error)
      if error.kind() == io::ErrorKind::NotFound
        && env::var_os("MIKAGE_BLESS").is_some() =>
    {
      fs::create_dir_all(path.parent().unwrap()).unwrap();
      fs::write(&path, actual).unwrap();
    }
    Err(error) if error.kind() == io::ErrorKind::NotFound => {
      panic!("`{path}` does not exist: run `just bless` to write it")
    }
    Err(error) => panic!("failed to read `{path}`: {error}"),
  }
}

pub fn assert_migrations(file: &str, load: fn(&str) -> serde_json::Result<()>) {
  let current = lines(Store::version(), file)
    .iter()
    .map(|line| parse(line))
    .collect::<Vec<Value>>();

  for version in migrations::OLDEST..Store::version() {
    let old = lines(version, file);

    let migrated = migrate(version, file);

    assert_eq!(migrated.len(), old.len());

    for (number, (old, migrated)) in (1..).zip(old.iter().zip(&migrated)) {
      if let Err(error) = load(migrated) {
        panic!(
          "line {number} of `{}` fails to load after migrating: {error}: add a \
          migration for it to `crates/mikage-storage/src/migrations.rs`\n{migrated}",
          fixture(version, file),
        );
      }

      let old = parse(old);

      if current.contains(&old) {
        assert_eq!(
          parse(migrated),
          old,
          "migrating changed line {number} of `{}`, whose shape is current",
          fixture(version, file),
        );
      }
    }
  }
}

pub fn assert_samples(samples: &[String], enums: &[serde_json::Error]) {
  let strings = samples
    .iter()
    .flat_map(|sample| strings(&parse(sample)))
    .collect::<BTreeSet<String>>();

  let missing = enums
    .iter()
    .flat_map(|error| {
      let error = error.to_string();

      let (_, variants) = error
        .split_once("expected")
        .unwrap_or_else(|| panic!("`{error}` does not list variants"));

      variants
        .split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect::<Vec<String>>()
    })
    .filter(|variant| !strings.contains(variant))
    .collect::<Vec<String>>();

  assert!(
    missing.is_empty(),
    "no sample contains {}: add samples for them",
    missing
      .iter()
      .map(|variant| format!("`{variant}`"))
      .collect::<Vec<String>>()
      .join(", "),
  );
}

fn diff(expected: &str, actual: &str) -> String {
  let removed = expected
    .lines()
    .filter(|line| !actual.lines().any(|other| other == *line))
    .map(|line| format!("- {line}"));

  let added = actual
    .lines()
    .filter(|line| !expected.lines().any(|other| other == *line))
    .map(|line| format!("+ {line}"));

  removed.chain(added).collect::<Vec<String>>().join("\n")
}

fn fixture(version: i64, file: &str) -> Utf8PathBuf {
  Utf8Path::new(env!("CARGO_MANIFEST_DIR"))
    .join("fixtures")
    .join(format!("v{version}"))
    .join(file)
}

fn lines(version: i64, file: &str) -> Vec<String> {
  let path = fixture(version, file);

  fs::read_to_string(&path)
    .unwrap_or_else(|error| panic!("failed to read `{path}`: {error}"))
    .lines()
    .map(str::to_owned)
    .collect()
}

fn migrate(version: i64, file: &str) -> Vec<String> {
  let dir = TempDir::new().unwrap();

  let path = Utf8PathBuf::try_from(dir.path().join("database")).unwrap();

  let mut connection = Connection::open(&path).unwrap();

  connection
    .execute_batch(&lines(version, "schema.sql").join(";\n"))
    .unwrap();

  for event in lines(version, "events.jsonl") {
    connection
      .execute("INSERT INTO events (event) VALUES (?1)", [event])
      .unwrap();
  }

  for effect in lines(version, "effects.jsonl") {
    connection
      .execute(
        "
          INSERT INTO outbox (
            id, command_id, lane, effect, status, available_at, created_at,
            updated_at
          ) VALUES (
            lower(hex(randomblob(16))), '', 'default', ?1, 'pending', 0, 0, 0
          )
        ",
        [effect],
      )
      .unwrap();
  }

  Store::migrate(&mut connection, &path, version).unwrap();

  assert!(Utf8PathBuf::from(format!("{path}.v{version}")).exists());

  let query = match file {
    "effects.jsonl" => "SELECT effect FROM outbox ORDER BY rowid",
    "events.jsonl" => "SELECT event FROM events ORDER BY rowid",
    _ => panic!("no table stores `{file}`"),
  };

  connection
    .prepare(query)
    .unwrap()
    .query_map([], |row| row.get(0))
    .unwrap()
    .collect::<rusqlite::Result<Vec<String>>>()
    .unwrap()
}

fn parse(json: &str) -> Value {
  serde_json::from_str(json)
    .unwrap_or_else(|error| panic!("`{json}` is not JSON: {error}"))
}

fn strings(value: &Value) -> Vec<String> {
  match value {
    Value::Array(values) => values.iter().flat_map(strings).collect(),
    Value::Bool(_) | Value::Null | Value::Number(_) => Vec::new(),
    Value::Object(object) => object.values().flat_map(strings).collect(),
    Value::String(string) => vec![string.clone()],
  }
}
