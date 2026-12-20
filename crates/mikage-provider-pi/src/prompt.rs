use super::*;

#[derive(Debug, PartialEq, Serialize)]
pub(crate) struct Prompt {
  #[serde(skip_serializing_if = "Vec::is_empty")]
  pub(crate) images: Vec<Image>,
  pub(crate) message: String,
}

impl Prompt {
  pub(crate) fn new(
    message: String,
    attachments: Vec<mikage_provider::Content>,
  ) -> Self {
    let (files, images) = attachments.into_iter().fold(
      (Vec::new(), Vec::new()),
      |(mut files, mut images), content| {
        match content {
          mikage_provider::Content::File(attachment) => {
            files.push(format!("@{}", attachment.path()));
          }
          mikage_provider::Content::Image { data, mime } => {
            images.push(Image {
              data,
              mime_type: mime,
            });
          }
        }

        (files, images)
      },
    );

    let message = if files.is_empty() {
      message
    } else {
      format!("{message}\n\n{}", files.join("\n"))
    };

    Self { images, message }
  }
}

impl PiCommand for Prompt {
  const NAME: &'static str = "prompt";

  type Response = Option<Accepted>;
}

#[cfg(test)]
mod tests {
  use {super::*, serde_json::json};

  #[test]
  fn new() {
    #[track_caller]
    fn case(attachments: Vec<mikage_provider::Content>, expected: &Value) {
      assert_eq!(
        &serde_json::to_value(Prompt::new("foo".into(), attachments)).unwrap(),
        expected,
      );
    }

    case(Vec::new(), &json!({ "message": "foo" }));

    case(
      vec![
        mikage_provider::Content::File("/bar.rs".parse().unwrap()),
        mikage_provider::Content::File("/baz.rs".parse().unwrap()),
      ],
      &json!({ "message": "foo\n\n@/bar.rs\n@/baz.rs" }),
    );

    case(
      vec![mikage_provider::Content::Image {
        data: "bar".into(),
        mime: "image/png",
      }],
      &json!({
        "message": "foo",
        "images": [{ "type": "image", "data": "bar", "mimeType": "image/png" }],
      }),
    );
  }
}
