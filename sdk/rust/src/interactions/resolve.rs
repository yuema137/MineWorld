//! Resolution: a section and the world's classes become one sorted value, refused at load when an
//! entry names an undefined class or two entries are ambiguous (`ARC-63` items 3 … 6). Pure: the same
//! files always resolve to the same value, whatever order their entries were written in.

use std::collections::{BTreeMap, BTreeSet};

use mineworld_authoring::{ClassName, ConfigurationRefusal, EntityClasses, EntryAt};
use mineworld_contracts::{ActionTypeId, EntityKey, EventTypeId};
use serde::{Deserialize, Serialize};

use super::InteractionSection;
use super::condition::Condition;
use super::decl::{Audience, Effect};
use super::section::{
    ConsEntry, Entries, Fields, ParamEntry, Parameters, Partial, RuleEntry, Section,
};
use super::selector::{RoleSubjects, Selectors};

/// One place's resolved section — or the base, which applies wherever no region does: every level
/// merged, each vector sorted.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(bound = "")]
pub struct Resolution<S: InteractionSection> {
    /// What an action no rule matches gets.
    pub default: Effect,
    /// The rules, by action then selectors.
    pub rules: Vec<RuleEntry>,
    /// The base parameters: the compiled defaults with every unscoped entry applied.
    pub parameters: S::Parameters,
    /// The scoped parameter entries, by selectors.
    pub scoped: Vec<ParamEntry<Partial<S>>>,
    /// The consequence entries, by fact then selectors.
    pub consequences: Vec<ConsEntry<S::Knobs>>,
    /// The conditional parameter entries (`while:`, `ARC-380`), by selectors then condition, unscoped
    /// ones included: each applies only while its condition holds, after the unconditional entries of
    /// its specificity. A field a later level's unconditional entry with the same selectors sets is
    /// taken out of it, so levels still come first. Absent from the encoding when empty, so a section
    /// without `while` encodes as before.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conditional: Vec<ParamEntry<Partial<S>>>,
}

/// What one consequence lookup answers before the owner's defaults fill it.
#[derive(Debug, Clone, PartialEq)]
pub struct Chosen<K> {
    /// The audience a list chose, if any.
    pub audience: Option<Audience>,
    /// The biographical flag a list chose, if any.
    pub biography: Option<bool>,
    /// The knobs, every field a list set.
    pub knobs: K,
}

impl<S: InteractionSection> Resolution<S> {
    /// What the compiled default resolves to: no rule, the default parameters, no consequence.
    pub fn compiled() -> Self {
        Self {
            default: Effect::Permit,
            rules: Vec::new(),
            parameters: S::Parameters::default(),
            scoped: Vec::new(),
            consequences: Vec::new(),
            conditional: Vec::new(),
        }
    }

    /// Whether `action` is permitted for these subjects: the most specific matching rules decide, a
    /// `forbid` among them wins, and with no matching rule the default applies.
    pub fn permits(
        &self,
        classes: &EntityClasses,
        action: &ActionTypeId,
        subjects: &RoleSubjects<'_>,
    ) -> bool {
        self.rule_effect(classes, action, subjects)
            .unwrap_or(self.default)
            == Effect::Permit
    }

    /// The effect of the rules about `action` that match these subjects, before the default: the most
    /// specific matching rules decide and a `forbid` among them wins; [`None`] when no rule matches.
    /// [`permits`](Self::permits) is this, with the default filling [`None`].
    pub fn rule_effect(
        &self,
        classes: &EntityClasses,
        action: &ActionTypeId,
        subjects: &RoleSubjects<'_>,
    ) -> Option<Effect> {
        self.rule_effect_while(classes, action, subjects, &BTreeSet::new())
    }

