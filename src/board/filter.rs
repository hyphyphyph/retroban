use super::{Card, Priority};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PriorityFilter {
    #[default]
    All,
    Only(Priority),
}

impl PriorityFilter {
    pub const ALL: [Self; 4] = [
        Self::All,
        Self::Only(Priority::Low),
        Self::Only(Priority::Medium),
        Self::Only(Priority::High),
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Only(priority) => priority.label(),
        }
    }
}

/// The search text and priority filter that choose which cards are shown.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CardFilter {
    pub search: String,
    pub priority: PriorityFilter,
}

impl CardFilter {
    pub fn is_active(&self) -> bool {
        !self.search.trim().is_empty() || self.priority != PriorityFilter::All
    }

    pub fn matches(&self, card: &Card) -> bool {
        let priority = match self.priority {
            PriorityFilter::All => true,
            PriorityFilter::Only(priority) => card.priority == priority,
        };
        priority && self.matches_search(card)
    }

    fn matches_search(&self, card: &Card) -> bool {
        let needle = self.search.trim().to_lowercase();
        needle.is_empty()
            || card.title.to_lowercase().contains(&needle)
            || card
                .description
                .as_ref()
                .is_some_and(|text| text.to_lowercase().contains(&needle))
    }
}
