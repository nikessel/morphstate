// Another crate cannot add a state to a list.
use morphstate_user2021::machines::order::Stage;

pub struct Returned;

impl Stage for Returned {}

fn main() {}
