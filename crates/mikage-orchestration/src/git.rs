use super::*;

pub(crate) static GIT: LazyLock<PathBuf> = LazyLock::new(|| {
  std::env::var_os("PATH")
    .iter()
    .flat_map(std::env::split_paths)
    .map(|directory| directory.join("git"))
    .find(|path| {
      path.is_absolute()
        && path.metadata().is_ok_and(|metadata| {
          metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
        })
    })
    .unwrap_or_else(|| "git".into())
});
