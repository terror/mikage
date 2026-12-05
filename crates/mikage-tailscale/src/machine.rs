use super::*;

#[derive(Debug, Deserialize, PartialEq)]
pub struct Machine {
  #[serde(rename = "TailscaleIPs")]
  pub addresses: Option<Vec<IpAddr>>,
  #[serde(rename = "UserID")]
  pub user: UserId,
}

impl Machine {
  pub fn address(&self) -> Result<Ipv4Addr> {
    self
      .addresses
      .iter()
      .flatten()
      .find_map(|address| match address {
        IpAddr::V4(address) => Some(*address),
        IpAddr::V6(_) => None,
      })
      .context(error::Address)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn address() {
    #[track_caller]
    fn case(addresses: Option<&[&str]>, expected: Result<&str, &str>) {
      assert_eq!(
        Machine {
          addresses: addresses.map(|addresses| {
            addresses
              .iter()
              .map(|address| address.parse().unwrap())
              .collect()
          }),
          user: UserId(1),
        }
        .address()
        .map(|address| address.to_string())
        .map_err(|error| error.to_string()),
        expected.map(Into::into).map_err(Into::into),
      );
    }

    case(
      Some(&["fd7a::1", "100.64.0.1", "100.64.0.2"]),
      Ok("100.64.0.1"),
    );
    case(Some(&["fd7a::1"]), Err("tailscale has no IPv4 address"));
    case(Some(&[]), Err("tailscale has no IPv4 address"));
    case(None, Err("tailscale has no IPv4 address"));
  }
}
