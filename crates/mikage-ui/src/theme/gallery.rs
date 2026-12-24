use super::*;

type Pair = Option<[u32; 2]>;

const BUILT_IN: &[(&str, Pair, Pair)] = &[
  (
    "Mist",
    Some([0xf4f7_faff, 0x2f60_90ff]),
    Some([0x1016_1cff, 0x8fb4_d9ff]),
  ),
  (
    "Moss",
    Some([0xf5f8_f2ff, 0x3b6b_3fff]),
    Some([0x0f14_11ff, 0x9cc4_9aff]),
  ),
  (
    "Clay",
    Some([0xfbf6_f1ff, 0xa04e_2aff]),
    Some([0x1813_11ff, 0xe09f_7dff]),
  ),
  ("Paper", Some([0xf7f1_e3ff, 0x7452_1fff]), None),
  ("Dusk", None, Some([0x1512_1fff, 0xb9a5_f0ff])),
];

static SKINS: LazyLock<Vec<Skin>> = LazyLock::new(|| {
  iter::once(Skin::new(Gallery::INK, "Ink", Tone::ALL.map(Look::tokens)))
    .chain(BUILT_IN.iter().map(|&(name, light, dark)| {
      Skin::new(
        name.to_lowercase(),
        name,
        [(Tone::Light, light), (Tone::Dark, dark)]
          .into_iter()
          .filter_map(|(tone, pair)| {
            let [canvas, accent] = pair?;
            Some(Look::new(&Seed::new(tone, canvas, accent)))
          }),
      )
    }))
    .collect()
});

pub(crate) struct Gallery {
  #[cfg(not(target_arch = "wasm32"))]
  dir: Option<Utf8PathBuf>,
  pub(crate) skins: Vec<Skin>,
}

impl Default for Gallery {
  fn default() -> Self {
    Self {
      #[cfg(not(target_arch = "wasm32"))]
      dir: None,
      skins: SKINS.clone(),
    }
  }
}

impl Gallery {
  pub(crate) const INK: &str = "ink";

  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) fn add(&mut self, path: &Utf8Path) -> Result {
    let json = ThemeFile::read(path)?;

    let skin = ThemeFile::parse(path, &json)?;

    if let Some(dir) = &self.dir {
      let destination = dir.join(&skin.id);

      if destination.exists() {
        ensure!(
          ThemeFile::load(&destination)?.name == skin.name,
          error::ThemeTaken { path: destination },
        );
      }

      let context = error::ConfigWrite {
        name: ThemeFile::NAME,
        path: &destination,
      };

      std::fs::create_dir_all(dir).context(context)?;

      destination
        .replace(|file| file.write_all(json.as_bytes()))
        .context(context)?;
    }

    self.insert(skin);

    Ok(())
  }

  pub(crate) fn insert(&mut self, skin: Skin) {
    match self.skins.iter_mut().find(|other| other.id == skin.id) {
      Some(other) => *other = skin,
      None => self.skins.push(skin),
    }
  }

  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) fn load(&mut self, dir: &Utf8Path, mode: Mode) -> Result {
    self.dir = mode.saves().then(|| dir.into());

    let context = error::ConfigRead {
      name: "themes",
      path: dir,
    };

    let entries = match dir.read_dir_utf8() {
      Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
      entries => entries.context(context)?,
    };

    let mut paths = entries
      .map(|entry| entry.map(|entry| entry.path().to_owned()))
      .collect::<io::Result<Vec<Utf8PathBuf>>>()
      .context(context)?;

    paths.retain(|path| path.extension() == Some("json"));

    paths.sort();

    let mut broken = None;

    for path in paths {
      match ThemeFile::load(&path) {
        Ok(skin) => self.insert(skin),
        Err(error) => broken = broken.or(Some(error)),
      }
    }

    broken.map_or(Ok(()), Err)
  }

  pub(crate) fn skin(&self, id: &str) -> Option<&Skin> {
    self.skins.iter().find(|skin| skin.id == id)
  }
}

pub(crate) fn ink(tone: Tone) -> &'static Look {
  SKINS[0].look(tone).unwrap()
}

#[cfg(test)]
mod tests {
  use {super::*, tempfile::TempDir};

  #[test]
  fn files() {
    let temp = TempDir::new().unwrap();

    let root = Utf8Path::from_path(temp.path()).unwrap();

    let dir = root.join("themes");

    let write = |path: &Utf8Path, name: &str, colors: &str| {
      let json = format!(
        r##"{{
          "name": "{name}",
          "appearance": "dark",
          "canvas": "#101010",
          "accent": "#80c0ff",
          "colors": {colors}
        }}"##,
      );

      std::fs::write(path, &json).unwrap();

      json
    };

    let mut gallery = Gallery::default();

    let built_in = gallery.skins.len();

    gallery.load(&dir, Mode::Live).unwrap();

    let picked = root.join("foo.json");

    write(&picked, "Foo", "{}");

    gallery.add(&picked).unwrap();

    let json = write(&picked, "Foo", r##"{ "ink.strong": "#ffeedd" }"##);

    gallery.add(&picked).unwrap();

    let saved = dir.join("foo.json");

    assert_eq!(std::fs::read_to_string(&saved).unwrap(), json);

    write(&picked, "Bar", "{}");

    assert_eq!(
      gallery.add(&picked).unwrap_err().to_string(),
      format!("another theme is already saved at `{saved}`"),
    );

    let broken = dir.join("bar.json");

    let case = |colors: &str, expected: &str| {
      write(&broken, "Bar", colors);

      assert_eq!(
        Gallery::default()
          .load(&dir, Mode::Live)
          .unwrap_err()
          .to_string(),
        expected,
      );
    };

    case(
      r##"{ "foo": "#ffffff" }"##,
      &format!("theme `{broken}` sets an unknown color `foo`"),
    );

    case(
      r#"{ "ink": "baz" }"#,
      &format!(
        "failed to parse theme `{broken}`: invalid color `baz`, expected \
         `#rrggbb` or `#rrggbbaa` at line 6 column 36"
      ),
    );

    write(&picked.with_file_name("bar.json"), "Bar", "{}");

    let mut gallery = Gallery::default();

    gallery.load(&dir, Mode::Live).unwrap_err();

    let kept = std::fs::read_to_string(&broken).unwrap();

    assert_eq!(
      gallery
        .add(&picked.with_file_name("bar.json"))
        .unwrap_err()
        .to_string(),
      format!(
        "failed to parse theme `{broken}`: invalid color `baz`, expected \
         `#rrggbb` or `#rrggbbaa` at line 6 column 36"
      ),
    );

    assert_eq!(std::fs::read_to_string(&broken).unwrap(), kept);

    assert_eq!(
      gallery.skins[built_in..]
        .iter()
        .map(|skin| (skin.id.as_str(), skin.name.as_str()))
        .collect::<Vec<(&str, &str)>>(),
      [("foo.json", "Foo")],
    );

    assert_eq!(gallery.skins[built_in].looks[0].palette.tone, Tone::Dark);

    assert_eq!(
      gallery.skins[built_in].looks[0].palette.ink_strong,
      Color::srgba(0xffee_ddff),
    );
  }
}
