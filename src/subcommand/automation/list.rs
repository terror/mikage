use super::*;

#[derive(Parser)]
pub(crate) struct List {
  #[arg(long, help = "Print JSON")]
  json: bool,
}

#[derive(Serialize)]
struct Listed<'a> {
  #[serde(flatten)]
  automation: &'a Automation,
  id: AutomationId,
}

impl List {
  pub(crate) fn run(self, remote: &Remote) {
    let listed = remote
      .state
      .automations()
      .iter()
      .map(|(id, automation)| Listed {
        automation,
        id: *id,
      })
      .collect::<Vec<Listed>>();

    if self.json {
      json(&listed);
      return;
    }

    for Listed { automation, id } in listed {
      let status = if automation.paused {
        "paused"
      } else {
        "active"
      };

      let next = automation
        .next
        .map_or_else(|| "-".into(), |next| next.to_string());

      println!(
        "{id}  {status:6}  {next:24}  {}  {}",
        automation.spec.schedule, automation.spec.title,
      );
    }
  }
}
