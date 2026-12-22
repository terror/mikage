use super::*;

pub(crate) enum Waiter {
  Answer,
  Response(oneshot::Sender<Response<Value>>),
}
