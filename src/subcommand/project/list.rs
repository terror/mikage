use super::*;

#[derive(Parser)]
pub(crate) struct List {
  #[arg(long, help = "Print JSON")]
  json: bool,
}

#[derive(Serialize)]
struct Listed<'a> {
  id: ProjectId,
  #[serde(flatten)]
  project: &'a Project,
  threads: usize,
}

impl List {
  #[expect(clippy::unused_async, clippy::unused_async_trait_impl)]
  pub(crate) async fn run(self, remote: Remote) -> Result {
    let listed = remote
      .state
      .projects()
      .iter()
      .map(|(id, project)| Listed {
        id: *id,
        project,
        threads: remote
          .state
          .threads()
          .values()
          .filter(|thread| thread.project == *id)
          .count(),
      })
      .collect::<Vec<Listed>>();

    if self.json {
      json(&listed);
      return Ok(());
    }

    for Listed {
      id,
      project,
      threads,
    } in listed
    {
      println!("{id}  {threads:>3}  {}  {}", project.name, project.root);
    }

    Ok(())
  }
}
