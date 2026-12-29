pub mod scores;
pub mod users;
// sea-orm writes `pub enum Relation {}` for tables with no relations.
#[allow(unknown_lints, clippy::empty_enums)]
pub mod _entities;