    /// [`rule_effect`](Self::rule_effect) while the conditions `held` hold (`ARC-384`): a conditional rule
    /// applies only when its condition is held. Specificity first; at equal specificity a held conditional
    /// rule beats an unconditional one; among the rules that then decide, a `forbid` wins. With nothing held
    /// this is exactly what it was before conditions existed.
    pub fn rule_effect_while(
        &self,
        classes: &EntityClasses,
        action: &ActionTypeId,
        subjects: &RoleSubjects<'_>,
        held: &BTreeSet<Condition>,
    ) -> Option<Effect> {
        let start = self.rules.partition_point(|rule| rule.action < *action);
        let mut best: Option<((usize, bool), Effect)> = None;
        for rule in self.rules[start..]
            .iter()
            .take_while(|rule| rule.action == *action)
            .filter(|rule| rule.condition.as_ref().is_none_or(|c| held.contains(c)))
            .filter(|rule| rule.selectors.matches(classes, subjects))
        {
            let rank = (rule.selectors.specificity(), rule.condition.is_some());
            best = match best {
                Some((r, effect)) if r > rank => Some((r, effect)),
                Some((r, effect)) if r == rank => Some((r, effect.max(rule.effect))),
                _ => Some((rank, rule.effect)),
            };
        }
        best.map(|(_, effect)| effect)
    }

    /// [`permits`](Self::permits) while the conditions `held` hold (`ARC-384`).
    pub fn permits_while(
        &self,
        classes: &EntityClasses,
        action: &ActionTypeId,
        subjects: &RoleSubjects<'_>,
        held: &BTreeSet<Condition>,
    ) -> bool {
        self.rule_effect_while(classes, action, subjects, held)
            .unwrap_or(self.default)
            == Effect::Permit
    }

    /// The parameters for these subjects: the base, then every matching scoped entry, least specific
    /// first, field by field. Conditional entries are ignored: [`parameters_while`](Self::parameters_while)
    /// with no condition holding.
    pub fn parameters(
        &self,
        classes: &EntityClasses,
        subjects: &RoleSubjects<'_>,
    ) -> S::Parameters {
        self.parameters_while(classes, subjects, &BTreeSet::new())
    }

    /// The parameters for these subjects while the conditions `held` hold (`ARC-380`): the base, then
    /// every matching scoped entry and every matching conditional entry whose condition is held, least
    /// specific first and, within one specificity, the unconditional before the conditional — field by
    /// field. Specificity first, then condition: an unconditional entry naming more roles still wins.
    /// With nothing held this is exactly what it was before conditions existed.
    pub fn parameters_while(
        &self,
        classes: &EntityClasses,
        subjects: &RoleSubjects<'_>,
        held: &BTreeSet<Condition>,
    ) -> S::Parameters {
        let unconditional = self
            .scoped
            .iter()
            .filter(|entry| entry.selectors.matches(classes, subjects))
            .map(|entry| (entry.selectors.specificity(), false, &entry.fields));
        let conditional = self
            .conditional
            .iter()
            .filter(|entry| entry.condition.as_ref().is_some_and(|c| held.contains(c)))
            .filter(|entry| entry.selectors.matches(classes, subjects))
            .map(|entry| (entry.selectors.specificity(), true, &entry.fields));
        let mut matching: Vec<(usize, bool, &Partial<S>)> =
            unconditional.chain(conditional).collect();
        // Stable: within one key, entries keep their resolved order.
        matching.sort_by_key(|(specificity, conditional, _)| (*specificity, *conditional));
        let mut parameters = self.parameters.clone();
        for (_, _, fields) in matching {
            parameters.apply(fields);
        }
        parameters
    }

    /// What the list chooses for `fact` with these subjects: every matching entry, least specific
    /// first, field by field.
    pub fn consequence(
        &self,
        classes: &EntityClasses,
        fact: &EventTypeId,
        subjects: &RoleSubjects<'_>,
    ) -> Chosen<S::Knobs> {
        let start = self
            .consequences
            .partition_point(|entry| entry.fact < *fact);
        let mut matching: Vec<&ConsEntry<S::Knobs>> = self.consequences[start..]
            .iter()
            .take_while(|entry| entry.fact == *fact)
            .filter(|entry| entry.selectors.matches(classes, subjects))
            .collect();
        matching.sort_by_key(|entry| entry.selectors.specificity());
        let mut chosen = Chosen {
            audience: None,
            biography: None,
            knobs: S::Knobs::default(),
        };
        for entry in matching {
            chosen.audience = entry.audience.or(chosen.audience);
            chosen.biography = entry.biography.or(chosen.biography);
            chosen.knobs.overlay(&entry.knobs);
        }
        chosen
    }
}

