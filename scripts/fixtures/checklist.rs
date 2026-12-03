//! Checklist: a list of actions every person follows the same way, in sections.

use crate::features::tags::domain::tag::TagId;

crate::id_newtype!(ChecklistId);
crate::id_newtype!(SectionId);

/// A checklist every person reads (no owner: it is shared). It owns its sections and points at a
/// tag by id.
#[derive(Debug, Clone, PartialEq)]
pub struct Checklist {
    pub id: ChecklistId,
    pub title: String,
    pub tag: TagId,
    pub sections: Vec<Section>,
}

/// One section of a checklist, with an id of its own. It may have a note, keywords (plain text),
/// a time box, and its actions, which have no id of their own.
#[derive(Debug, Clone, PartialEq)]
pub struct Section {
    pub id: SectionId,
    pub heading: String,
    pub note: Option<String>,
    pub keywords: Vec<String>,
    pub time_box: Option<TimeBox>,
    pub actions: Vec<Action>,
}

/// How long a section should take: a value kept in its section's row.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeBox {
    pub minutes: u32,
    pub strict: bool,
}

/// One action of a section, in order, known by its place.
#[derive(Debug, Clone, PartialEq)]
pub struct Action {
    pub text: String,
    pub check: Check,
    pub needs: Needs,
}

/// How a person checks an action is done.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Check {
    ByEye,
    Measured,
}

/// What an action needs before it starts: nothing (it is ready), the work of a tag, or an amount
/// of supplies. An enum whose variants may hold data, kept in its action's row.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Needs {
    Ready,
    WorkOf { tag: TagId },
    Supplies { amount: Amount },
}

/// How much of something: a value kept inside the variant that holds it (`Needs::Supplies`), so
/// in its action's row too.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Amount {
    pub count: u32,
    pub unit: Unit,
}

/// What an amount counts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Unit {
    Pieces,
    Boxes,
}
