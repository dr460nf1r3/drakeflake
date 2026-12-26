use drakeflake_units::{Manager, Unit};
use qtbridge::QModelItem;
use serde::Serialize;

use super::UnitsModel;
use crate::hub::units::UnitKey;
use crate::models::replace_rows;

const OF_SYSTEM: &str = "system";
const OF_USER: &str = "user";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, QModelItem)]
pub struct UnitRow {
    pub key: String,
    pub unit: String,
    pub description: String,
    /// Empty for a unit of another host.
    pub active: String,
    pub sub: String,
    pub of_user: bool,
    pub failing: bool,
    /// It fails since the last switch.
    pub fresh: bool,
}

impl UnitsModel {
    pub(super) fn refresh(&mut self) {
        let rows = self.build_rows();
        replace_rows(self, rows);
        self.bump();
    }

    fn build_rows(&self) -> Vec<UnitRow> {
        let mut rows: Vec<UnitRow> = self
            .all_rows()
            .into_iter()
            .filter(|(key, row)| self.shows(key, row))
            .map(|(_, row)| row)
            .collect();

        rows.sort_by(|left, right| {
            let rank = |row: &UnitRow| (!row.fresh, !row.failing);

            rank(left)
                .cmp(&rank(right))
                .then_with(|| left.unit.cmp(&right.unit))
                .then_with(|| left.of_user.cmp(&right.of_user))
        });

        rows
    }

    fn all_rows(&self) -> Vec<(UnitKey, UnitRow)> {
        let Some(units) = &self.units else {
            return self
                .definitions
                .iter()
                .filter(|_| self.elsewhere)
                .flat_map(|definitions| definitions.units())
                .map(|key| (key.clone(), row(key)))
                .collect();
        };

        let mut rows: Vec<(UnitKey, UnitRow)> = units
            .iter()
            .map(|(manager, unit)| self.loaded_row(*manager, unit))
            .collect();

        rows.sort_by(|(left, _), (right, _)| left.cmp(right));

        // systemd forgets a unit that never ran.
        let idle: Vec<(UnitKey, UnitRow)> = self
            .installed
            .iter()
            .filter(|key| rows.binary_search_by(|(known, _)| known.cmp(key)).is_err())
            .map(|key| {
                let idle = UnitRow {
                    active: "inactive".to_owned(),
                    sub: "dead".to_owned(),
                    ..row(key)
                };

                (key.clone(), idle)
            })
            .collect();

        rows.extend(idle);
        rows
    }

    fn loaded_row(&self, manager: Manager, unit: &Unit) -> (UnitKey, UnitRow) {
        let key = UnitKey {
            manager,
            name: unit.name.clone(),
        };

        let loaded = UnitRow {
            description: unit.description.clone(),
            active: unit.active.clone(),
            sub: unit.sub.clone(),
            failing: unit.is_failing(),
            fresh: self.new_failures.contains(&key),
            ..row(&key)
        };

        (key, loaded)
    }

    fn shows(&self, key: &UnitKey, row: &UnitRow) -> bool {
        let is_wanted = self.with_all || row.failing || row.fresh || {
            matches!(key.name.parts().1, "service" | "timer")
                && self
                    .definitions
                    .as_ref()
                    .is_none_or(|definitions| definitions.contains(key))
        };

        is_wanted
            && (row.unit.to_lowercase().contains(&self.query)
                || row.description.to_lowercase().contains(&self.query))
    }
}

fn row(key: &UnitKey) -> UnitRow {
    UnitRow {
        key: key_text(key),
        unit: key.name.as_str().to_owned(),
        of_user: key.manager == Manager::User,
        ..UnitRow::default()
    }
}

/// The same name can be a unit of the system and one of the user.
pub fn key_text(key: &UnitKey) -> String {
    let manager = match key.manager {
        Manager::System => OF_SYSTEM,
        Manager::User => OF_USER,
    };

    format!("{manager}:{}", key.name)
}

pub fn parse_key(text: &str) -> Option<UnitKey> {
    let (manager, name) = text.split_once(':')?;

    Some(UnitKey {
        manager: match manager {
            OF_SYSTEM => Manager::System,
            OF_USER => Manager::User,
            _ => return None,
        },
        name: name.parse().ok()?,
    })
}