/// A configured section, resolved: the classes it can be affected by, the base, and each region.
/// What `<pack>-interactions-configured` states.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(bound = "")]
pub struct Resolved<S: InteractionSection> {
    /// The class definitions its selectors can be decided by (`ARC-64` item 3).
    pub classes: EntityClasses,
    /// Wherever no region applies.
    pub base: Resolution<S>,
    /// Each region, by place key, sorted.
    pub regions: Vec<(EntityKey, Resolution<S>)>,
}

impl<S: InteractionSection> Resolved<S> {
    /// The resolution that applies at `place`: its region's, or the base.
    pub fn at(&self, place: Option<&EntityKey>) -> &Resolution<S> {
        place
            .and_then(|place| {
                self.regions
                    .binary_search_by(|(key, _)| key.cmp(place))
                    .ok()
                    .map(|index| &self.regions[index].1)
            })
            .unwrap_or(&self.base)
    }

    /// Every condition a conditional entry names, anywhere (`ARC-380`): what an owner checks against
    /// the conditions it knows of, so that an id nothing declares is refused rather than never holding.
    pub fn conditions(&self) -> BTreeSet<Condition> {
        core::iter::once(&self.base)
            .chain(self.regions.iter().map(|(_, resolution)| resolution))
            .flat_map(|resolution| {
                let parameters = resolution
                    .conditional
                    .iter()
                    .filter_map(|e| e.condition.clone());
                let rules = resolution
                    .rules
                    .iter()
                    .filter_map(|rule| rule.condition.clone());
                parameters.chain(rules).collect::<Vec<_>>()
            })
            .collect()
    }
}

/// One level: where its entries are written (a list prefix) and the entries.
struct Level<'a, S: InteractionSection> {
    prefix: String,
    entries: &'a Entries<S>,
}

fn at(prefix: &str, list: &str, index: usize) -> EntryAt {
    EntryAt {
        list: format!("{prefix}{list}"),
        index,
    }
}

/// The fields of a consequence entry a lookup merges, compared for ambiguity.
fn cons_conflict<K: Fields>(a: &ConsEntry<K>, b: &ConsEntry<K>) -> Option<String> {
    if let (Some(x), Some(y)) = (a.audience, b.audience)
        && x != y
    {
        return Some("audience".to_owned());
    }
    if let (Some(x), Some(y)) = (a.biography, b.biography)
        && x != y
    {
        return Some("biography".to_owned());
    }
    a.knobs.conflict(&b.knobs).map(str::to_owned)
}

fn cons_overlay<K: Fields>(into: &mut ConsEntry<K>, from: &ConsEntry<K>) {
    into.audience = from.audience.or(into.audience);
    into.biography = from.biography.or(into.biography);
    into.knobs.overlay(&from.knobs);
}

/// Every class the section's entries name.
fn named_classes<S: InteractionSection>(entries: &Entries<S>) -> Vec<(&ClassName, EntryAt)> {
    let rules = entries
        .rules
        .iter()
        .enumerate()
        .flat_map(|(i, e)| e.selectors.classes().map(move |c| (c, ("rules", i))));
    let parameters = entries
        .parameters
        .iter()
        .enumerate()
        .flat_map(|(i, e)| e.selectors.classes().map(move |c| (c, ("parameters", i))));
    let consequences = entries
        .consequences
        .iter()
        .enumerate()
        .flat_map(|(i, e)| e.selectors.classes().map(move |c| (c, ("consequences", i))));
    rules
        .chain(parameters)
        .chain(consequences)
        .map(|(class, (list, index))| (class, at("", list, index)))
        .collect()
}

