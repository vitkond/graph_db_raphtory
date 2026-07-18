use std::collections::HashMap;

use raphtory::core::{ArcStr, Prop};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisputeFacts {
    pub dispute: HashMap<ArcStr, Prop>,
    pub order: HashMap<ArcStr, Prop>,
    pub customer: HashMap<ArcStr, Prop>,
}
