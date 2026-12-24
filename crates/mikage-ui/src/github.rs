use super::*;

pub(crate) struct Github {
  pub(crate) url: String,
}

impl Github {
  pub(crate) const AGENT: &str = "mikage";

  const LATEST: &str =
    "https://api.github.com/repos/terror/mikage/releases/latest";

  const TIMEOUT: Duration = Duration::from_secs(10);

  fn get(&self) -> Result<Version> {
    let response = transport::Transport::get(
      &UreqTransport::new(),
      &HttpRequest {
        headers: vec![("User-Agent".into(), Self::AGENT.into())],
        timeout: Some(Self::TIMEOUT),
        url: self.url.clone(),
      },
    )
    .context(error::ReleaseRequest { url: &self.url })?;

    ensure!(
      response.status == 200,
      error::ReleaseStatus {
        status: response.status,
        url: &self.url,
      },
    );

    serde_json::from_reader::<_, Value>(response.body)
      .ok()
      .and_then(|release| release.get("tag_name")?.as_str()?.parse().ok())
      .context(error::ReleaseTag { url: &self.url })
  }
}

impl Default for Github {
  fn default() -> Self {
    Self {
      url: Self::LATEST.into(),
    }
  }
}

impl Releases for Github {
  fn latest(&self, outbox: Outbox) {
    let github = Self {
      url: self.url.clone(),
    };

    thread::spawn(move || {
      outbox.send(Message::Latest(github.get().ok()));
    });
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    std::{
      io::{BufRead, BufReader, Write},
      net::TcpListener,
    },
  };

  #[test]
  fn get() {
    #[track_caller]
    fn case(response: &'static str, expected: std::result::Result<&str, &str>) {
      let listener = TcpListener::bind("127.0.0.1:0").unwrap();

      let url = format!("http://{}/foo", listener.local_addr().unwrap());

      let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();

        let request = BufReader::new(&stream)
          .lines()
          .map(std::result::Result::unwrap)
          .take_while(|line| !line.is_empty())
          .collect::<Vec<String>>();

        stream.write_all(response.as_bytes()).unwrap();

        request
      });

      let actual = Github { url: url.clone() }
        .get()
        .map(|version| version.to_string())
        .map_err(|error| error.to_string());

      assert_eq!(
        actual,
        expected
          .map(Into::into)
          .map_err(|error| error.replace("URL", &url)),
      );

      let mut request = server.join().unwrap();

      request.sort();

      assert_eq!(
        request,
        [
          "Connection: keep-alive".into(),
          "GET /foo HTTP/1.1".into(),
          format!(
            "Host: {}",
            url.trim_start_matches("http://").trim_end_matches("/foo"),
          ),
          "User-Agent: mikage".into(),
        ],
      );
    }

    case(
      "HTTP/1.1 200 OK\r\ncontent-length: 20\r\n\r\n{\"tag_name\":\"1.2.3\"}",
      Ok("1.2.3"),
    );

    case(
      "HTTP/1.1 200 OK\r\ncontent-length: 18\r\n\r\n{\"tag_name\":\"foo\"}",
      Err("release feed `URL` names no version"),
    );

    case(
      "HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\n\r\n",
      Err("release feed `URL` answered with status 404"),
    );
  }
}
