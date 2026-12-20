use super::*;

#[derive(Debug)]
pub(crate) struct AutomationForm {
  pub(crate) config: BTreeMap<String, String>,
  pub(crate) days: [bool; 7],
  pub(crate) destination: Destination,
  pub(crate) editing: Option<AutomationId>,
  pub(crate) error: Option<String>,
  pub(crate) harness: Option<HarnessName>,
  pub(crate) kind: ScheduleKind,
  pub(crate) open: bool,
  pub(crate) project: Option<ProjectId>,
  pub(crate) prompt: TextEdit,
  pub(crate) schedule: TextEdit,
  pub(crate) time: TextEdit,
  pub(crate) title: TextEdit,
}

impl AutomationForm {
  const TITLE: usize = 60;

  const WEEKDAYS: [bool; 7] = [false, true, true, true, true, true, false];

  fn clock(text: &str) -> Option<(u32, u32)> {
    let text = text.trim().to_ascii_lowercase();

    let (clock, meridiem) = if let Some(clock) = text.strip_suffix("am") {
      (clock.trim_end(), Some(false))
    } else if let Some(clock) = text.strip_suffix("pm") {
      (clock.trim_end(), Some(true))
    } else {
      (text.as_str(), None)
    };

    let (hour, minute) = clock.split_once(':').unwrap_or((clock, "0"));

    let hour = hour.parse::<u32>().ok()?;

    let minute = minute.parse::<u32>().ok()?;

    let hour = match (meridiem, hour) {
      (None, 0..=23) | (Some(false), 1..=11) | (Some(true), 12) => hour,
      (Some(false), 12) => 0,
      (Some(true), 1..=11) => hour + 12,
      _ => return None,
    };

    (minute < 60).then_some((hour, minute))
  }

  fn daily(expression: &str) -> Option<(String, [bool; 7])> {
    let [minute, hour, "*", "*", days] =
      expression.split(' ').collect::<Vec<&str>>()[..]
    else {
      return None;
    };

    let minute = minute.parse::<u32>().ok().filter(|minute| *minute < 60)?;

    let hour = hour.parse::<u32>().ok().filter(|hour| *hour < 24)?;

    Some((automations::clock(hour, minute), Self::parse_days(days)?))
  }

  pub(crate) fn edit(id: AutomationId, spec: &AutomationSpec) -> Self {
    Self {
      config: spec.config.clone(),
      destination: spec.destination,
      editing: Some(id),
      harness: Some(spec.harness.clone()),
      open: true,
      project: Some(spec.project),
      prompt: TextEdit::new(&spec.prompt),
      title: TextEdit::new(&spec.title),
      ..Self::default()
    }
    .with_schedule(&spec.schedule)
  }

  fn format_days(days: [bool; 7]) -> Option<String> {
    let chosen = (0..7).filter(|day| days[*day]).collect::<Vec<usize>>();

    match chosen.as_slice() {
      [] => None,
      [0, 1, 2, 3, 4, 5, 6] => Some("*".into()),
      [1, 2, 3, 4, 5] => Some("1-5".into()),
      chosen => Some(
        chosen
          .iter()
          .map(ToString::to_string)
          .collect::<Vec<String>>()
          .join(","),
      ),
    }
  }

  pub(crate) fn new(open: bool) -> Self {
    Self {
      open,
      ..Self::default()
    }
  }

  fn parse_days(field: &str) -> Option<[bool; 7]> {
    let mut days = [false; 7];

    for part in field.split(',') {
      let (start, end) = match part {
        "*" => (0, 6),
        part => {
          if let Some((start, end)) = part.split_once('-') {
            (start.parse::<usize>().ok()?, end.parse::<usize>().ok()?)
          } else {
            let day = part.parse::<usize>().ok()?;
            (day, day)
          }
        }
      };

      if start > end || end > 7 {
        return None;
      }

      for day in start..=end {
        days[day % 7] = true;
      }
    }

    Some(days)
  }

  fn schedule(&self) -> Result<Schedule, String> {
    let text = self.schedule.text.trim();

    match self.kind {
      ScheduleKind::Cron => Ok(Schedule::Cron {
        expression: text
          .parse()
          .map_err(|error: CronError| error.to_string())?,
      }),
      ScheduleKind::Daily => {
        let (hour, minute) = Self::clock(&self.time.text)
          .ok_or("Enter a time such as 9:00 AM.")?;

        let days =
          Self::format_days(self.days).ok_or("Pick at least one day.")?;

        Ok(Schedule::Cron {
          expression: format!("{minute} {hour} * * {days}")
            .parse()
            .map_err(|error: CronError| error.to_string())?,
        })
      }
      ScheduleKind::Interval => text
        .parse::<NonZeroU32>()
        .map(|minutes| Schedule::Interval { minutes })
        .map_err(|_| "Enter a whole number of minutes.".into()),
      ScheduleKind::Once => Ok(Schedule::Once {
        at: text
          .parse()
          .map_err(|error: TimestampError| error.to_string())?,
      }),
    }
  }

