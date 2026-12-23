use super::*;

pub(crate) struct Github {
  pub(crate) url: String,
}

impl Github {
  const AGENT: &str = "mikage";

  const LATEST: &str =
    "https://api.github.com/repos/terror/mikage/releases/latest";

  const TIMEOUT: Duration = Duration::from_secs(10);

  async fn fetch(&self) -> Result<Version> {
    let context = error::ReleaseRequest { url: &self.url };

    let body = reqwest::Client::builder()
      .user_agent(Self::AGENT)
      .timeout(Self::TIMEOUT)
      .build()
      .context(context)?
      .get(&self.url)
      .send()
      .await
      .context(context)?
      .error_for_status()
      .context(context)?
      .bytes()
      .await
      .context(context)?;

    serde_json::from_slice::<Value>(&body)
      .ok()
      .and_then(|release| release.get("tag_name")?.as_str()?.parse().ok())
      .context(error::ReleaseTag { url: &self.url })
  }

  fn get(&self) -> Result<Version> {
    tokio::runtime::Builder::new_current_thread()
      .enable_all()
      .build()
      .context(error::Runtime)?
      .block_on(self.fetch())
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
          "GET /foo HTTP/1.1".into(),
          "accept: */*".into(),
          format!(
            "host: {}",
            url.trim_start_matches("http://").trim_end_matches("/foo"),
          ),
          "user-agent: mikage".into(),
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
      Err("failed to ask `URL` for the latest release"),
    );
  }
}
