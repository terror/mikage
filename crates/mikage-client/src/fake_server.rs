use {
  super::*,
  tokio::net::{TcpListener, TcpStream},
  tungstenite::handshake::server,
};

pub(crate) struct FakeServer(WebSocketStream<TcpStream>);

impl FakeServer {
  pub(crate) async fn accept(listener: &TcpListener, build: &str) -> Self {
    let (stream, _) = listener.accept().await.unwrap();

    let websocket = tokio_tungstenite::accept_hdr_async(
      stream,
      |request: &server::Request, response: server::Response| {
        assert_eq!(request.headers()[header::AUTHORIZATION], "Bearer foo");
        Ok(response)
      },
    )
    .await
    .unwrap();

    let mut server = Self(websocket);

    server
      .reply(ServerMessage::Hello(Hello {
        build: build.into(),
        pid: 0,
        version: "bar".into(),
      }))
      .await;

    server
  }

  pub(crate) async fn close(mut self) {
    self.0.close(None).await.unwrap();
  }

  pub(crate) async fn drain(mut self) {
    while let Some(Ok(_)) = self.0.next().await {}
  }

  pub(crate) async fn expect(&mut self, expected: &ClientMessage) {
    assert_eq!(self.recv().await.as_ref(), Some(expected));
  }

  pub(crate) async fn listen() -> (TcpListener, SocketAddr) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();

    let address = listener.local_addr().unwrap();

    (listener, address)
  }

  pub(crate) async fn recv(&mut self) -> Option<ClientMessage> {
    let Some(Ok(Message::Text(text))) = self.0.next().await else {
      return None;
    };

    match serde_json::from_str(&text).unwrap() {
      ClientMessage::Command {
        command,
        id,
        request,
      } => {
        assert!(request.is_some());
        Some(ClientMessage::Command {
          command,
          id,
          request: None,
        })
      }
      message @ (ClientMessage::Shutdown { .. }
      | ClientMessage::Subscribe { .. }) => Some(message),
    }
  }

  pub(crate) async fn reply(&mut self, message: ServerMessage) {
    self
      .0
      .send(Message::text(serde_json::to_string(&message).unwrap()))
      .await
      .unwrap();
  }
}
