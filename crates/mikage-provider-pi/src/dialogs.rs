use super::*;

pub(crate) type Dialogs = Arc<Mutex<HashMap<ApprovalId, (String, Dialog)>>>;
