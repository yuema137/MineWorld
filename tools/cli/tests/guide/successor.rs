//! Which printed line a stale expected line may be replaced by, in a block that elides lines with `...`
//! (`docs/GUIDE_FORMAT.md` §11.2 item 3). With a `...` beside it, a line's place in the block says nothing about
//! which printed line it stood for, so the line's own text must.

/// The line that stands for any printed lines.
pub const ELISION: &str = "...";
/// The wildcard that stands for any text inside a line.
const WILDCARD: &str = "[..]";

/// For each line of `wanted`, the one line of `printed` that is of its kind, by index. Lines of one kind are
/// paired in order, and only when the command printed exactly as many of them as the block expects: with more
/// or fewer, nothing says which one a line stood for.
pub fn successors(wanted: &[&str], printed: &[&str]) -> Vec<Option<usize>> {
    let printed: Vec<String> = printed.iter().map(|line| spaced(line)).collect();
    let kinds: Vec<Vec<usize>> = wanted.iter().map(|line| kind(line, &printed)).collect();
    kinds
        .iter()
        .enumerate()
        .map(|(at, kind)| {
            let expected = kinds.iter().filter(|other| *other == kind).count();
            let rank = kinds[..at].iter().filter(|other| *other == kind).count();
            (kind.len() == expected).then(|| kind[rank])
        })
        .collect()
}

/// Whether line `i` of `wanted` may stand for line `j` of `printed` by its place: no `...` lies between it and the
/// block's first line, or its last, and `j` is as far from the same end. Only for a line with neither a number nor
/// a `[..]`: any other line has a kind, and a line of another kind in its place is not what it stood for. Both begin
/// with the same word, so that a sentence does not become the measurement now printed there.
pub fn pinned(wanted: &[&str], printed: &[&str], i: usize, j: usize) -> bool {
    if wanted[i].contains(WILDCARD) || wanted[i].contains(|c: char| c.is_ascii_digit()) {
        return false;
    }
    if wanted[i].split_whitespace().next() != printed[j].split_whitespace().next() {
        return false;
    }
    let from_the_top = i == j && !wanted[..i].contains(&ELISION);
    let from_the_bottom = wanted.len() - i == printed.len() - j && !wanted[i..].contains(&ELISION);
    from_the_top || from_the_bottom
}

/// The printed lines of the same kind as `line`. For a line with a `[..]`, those that hold the most of its literal
/// parts, numbers included: all but one, and more than half. Otherwise those that differ from it only in their
/// numbers, or, where none does, those with the same text before their first number.
fn kind(line: &str, printed: &[String]) -> Vec<usize> {
    let having = |holds: &dyn Fn(&str) -> bool| -> Vec<usize> {
        (0..printed.len())
            .filter(|at| holds(&printed[*at]))
            .collect()
    };
    if line == ELISION {
        return Vec::new();
    }
    if line.contains(WILDCARD) {
        let parts: Vec<String> = line
            .split(WILDCARD)
            .map(spaced)
            .filter(|part| part.contains(char::is_alphanumeric))
            .collect();
        let most = printed.iter().map(|line| held(&parts, line)).max();
        return most
            .filter(|most| most + 1 >= parts.len() && most * 2 > parts.len())
            .map_or_else(Vec::new, |most| having(&|line| held(&parts, line) == most));
    }
    let line = numberless(line);
    let same = having(&|printed| numberless(printed) == line);
    if !same.is_empty() {
        return same;
    }
    label(&line).map_or_else(Vec::new, |wanted| {
        having(&|printed| label(&numberless(printed)) == Some(wanted))
    })
}

/// `line` with each run of blanks as one space.
fn spaced(line: &str) -> String {
    line.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `line` with each run of digits as one `#` and each run of blanks as one space.
fn numberless(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    for word in line.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        let mut in_number = false;
        for character in word.chars() {
            let digit = character.is_ascii_digit();
            if !digit {
                out.push(character);
            } else if !in_number {
                out.push('#');
            }
            in_number = digit;
        }
    }
    out
}

/// The text before the first number of a numberless line, when there is a number and that text has a letter.
fn label(numberless: &str) -> Option<&str> {
    numberless
        .split_once('#')
        .map(|(before, _)| before)
        .filter(|before| before.contains(char::is_alphabetic))
}

/// How many of `parts` `line` holds, one after another.
fn held(parts: &[String], line: &str) -> usize {
    let mut rest = line;
    let mut count = 0;
    for part in parts {
        if let Some(at) = rest.find(part.as_str()) {
            rest = &rest[at + part.len()..];
            count += 1;
        }
    }
    count
}
