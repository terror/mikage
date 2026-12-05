use super::*;

#[derive(Debug, Deserialize, PartialEq)]
pub struct Whois {
  #[serde(rename = "Node")]
  pub peer: Peer,
  #[serde(rename = "UserProfile")]
  pub profile: Profile,
}

impl Whois {
  #[must_use]
  pub fn owned_by(&self, user: UserId) -> bool {
    self.profile.id == user && self.peer.tags.is_empty()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn ownership() {
    #[track_caller]
    fn case(user: u64, tags: &[&str], expected: bool) {
      assert_eq!(
        Whois {
          peer: Peer {
            tags: tags.iter().map(ToString::to_string).collect(),
          },
          profile: Profile { id: UserId(user) },
        }
        .owned_by(UserId(1)),
        expected,
      );
    }

    case(1, &[], true);
    case(2, &[], false);
    case(1, &["tag:foo"], false);
  }
}
