use super::*;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum NotificationMode {
  Notifications,
  NotificationsAndSound,
  #[default]
  Off,
  Sound,
}

impl NotificationMode {
  pub(crate) const ALL: [Self; 4] = all![
    Self::Off,
    Self::Notifications,
    Self::Sound,
    Self::NotificationsAndSound,
  ];

  pub(crate) fn key(self) -> &'static str {
    match self {
      Self::Notifications => "notifications",
      Self::NotificationsAndSound => "notifications-and-sound",
      Self::Off => "off",
      Self::Sound => "sound",
    }
  }

  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::Notifications => "Notifications only",
      Self::NotificationsAndSound => "Notifications with sound",
      Self::Off => "Off",
      Self::Sound => "Sound only",
    }
  }

  pub(crate) fn notifies(self) -> bool {
    match self {
      Self::Notifications | Self::NotificationsAndSound => true,
      Self::Off | Self::Sound => false,
    }
  }

  pub(crate) fn sounds(self) -> bool {
    match self {
      Self::NotificationsAndSound | Self::Sound => true,
      Self::Notifications | Self::Off => false,
    }
  }
}
