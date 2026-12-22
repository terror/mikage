use super::*;

#[derive(Default)]
pub(crate) struct Monitor(tokio::sync::Mutex<Option<System>>);

impl Monitor {
  pub(crate) async fn sample(&self, data: &Utf8Path) -> Result<Machine> {
    let mut system = self.0.lock().await;

    let system = if let Some(system) = &mut *system {
      system
    } else {
      let new = System::new_with_specifics(
        RefreshKind::nothing().with_cpu(CpuRefreshKind::nothing().with_usage()),
      )
      .context(error::Machine)?;

      tokio::time::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL).await;

      system.insert(new)
    };

    system.refresh_cpu_usage();

    system.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());

    let disk = rustix::fs::statvfs(data.as_std_path())
      .map_err(io::Error::from)
      .context(error::Disk { path: data })?;

    let host = System::host_name().context(error::Machine)?;

    Ok(Machine {
      cores: system.cpus().len(),
      cpu: system.global_cpu_usage(),
      disk: Capacity {
        total: disk.f_blocks * disk.f_frsize,
        used: disk.f_blocks.saturating_sub(disk.f_bavail) * disk.f_frsize,
      },
      host: host
        .split_once('.')
        .map_or(host.as_str(), |(name, _)| name)
        .into(),
      memory: Capacity {
        total: system.total_memory(),
        used: system.used_memory(),
      },
    })
  }
}
