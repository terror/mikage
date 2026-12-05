use {
  serde::{Deserialize, de::DeserializeOwned},
  snafu::{OptionExt, ResultExt, Snafu, ensure},
  std::{
    backtrace::Backtrace,
    io,
    net::{IpAddr, Ipv4Addr, SocketAddr},
    path::PathBuf,
    process::Stdio,
    time::Duration,
  },
  tokio::{process::Command, time::timeout},
};

#[cfg(test)]
use {indoc::indoc, mikage_test::TestTailscale};

pub use {
  error::Error, machine::Machine, peer::Peer, profile::Profile, status::Status,
  tailscale::Tailscale, user_id::UserId, whois::Whois,
};

mod error;
mod machine;
mod peer;
mod profile;
mod status;
mod tailscale;
mod user_id;
mod whois;

type Result<T = (), E = Error> = std::result::Result<T, E>;
