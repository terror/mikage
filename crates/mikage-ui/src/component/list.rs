use super::*;

pub(crate) struct List(pub(crate) Vec<String>);

impl Display for List {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self.0.as_slice() {
      [] => Ok(()),
      [one] => write!(f, "{one}"),
      [first, second] => write!(f, "{first} and {second}"),
      [rest @ .., last] => write!(f, "{}, and {last}", rest.join(", ")),
    }
  }
}