/// Resolves `section` against `classes` (`ARC-63` items 4 and 5).
///
/// # Errors
///
/// [`ConfigurationRefusal::ClassUndefined`] for a selector naming a class that is neither defined nor
/// implicit; [`ConfigurationRefusal::Ambiguous`] for two entries of equal specificity that overlap and
/// disagree on a field; then whatever the owner's
/// [`validate_authored`](InteractionSection::validate_authored) refuses ([`ConfigurationRefusal::Owner`]).
pub fn resolve<S: InteractionSection>(
    section: &Section<S>,
    classes: &EntityClasses,
) -> Result<Resolved<S>, ConfigurationRefusal> {
    let mut referenced = BTreeSet::new();
    let regions = section
        .regions
        .iter()
        .map(|(place, entries)| (format!("regions.{place}."), entries));
    for (prefix, entries) in std::iter::once((String::new(), &section.entries)).chain(regions) {
        for (class, mut entry) in named_classes(entries) {
            if classes.type_of(class).is_none() {
                entry.list = format!("{prefix}{}", entry.list);
                return Err(ConfigurationRefusal::ClassUndefined {
                    class: class.clone(),
                    entry,
                });
            }
            referenced.insert(class.clone());
        }
    }

    let (default_list, chain) = inherited(section);
    let mut levels = vec![Level {
        prefix: "reference list 'default' ".to_owned(),
        entries: &default_list.entries,
    }];
    for (name, list) in &chain {
        levels.push(Level {
            prefix: format!("reference list '{name}' "),
            entries: &list.entries,
        });
    }
    levels.push(Level {
        prefix: String::new(),
        entries: &section.entries,
    });
    let default = section
        .default
        .or_else(|| chain.iter().rev().find_map(|(_, list)| list.default))
        .or(default_list.default)
        .unwrap_or(Effect::Permit);

    let base = resolve_levels(&levels, default, classes)?;
    let mut resolved_regions = Vec::with_capacity(section.regions.len());
    for (place, entries) in &section.regions {
        let mut with_region: Vec<Level<'_, S>> = levels
            .iter()
            .map(|level| Level {
                prefix: level.prefix.clone(),
                entries: level.entries,
            })
            .collect();
        with_region.push(Level {
            prefix: format!("regions.{place}."),
            entries,
        });
        resolved_regions.push((
            place.clone(),
            resolve_levels(&with_region, default, classes)?,
        ));
    }
    let resolved = Resolved {
        classes: classes.restricted_to(&referenced),
        base,
        regions: resolved_regions,
    };
    S::validate_authored(section, &resolved)?;
    Ok(resolved)
}

