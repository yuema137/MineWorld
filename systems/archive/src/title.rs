//! An entry's title, printed when it is filed (`ARC-411`): names become the words they are now, and a
//! title that is too long loses the end of a name, never of its fixed words.

use mineworld_archive_filing::TitlePart;
use mineworld_contracts::{EntityId, EntityType};
use mineworld_kernel::WorldRead;
use mineworld_naming::DisplayName;

use crate::codec;

/// The most bytes a title may have as JSON text, its quotes included: what one row of a person's
/// memory holds.
pub(crate) const TITLE_MAX_BYTES: usize = 64;

const ELLIPSIS: char = '…';

/// `parts` as one line of at most [`TITLE_MAX_BYTES`] encoded.
pub(crate) fn printed(world: &WorldRead<'_>, parts: &[TitlePart]) -> String {
    let pieces = parts
        .iter()
        .map(|part| match part {
            TitlePart::Words(words) => Piece::fixed(words),
            TitlePart::Quoted(title) => Piece::shortenable(title),
            TitlePart::Name(entity) => Piece::shortenable(&name(world, *entity)),
        })
        .collect();
    fitted(pieces, TITLE_MAX_BYTES)
}

/// What an entity is called in this world, or that it has no name.
fn name(world: &WorldRead<'_>, entity: EntityId) -> String {
    if let Some(name) = world.component::<DisplayName>(entity) {
        return name.name().as_str().to_owned();
    }
    let organization = world
        .entity(entity)
        .is_some_and(|record| record.entity_type() == EntityType::Organization);
    if organization {
        "an organization with no name".to_owned()
    } else {
        "a place with no name".to_owned()
    }
}

struct Piece {
    text: String,
    shortenable: bool,
    cut: bool,
}

impl Piece {
    fn fixed(text: &str) -> Self {
        Self {
            text: sayable(text),
            shortenable: false,
            cut: false,
        }
    }

    fn shortenable(text: &str) -> Self {
        Self {
            shortenable: true,
            ..Self::fixed(text)
        }
    }

    fn shown(&self) -> String {
        if self.cut {
            format!("{}{ELLIPSIS}", self.text.trim_end())
        } else {
            self.text.clone()
        }
    }
}

/// One line without braces, which would read as references where the title is quoted.
fn sayable(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '{' => '(',
            '}' => ')',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect()
}

/// The pieces joined, the longest name or quoted title shortened a character at a time until the line
/// has at most `most` bytes encoded.
fn fitted(mut pieces: Vec<Piece>, most: usize) -> String {
    loop {
        let line: String = pieces.iter().map(Piece::shown).collect();
        if codec::encode(&line).len() <= most {
            return line;
        }
        let longest = pieces
            .iter_mut()
            .filter(|piece| piece.shortenable && !piece.text.is_empty())
            .max_by_key(|piece| piece.text.len());
        let Some(piece) = longest else {
            return line;
        };
        piece.text.pop();
        piece.cut = true;
    }
}

/// `title` cut at its end until it has at most `room` bytes: where it is quoted in a line with a long text.
pub(crate) fn shortened(title: &str, room: usize) -> String {
    if title.len() <= room {
        return title.to_owned();
    }
    let mut kept = title.to_owned();
    while kept.len() + ELLIPSIS.len_utf8() > room && kept.pop().is_some() {}
    format!("{}{ELLIPSIS}", kept.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(pieces: Vec<Piece>) -> String {
        let line = fitted(pieces, TITLE_MAX_BYTES);
        assert!(codec::encode(&line).len() <= TITLE_MAX_BYTES, "{line}");
        line
    }

    #[test]
    fn a_long_name_is_cut_and_the_fixed_words_after_it_stay() {
        let title = line(vec![
            Piece::shortenable("The Old Harbour Provisions And General Merchandise Company Store"),
            Piece::fixed(": opening hours"),
        ]);
        assert!(
            title.starts_with("The Old Harbour Provisions And General"),
            "{title}"
        );
        assert!(title.ends_with("…: opening hours"), "{title}");
    }

    #[test]
    fn the_longer_of_two_gives_way() {
        let title = line(vec![
            Piece::shortenable(&"p".repeat(80)),
            Piece::fixed(" at "),
            Piece::shortenable("Mill"),
        ]);
        assert_eq!(title, format!("{}… at Mill", "p".repeat(51)));
    }

    #[test]
    fn a_name_is_never_cut_inside_a_character() {
        let title = line(vec![
            Piece::shortenable(&"面包房".repeat(9)),
            Piece::fixed(": opening hours"),
        ]);
        assert!(title.starts_with("面包房面包房"), "{title}");
        assert!(title.ends_with("…: opening hours"), "{title}");
    }

    #[test]
    fn a_quoted_title_gives_way_to_its_line() {
        assert_eq!(shortened("Fines for lateness", 18), "Fines for lateness");
        assert_eq!(shortened("Fines for lateness", 13), "Fines for…");
        assert_eq!(shortened("面包房", 8), "面…");
    }

    #[test]
    fn braces_and_line_breaks_are_not_printed() {
        assert_eq!(
            line(vec![Piece::shortenable("Rule {0}\nof the house")]),
            "Rule (0) of the house"
        );
    }
}
