use super::settlement::Settlements;
use crate::world::chronicle::{EventCtx, Process};
use serde::Deserialize;

/// A settlement is left: its buildings' age becomes the years since this
/// event, so they decay. Nobody lives there now (`town::life`).
#[derive(Deserialize, Debug)]
pub struct Abandon {
    settlement: String,
}

impl Process for Abandon {
    fn apply(&self, cx: &mut EventCtx) -> Result<String, String> {
        let settlement = &self.settlement;
        let years = (-cx.year) as f32;
        cx.state.get::<crate::world::town::life::Lives>().0.retain(|t| t.name != *settlement);
        match cx.state.get::<Settlements>().0.get(settlement) {
            Some(list) => {
                for &k in list {
                    cx.placed[k].age = years;
                }
                Ok(format!("{settlement} left {years} years ago ({} buildings decay)", list.len()))
            }
            None => {
                cx.warnings.push(format!("abandon: unknown settlement {settlement}"));
                Ok("skipped".into())
            }
        }
    }
}
