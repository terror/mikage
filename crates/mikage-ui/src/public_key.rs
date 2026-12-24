use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PublicKey(pub(crate) [u8; 32]);

impl PublicKey {
  pub(crate) const TRUSTED: [Self; 2] = [
    Self::new(
      "45720e04004df5333ce742b08f5832ce41c69f8fe5980c1ad98a74a47f5021c7",
    ),
    Self::new(
      "d7c1e078664592151546b0833b6daef28df579e6b0dff9d1ae93d308baf90741",
    ),
  ];

  const fn decode(hex: &str) -> Option<[u8; 32]> {
    let hex = hex.as_bytes();

    if hex.len() != 64 {
      return None;
    }

    let mut key = [0; 32];

    let mut i = 0;

    while i < hex.len() {
      let digit = match hex[i] {
        byte @ b'0'..=b'9' => byte - b'0',
        byte @ b'a'..=b'f' => byte - b'a' + 10,
        _ => return None,
      };

      key[i / 2] = key[i / 2] << 4 | digit;

      i += 1;
    }

    Some(key)
  }

  const fn new(hex: &str) -> Self {
    match Self::decode(hex) {
      Some(key) => Self(key),
      None => panic!("invalid update public key"),
    }
  }

  pub(crate) fn policy(keys: &[Self]) -> TrustPolicy {
    TrustPolicy {
      ed25519_public_keys: keys.iter().map(|key| key.0).collect(),
      enforce_monotonic_sequence: true,
      mac_team: MacTeamPolicy::Disabled,
      signature_mode: SignatureMode::Required,
      ..TrustPolicy::default()
    }
  }
}

impl FromStr for PublicKey {
  type Err = Error;

  fn from_str(hex: &str) -> Result<Self> {
    Self::decode(hex)
      .map(Self)
      .context(error::PublicKey { key: hex })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn trusted() {
    #[track_caller]
    fn case(hex: &str, expected: std::result::Result<[u8; 32], &str>) {
      assert_eq!(
        hex
          .parse::<PublicKey>()
          .map(|key| key.0)
          .map_err(|error| error.to_string()),
        expected.map_err(Into::into),
      );
    }

    assert_eq!(
      PublicKey::TRUSTED.map(|key| key.0),
      [
        [
          69, 114, 14, 4, 0, 77, 245, 51, 60, 231, 66, 176, 143, 88, 50, 206,
          65, 198, 159, 143, 229, 152, 12, 26, 217, 138, 116, 164, 127, 80, 33,
          199,
        ],
        [
          215, 193, 224, 120, 102, 69, 146, 21, 21, 70, 176, 131, 59, 109, 174,
          242, 141, 245, 121, 230, 176, 223, 249, 209, 174, 147, 211, 8, 186,
          249, 7, 65,
        ],
      ],
    );

    case(
      "45720e04004df5333ce742b08f5832ce41c69f8fe5980c1ad98a74a47f5021c7",
      Ok(PublicKey::TRUSTED[0].0),
    );

    case(
      "d7c1e078664592151546b0833b6daef28df579e6b0dff9d1ae93d308baf90741",
      Ok(PublicKey::TRUSTED[1].0),
    );

    case(&"0f".repeat(32), Ok([15; 32]));

    case("0f", Err("invalid update public key `0f`"));

    case(
      &"0G".repeat(32),
      Err(&format!("invalid update public key `{}`", "0G".repeat(32))),
    );

    case(
      &"é".repeat(32),
      Err(&format!("invalid update public key `{}`", "é".repeat(32))),
    );
  }
}
