use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loopback(SocketAddr);

impl From<Loopback> for SocketAddr {
  fn from(Loopback(address): Loopback) -> Self {
    address
  }
}

impl FromStr for Loopback {
  type Err = LoopbackError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    let address = s.parse::<SocketAddr>()?;

    let ip = address.ip().to_canonical();

    ensure!(ip.is_loopback(), loopback_error::Remote { address });

    Ok(Self(SocketAddr::new(ip, address.port())))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn from_str() {
    #[track_caller]
    fn case(s: &str, expected: Result<&str, &str>) {
      assert_eq!(
        s.parse::<Loopback>().map_err(|error| error.to_string()),
        expected
          .map(|address| Loopback(address.parse().unwrap()))
          .map_err(str::to_owned),
      );
    }

    #[track_caller]
    fn remote(s: &str) {
      case(
        s,
        Err(&format!(
          "refusing to listen on `{s}`, which other machines can reach: use \
           a loopback address such as `127.0.0.1`",
        )),
      );
    }

    case("127.0.0.1:0", Ok("127.0.0.1:0"));
    case("127.0.0.2:1", Ok("127.0.0.2:1"));
    case("[::1]:1", Ok("[::1]:1"));
    case("[::ffff:127.0.0.1]:1", Ok("127.0.0.1:1"));
    case("foo", Err("invalid socket address syntax"));

    remote("0.0.0.0:1");
    remote("192.0.2.1:1");
    remote("[::]:1");
    remote("[2001:db8::1]:1");
    remote("[::ffff:0.0.0.0]:1");
    remote("[::ffff:192.0.2.1]:1");
  }
}