  pub(crate) fn spec(
    &self,
    harness: HarnessName,
    project: Option<ProjectId>,
  ) -> Result<AutomationSpec, String> {
    let prompt = self.prompt.text.trim();

    if prompt.is_empty() {
      return Err("Enter a prompt.".into());
    }

    let project = project.ok_or("Open a project first.")?;

    let schedule = self.schedule()?;

    let title = match self.title.text.trim() {
      "" => prompt
        .lines()
        .next()
        .unwrap_or_default()
        .chars()
        .take(Self::TITLE)
        .collect(),
      title => title.into(),
    };

    let config = match self.destination {
      Destination::NewThread => self.config.clone(),
      Destination::Thread { .. } => BTreeMap::new(),
    };

    Ok(AutomationSpec {
      config,
      destination: self.destination,
      harness,
      project,
      prompt: prompt.into(),
      schedule,
      title,
    })
  }

  pub(crate) fn template(template: Template) -> Self {
    Self {
      open: true,
      prompt: TextEdit::new(template.prompt()),
      title: TextEdit::new(template.title()),
      ..Self::default()
    }
    .with_schedule(&template.schedule())
  }

  fn with_schedule(self, schedule: &Schedule) -> Self {
    match schedule {
      Schedule::Cron { expression } => {
        let expression = expression.to_string();

        match Self::daily(&expression) {
          Some((time, days)) => Self {
            days,
            kind: ScheduleKind::Daily,
            time: TextEdit::new(&time),
            ..self
          },
          None => Self {
            kind: ScheduleKind::Cron,
            schedule: TextEdit::new(&expression),
            ..self
          },
        }
      }
      Schedule::Interval { minutes } => Self {
        kind: ScheduleKind::Interval,
        schedule: TextEdit::new(minutes.to_string()),
        ..self
      },
      Schedule::Once { at } => Self {
        kind: ScheduleKind::Once,
        schedule: TextEdit::new(at.to_string()),
        ..self
      },
    }
  }
}

impl Default for AutomationForm {
  fn default() -> Self {
    Self {
      config: BTreeMap::new(),
      days: Self::WEEKDAYS,
      destination: Destination::NewThread,
      editing: None,
      error: None,
      harness: None,
      kind: ScheduleKind::Daily,
      open: false,
      project: None,
      prompt: TextEdit::default(),
      schedule: TextEdit::default(),
      time: TextEdit::new("9:00 AM"),
      title: TextEdit::default(),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn clock() {
    #[track_caller]
    fn case(text: &str, expected: Option<(u32, u32)>) {
      assert_eq!(AutomationForm::clock(text), expected);
    }

    case("9:00 AM", Some((9, 0)));
    case("9am", Some((9, 0)));
    case("12 am", Some((0, 0)));
    case("12:30 PM", Some((12, 30)));
    case("2:05 pm", Some((14, 5)));
    case("14:05", Some((14, 5)));
    case("13 pm", None);
    case("24:00", None);
    case("9:60", None);
    case("foo", None);
  }

  #[test]
  fn schedule() {
    #[track_caller]
    fn case(expression: &str, kind: ScheduleKind, expected: &str) {
      let form = AutomationForm::edit(
        AutomationId::generate(),
        &AutomationSpec {
          config: BTreeMap::new(),
          destination: Destination::NewThread,
          harness: "foo".parse().unwrap(),
          project: ProjectId::generate(),
          prompt: "bar".into(),
          schedule: Schedule::Cron {
            expression: expression.parse().unwrap(),
          },
          title: "baz".into(),
        },
      );

      assert_eq!(form.kind, kind);

      assert_eq!(
        form.schedule(),
        Ok(Schedule::Cron {
          expression: expected.parse().unwrap(),
        }),
      );
    }

    case("0 9 * * 1-5", ScheduleKind::Daily, "0 9 * * 1-5");
    case("30 14 * * *", ScheduleKind::Daily, "30 14 * * *");
    case("0 9 * * 0,6", ScheduleKind::Daily, "0 9 * * 0,6");
    case("0 9 * * 7", ScheduleKind::Daily, "0 9 * * 0");
    case("0 9 * * 1-3,5", ScheduleKind::Daily, "0 9 * * 1,2,3,5");
    case("0 9 * * MON", ScheduleKind::Cron, "0 9 * * MON");
    case("*/5 * * * *", ScheduleKind::Cron, "*/5 * * * *");
    case("0 9 1 * *", ScheduleKind::Cron, "0 9 1 * *");
  }
}
