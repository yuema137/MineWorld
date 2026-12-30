//! From a fact to filings (`ARC-411`): whom the archive asks, about what, and what it refuses.

use mineworld_archive_filing::{
    Filed, Filer, Filing, Statement, TEXT_MAX_BYTES, TITLE_PARTS_MAX, TITLE_WORDS_MAX_BYTES,
    TitlePart, VALUES_MAX, registered_filers,
};
use mineworld_contracts::{
    EntityType, EventEnvelope, EventTypeId, Rejection, RejectionCode, Visibility, Wording,
    WordingRef,
};
use mineworld_kernel::{KernelError, WorldRead};

use crate::system::refused;

/// A pack filed something that breaks the rules of a [`Filing`].
pub const FILING_REFUSED: RejectionCode = RejectionCode::from_static("archive-filing-refused");

/// Every kind of fact some registered filer reads.
pub(crate) fn filed_kinds() -> Vec<EventTypeId> {
    registered_filers()
        .iter()
        .flat_map(|filer| filer.kinds())
        .collect()
}

/// Whether `filer` may see `fact`: its own pack stated it, and it is for everybody, or it is internal
/// and of a kind stated for the record. A fact for somebody in particular is never shown.
fn may_see(filer: &dyn Filer, fact: &EventEnvelope) -> bool {
    let own = *fact.provenance().emitted_by() == filer.system();
    let open = match fact.visibility() {
        Visibility::Public => true,
        Visibility::SystemInternal => filer.for_the_record().contains(fact.event_type()),
        _ => false,
    };
    own && open && filer.kinds().contains(fact.event_type())
}

/// What `fact` leaves in the records, checked.
pub(crate) fn filings(
    world: &WorldRead<'_>,
    fact: &EventEnvelope,
) -> Result<Vec<Filing>, KernelError> {
    let Some(filer) = registered_filers()
        .iter()
        .find(|filer| may_see(filer.as_ref(), fact))
    else {
        return Ok(Vec::new());
    };
    let filings = filer.file(fact, world);
    let topics = filer.topics();
    for filing in &filings {
        let broken = if topics.contains(&filing.topic) {
            broken(world, filing)
        } else {
            Some("a topic it does not declare".to_owned())
        };
        if let Some(broken) = broken {
            let detail = format!(
                "'{}' filed '{}' under '{}' with {broken}",
                filer.system(),
                filing.key,
                filing.topic
            );
            return Err(refused(
                fact.event_type().clone(),
                Rejection::System {
                    code: FILING_REFUSED,
                    detail: Some(detail),
                },
            ));
        }
    }
    Ok(filings)
}

/// What is wrong with a filing, worded; none when nothing is.
fn broken(world: &WorldRead<'_>, filing: &Filing) -> Option<String> {
    let Filed::Current(statement) = &filing.filed else {
        return None;
    };
    broken_title(world, statement).or_else(|| broken_text(statement))
}

fn broken_title(world: &WorldRead<'_>, statement: &Statement) -> Option<String> {
    let parts = &statement.title;
    if parts.is_empty() || parts.len() > TITLE_PARTS_MAX {
        return Some(format!(
            "a title of {} parts; 1 to {TITLE_PARTS_MAX} are allowed",
            parts.len()
        ));
    }
    let words: usize = parts
        .iter()
        .map(|part| match part {
            TitlePart::Words(words) => words.len(),
            TitlePart::Quoted(_) | TitlePart::Name(_) => 0,
        })
        .sum();
    if words > TITLE_WORDS_MAX_BYTES {
        return Some(format!(
            "{words} bytes of fixed words in its title; {TITLE_WORDS_MAX_BYTES} is the most"
        ));
    }
    let named = |entity| {
        let record = world.entity(entity);
        matches!(
            record.map(|record| record.entity_type()),
            Some(EntityType::Place | EntityType::Organization)
        )
    };
    parts
        .iter()
        .any(|part| matches!(part, TitlePart::Name(entity) if !named(*entity)))
        .then(|| "a name that is not a Place's or an Organization's".to_owned())
}

fn broken_text(statement: &Statement) -> Option<String> {
    let (length, count) = (statement.text.len(), statement.values.len());
    if length > TEXT_MAX_BYTES {
        return Some(format!(
            "a text of {length} bytes; {TEXT_MAX_BYTES} is the most"
        ));
    }
    if count > VALUES_MAX {
        return Some(format!("{count} values; {VALUES_MAX} is the most"));
    }
    let entity = |value: &WordingRef| matches!(value, WordingRef::Entity { .. });
    if statement.values.iter().any(entity) {
        return Some("an entity among its values; only a title holds names".to_owned());
    }
    Wording::new(statement.text.clone(), statement.values.clone())
        .err()
        .map(|error| format!("a text that is not a wording: {error}"))
}
