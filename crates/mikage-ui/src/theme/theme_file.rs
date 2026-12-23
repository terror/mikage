use super::*;

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct ThemeFile {
  accent: HexColor,
  appearance: Tone,
  canvas: HexColor,
  #[serde(default)]
  colors: BTreeMap<String, HexColor>,
  name: String,
}

impl ThemeFile {
  pub(crate) const NAME: &str = "theme";

  pub(crate) fn load(path: &Utf8Path) -> Result<Skin> {
    Self::parse(path, &Self::read(path)?)
  }

  pub(crate) fn parse(path: &Utf8Path, json: &str) -> Result<Skin> {
    let file =
      serde_json::from_str::<Self>(json).context(error::ThemeParse { path })?;

    let mut tokens = Palette::tokens(file.appearance);

    for role in file.colors.keys() {
      ensure!(tokens.role(role).is_some(), error::ThemeRole { path, role });
    }

    let seed = Seed {
      accent: file.accent.0,
      canvas: file.canvas.0,
      colors: file
        .colors
        .into_iter()
        .map(|(role, color)| (role, color.0))
        .collect(),
      tone: file.appearance,
    };

    Ok(Skin::new(
      path.with_extension("json").file_name().unwrap_or_default(),
      file.name,
      [Look::new(&seed)],
    ))
  }

  pub(crate) fn read(path: &Utf8Path) -> Result<String> {
    std::fs::read_to_string(path).context(error::ConfigRead {
      name: Self::NAME,
      path,
    })
  }
}
