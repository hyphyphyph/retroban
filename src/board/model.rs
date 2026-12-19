use serde::{Deserialize, Serialize};

use super::{Card, CardId};

/// The three fixed columns, in board order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Column {
    #[default]
    ToDo,
    Doing,
    Done,
}

impl Column {
    pub const ALL: [Self; 3] = [Self::ToDo, Self::Doing, Self::Done];

    pub fn name(self) -> &'static str {
        match self {
            Self::ToDo => "To Do",
            Self::Doing => "Doing",
            Self::Done => "Done",
        }
    }
}

/// The ordered cards of each column, the first card at the top.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Board {
    columns: [Vec<Card>; 3],
}

impl Board {
    pub fn cards(&self, column: Column) -> &[Card] {
        &self.columns[column as usize]
    }

    pub(super) fn cards_mut(&mut self, column: Column) -> &mut Vec<Card> {
        &mut self.columns[column as usize]
    }

    pub fn is_empty(&self) -> bool {
        self.columns.iter().all(Vec::is_empty)
    }

    /// The column and index where a card stands.
    pub fn position(&self, id: &CardId) -> Option<(Column, usize)> {
        Column::ALL.into_iter().find_map(|column| {
            let index = self.cards(column).iter().position(|card| card.id == *id)?;
            Some((column, index))
        })
    }

    pub fn card(&self, id: &CardId) -> Option<&Card> {
        let (column, index) = self.position(id)?;
        self.cards(column).get(index)
    }
}