/// What a section inherits: the pack's `default` reference list and the chain its `extends` names,
/// root-most first.
fn inherited<S: InteractionSection>(
    section: &Section<S>,
) -> (Section<S>, Vec<(&'static str, Section<S>)>) {
    let default_list = S::reference_lists()
        .into_iter()
        .find(|(name, _)| *name == "default")
        .map(|(_, list)| list)
        .unwrap_or_default();
    let chain = match section.extends {
        Some(name) => Section::<S>::chain(name).unwrap_or_default(),
        None => Vec::new(),
    };
    (default_list, chain)
}

impl<S: InteractionSection> Section<S> {
    /// Every parameter entry that sets the field `field`, wherever it applies from — the `default`
    /// reference list, the `extends` chain, the section's own entries, each region — named as
    /// resolution names entries (`reference list 'default' parameters[0]`, `parameters[2]`,
    /// `regions.cafe.parameters[1]`), in that order. Presence, not effect: an entry a later one
    /// shadows is listed too. What an owner's
    /// [`validate_authored`](InteractionSection::validate_authored) asks when a field is legal only
    /// beside another (`ARC-370`).
    pub fn entries_setting(&self, field: &str) -> Vec<EntryAt> {
        let (default_list, chain) = inherited(self);
        let mut sources: Vec<(String, &Entries<S>)> = vec![(
            "reference list 'default' ".to_owned(),
            &default_list.entries,
        )];
        for (name, list) in &chain {
            sources.push((format!("reference list '{name}' "), &list.entries));
        }
        sources.push((String::new(), &self.entries));
        for (place, entries) in &self.regions {
            sources.push((format!("regions.{place}."), entries));
        }
        sources
            .into_iter()
            .flat_map(|(prefix, entries)| {
                entries
                    .parameters
                    .iter()
                    .enumerate()
                    .filter(|(_, entry)| entry.fields.set_names().contains(&field))
                    .map(move |(index, _)| at(&prefix, "parameters", index))
                    .collect::<Vec<_>>()
            })
            .collect()
    }
}

type ParamMap<P> = BTreeMap<Selectors, (P, EntryAt)>;
type RuleMap = BTreeMap<(ActionTypeId, Selectors, Option<Condition>), Effect>;
type CondMap<P> = BTreeMap<(Selectors, Condition), (P, EntryAt)>;
type ConsMap<K> = BTreeMap<(EventTypeId, Selectors), (ConsEntry<K>, EntryAt)>;

/// One level's conditional parameter entries folded into those of the levels below it (`ARC-380`):
/// first every field this level's unconditional entries set is taken out of a lower level's
/// conditional entry with the same selectors — a higher level replaces a lower one's entry, conditional
/// or not — then this level's own conditional entries are added, two with the same selectors and
/// condition combining field by field, refused when they disagree.
fn fold_conditional<S: InteractionSection>(
    conditional: &mut CondMap<Partial<S>>,
    level: &Level<'_, S>,
    unconditional: &ParamMap<Partial<S>>,
) -> Result<(), ConfigurationRefusal> {
    for ((selectors, _), (held, _)) in conditional.iter_mut() {
        if let Some((fields, _)) = unconditional.get(selectors) {
            held.clear(fields);
        }
    }
    let mut level_cond: CondMap<Partial<S>> = BTreeMap::new();
    for (index, entry) in level.entries.parameters.iter().enumerate() {
        let Some(condition) = &entry.condition else {
            continue;
        };
        let here = at(&level.prefix, "parameters", index);
        let key = (entry.selectors.clone(), condition.clone());
        if let Some((held, first)) = level_cond.get_mut(&key) {
            if let Some(field) = held.conflict(&entry.fields) {
                return Err(ambiguous(first, &here, field));
            }
            held.overlay(&entry.fields);
        } else {
            level_cond.insert(key, (entry.fields.clone(), here));
        }
    }
    for (key, (fields, origin)) in level_cond {
        match conditional.get_mut(&key) {
            Some((held, at)) => {
                held.overlay(&fields);
                *at = origin;
            }
            None => {
                conditional.insert(key, (fields, origin));
            }
        }
    }
    Ok(())
}

/// Two conditional entries of equal specificity that overlap and disagree on a field are refused,
/// whatever their conditions: the loader cannot prove two conditions never hold together (`ARC-380`).
fn conditional_ambiguity<P: Fields>(
    conditional: &CondMap<P>,
    classes: &EntityClasses,
) -> Result<(), ConfigurationRefusal> {
    let held: Vec<_> = conditional.iter().collect();
    for (i, ((a, _), (fa, oa))) in held.iter().enumerate() {
        for ((b, _), (fb, ob)) in &held[i + 1..] {
            if a.specificity() == b.specificity()
                && a.overlaps(b, classes)
                && let Some(field) = fa.conflict(fb)
            {
                return Err(ambiguous(oa, ob, field));
            }
        }
    }
    Ok(())
}

fn resolve_levels<S: InteractionSection>(
    levels: &[Level<'_, S>],
    default: Effect,
    classes: &EntityClasses,
) -> Result<Resolution<S>, ConfigurationRefusal> {
    let mut rules: RuleMap = BTreeMap::new();
    let mut parameters: ParamMap<Partial<S>> = BTreeMap::new();
    let mut conditional: CondMap<Partial<S>> = BTreeMap::new();
    let mut consequences: ConsMap<S::Knobs> = BTreeMap::new();
    for level in levels {
        // Within one level, entries with the same key combine: forbid wins between rules, and two
        // parameter or consequence entries disagreeing on a field are ambiguous.
        let mut level_rules: RuleMap = BTreeMap::new();
        for rule in &level.entries.rules {
            level_rules
                .entry((
                    rule.action.clone(),
                    rule.selectors.clone(),
                    rule.condition.clone(),
                ))
                .and_modify(|effect| *effect = (*effect).max(rule.effect))
                .or_insert(rule.effect);
        }
        // A higher level's unconditional rule replaces a lower level's rules with the same action and
        // selectors, conditional ones included, as it takes back a conditional parameter entry's fields
        // (`ARC-384`): levels still come first.
        for (action, selectors, condition) in level_rules.keys() {
            if condition.is_none() {
                rules.retain(|(a, s, c), _| c.is_none() || a != action || s != selectors);
            }
        }
        rules.extend(level_rules);

        let mut level_params: ParamMap<Partial<S>> = BTreeMap::new();
        for (index, entry) in level.entries.parameters.iter().enumerate() {
            if entry.condition.is_some() {
                continue;
            }
            let here = at(&level.prefix, "parameters", index);
            if let Some((held, first)) = level_params.get_mut(&entry.selectors) {
                if let Some(field) = held.conflict(&entry.fields) {
                    return Err(ambiguous(first, &here, field));
                }
                held.overlay(&entry.fields);
            } else {
                level_params.insert(entry.selectors.clone(), (entry.fields.clone(), here));
            }
        }
        fold_conditional(&mut conditional, level, &level_params)?;
        for (selectors, (fields, origin)) in level_params {
            match parameters.get_mut(&selectors) {
                Some((held, at)) => {
                    held.overlay(&fields);
                    *at = origin;
                }
                None => {
                    parameters.insert(selectors, (fields, origin));
                }
            }
        }

        let mut level_cons: ConsMap<S::Knobs> = BTreeMap::new();
        for (index, entry) in level.entries.consequences.iter().enumerate() {
            let here = at(&level.prefix, "consequences", index);
            let key = (entry.fact.clone(), entry.selectors.clone());
            if let Some((held, first)) = level_cons.get_mut(&key) {
                if let Some(field) = cons_conflict(held, entry) {
                    return Err(ambiguous(first, &here, &field));
                }
                cons_overlay(held, entry);
            } else {
                level_cons.insert(key, (entry.clone(), here));
            }
        }
        for (key, (entry, origin)) in level_cons {
            match consequences.get_mut(&key) {
                Some((held, at)) => {
                    cons_overlay(held, &entry);
                    *at = origin;
                }
                None => {
                    consequences.insert(key, (entry, origin));
                }
            }
        }
    }

    // Across different selectors: equal specificity, overlapping, disagreeing — refused.
    let scoped: Vec<(&Selectors, &(Partial<S>, EntryAt))> = parameters
        .iter()
        .filter(|(selectors, _)| selectors.specificity() > 0)
        .collect();
    for (i, (a, (fa, oa))) in scoped.iter().enumerate() {
        for (b, (fb, ob)) in &scoped[i + 1..] {
            if a.specificity() == b.specificity()
                && a.overlaps(b, classes)
                && let Some(field) = fa.conflict(fb)
            {
                return Err(ambiguous(oa, ob, field));
            }
        }
    }
    conditional_ambiguity(&conditional, classes)?;
    let held: Vec<_> = consequences.iter().collect();
    for (i, ((fact_a, a), (ea, oa))) in held.iter().enumerate() {
        for ((fact_b, b), (eb, ob)) in &held[i + 1..] {
            if fact_a == fact_b
                && a.specificity() == b.specificity()
                && a.overlaps(b, classes)
                && let Some(field) = cons_conflict(ea, eb)
            {
                return Err(ambiguous(oa, ob, &field));
            }
        }
    }

    let mut base = S::Parameters::default();
    if let Some((fields, _)) = parameters.get(&Selectors::any()) {
        base.apply(fields);
    }
    Ok(Resolution {
        default,
        rules: rules
            .into_iter()
            .map(|((action, selectors, condition), effect)| RuleEntry {
                action,
                selectors,
                effect,
                condition,
            })
            .collect(),
        parameters: base,
        scoped: parameters
            .into_iter()
            .filter(|(selectors, _)| selectors.specificity() > 0)
            .map(|(selectors, (fields, _))| ParamEntry {
                selectors,
                condition: None,
                fields,
            })
            .collect(),
        consequences: consequences.into_values().map(|(entry, _)| entry).collect(),
        conditional: conditional
            .into_iter()
            .map(|((selectors, condition), (fields, _))| ParamEntry {
                selectors,
                condition: Some(condition),
                fields,
            })
            .collect(),
    })
}

fn ambiguous(first: &EntryAt, second: &EntryAt, field: &str) -> ConfigurationRefusal {
    let (first, second) = if first <= second {
        (first.clone(), second.clone())
    } else {
        (second.clone(), first.clone())
    };
    ConfigurationRefusal::Ambiguous {
        first,
        second,
        field: field.to_owned(),
    }
}
