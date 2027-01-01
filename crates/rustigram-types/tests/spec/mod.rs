//! The committed Bot API snapshot, minus what the crate does not implement yet.
//!
//! Shared by the conformance tests here and, through a `#[path]`, by the ones in
//! `rustigram-api`. One place names the snapshot file, so a Bot API bump changes
//! one line rather than one per suite.
//!
//! # The pending list
//!
//! Moving the snapshot to a new Bot API version turns every suite red at once.
//! `pending.json` lists the gaps that are already known, grouped by the milestone
//! that closes each one. [`implemented`] takes them out of the snapshot, so the
//! suites hold the crate to everything else.
//!
//! The list can only shrink. A gap that is not on it fails the suite that finds
//! it, an entry the crate already implements fails that suite's staleness test,
//! and an entry naming something the snapshot does not have fails here.
//!
//! Between two Bot API versions the list is `{}`. The suites then hold the crate to
//! the whole snapshot, and the staleness tests pass with nothing to check. Keep the
//! file and the tests: the next version needs them from its first commit.

#![allow(dead_code)] // each test binary uses a different subset

use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};

const SNAPSHOT: &str = include_str!("bot-api-10.5.json");
const PENDING: &str = include_str!("pending.json");

/// Gaps between the snapshot and the crate, by the shape of the gap.
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Pending {
    /// What the milestone is, for a reader who only has this file.
    about: String,
    /// `Type`: absent from the crate.
    pub types: BTreeSet<String>,
    /// `method`: has no builder.
    pub methods: BTreeSet<String>,
    /// `Type.field`: absent from its type.
    pub fields: BTreeSet<String>,
    /// `method.parameter`: absent from its builder.
    pub parameters: BTreeSet<String>,
    /// `Type.field=value`: a value, or one alternative type, the field rejects.
    pub values: BTreeSet<String>,
    /// `Type.field`: still required by the crate, now optional in the spec.
    pub now_optional: BTreeSet<String>,
    /// `method.parameter`: sent by the crate, not defined by the spec.
    pub undefined_parameters: BTreeSet<String>,
    /// New name to the old one the crate still uses.
    pub renamed_types: BTreeMap<String, String>,
}

/// The whole pending list, with the milestones merged.
pub fn pending() -> Pending {
    let milestones: BTreeMap<String, Pending> =
        serde_json::from_str(PENDING).expect("the pending list parses");

    let mut all = Pending::default();
    for (milestone, gaps) in milestones {
        for (into, from) in [
            (&mut all.types, gaps.types),
            (&mut all.methods, gaps.methods),
            (&mut all.fields, gaps.fields),
            (&mut all.parameters, gaps.parameters),
            (&mut all.values, gaps.values),
            (&mut all.now_optional, gaps.now_optional),
            (&mut all.undefined_parameters, gaps.undefined_parameters),
        ] {
            for entry in from {
                assert!(
                    into.insert(entry.clone()),
                    "`{entry}` is on the pending list twice, the second time under {milestone}"
                );
            }
        }
        all.renamed_types.extend(gaps.renamed_types);
    }
    all
}

impl Pending {
    /// Whether every gap has been closed.
    pub fn is_empty(&self) -> bool {
        self.types.is_empty()
            && self.methods.is_empty()
            && self.fields.is_empty()
            && self.parameters.is_empty()
            && self.values.is_empty()
            && self.now_optional.is_empty()
            && self.undefined_parameters.is_empty()
            && self.renamed_types.is_empty()
    }
}

/// The snapshot exactly as Telegram publishes it.
pub fn full() -> Value {
    serde_json::from_str(SNAPSHOT).unwrap_or_else(|e| {
        panic!(
            "the committed spec snapshot failed to parse: {e}\n\
             Regenerate it with make_spec_snapshot.py — do not hand-edit it."
        )
    })
}

/// The snapshot without the pending gaps: what the crate is held to today.
pub fn implemented() -> Value {
    let pending = pending();
    let mut spec = full();

    // Values, optionality and renames first: they edit entries that the removals
    // below leave alone, but they are looked up under their published names.
    for entry in &pending.values {
        remove_value(&mut spec, entry);
    }
    for entry in &pending.now_optional {
        let field = lookup(&mut spec, "types", entry);
        assert_eq!(
            field[1], 1,
            "`{entry}` is pending as now optional, but the snapshot marks it required"
        );
        field[1] = json!(0);
    }
    for (new, old) in &pending.renamed_types {
        rename_type(&mut spec, new, old);
    }

    for name in &pending.types {
        remove(section(&mut spec, "types"), name, name);
        for table in ["discriminants", "discriminant_fields", "unions"] {
            section(&mut spec, table).remove(name);
        }
        for members in section(&mut spec, "unions").values_mut() {
            if let Some(members) = members.as_array_mut() {
                members.retain(|member| member != name.as_str());
            }
        }
    }
    for name in &pending.methods {
        remove(section(&mut spec, "methods"), name, name);
    }
    for (table, entries) in [("types", &pending.fields), ("methods", &pending.parameters)] {
        for entry in entries {
            let (owner, name) = split(entry, '.');
            remove(members_of(&mut spec, table, owner, entry), name, entry);
        }
    }
    for entry in &pending.undefined_parameters {
        let (method, name) = split(entry, '.');
        let parameters = members_of(&mut spec, "methods", method, entry);
        assert!(
            !parameters.contains_key(name),
            "`{entry}` is pending as undefined, but the snapshot has it"
        );
        parameters.insert(name.to_owned(), json!(["String", 1]));
    }
    spec
}

/// Splits a pending entry into its two halves.
pub fn split(entry: &str, at: char) -> (&str, &str) {
    entry
        .split_once(at)
        .unwrap_or_else(|| panic!("`{entry}` on the pending list has no `{at}` in it"))
}

fn section<'a>(spec: &'a mut Value, name: &str) -> &'a mut Map<String, Value> {
    spec[name]
        .as_object_mut()
        .unwrap_or_else(|| panic!("the snapshot has no `{name}` section"))
}

fn members_of<'a>(
    spec: &'a mut Value,
    table: &str,
    owner: &str,
    entry: &str,
) -> &'a mut Map<String, Value> {
    section(spec, table)
        .get_mut(owner)
        .and_then(Value::as_object_mut)
        .unwrap_or_else(|| panic!("{}", unknown(entry)))
}

fn lookup<'a>(spec: &'a mut Value, table: &str, entry: &str) -> &'a mut Value {
    let (owner, name) = split(entry, '.');
    members_of(spec, table, owner, entry)
        .get_mut(name)
        .unwrap_or_else(|| panic!("{}", unknown(entry)))
}

fn remove(map: &mut Map<String, Value>, key: &str, entry: &str) {
    assert!(map.remove(key).is_some(), "{}", unknown(entry));
}

fn unknown(entry: &str) -> String {
    format!("the pending list names `{entry}`, which the snapshot does not have")
}

/// Drops one documented value, or one alternative of an `A or B` field.
fn remove_value(spec: &mut Value, entry: &str) {
    let (field, value) = split(entry, '=');

    if let Some(values) = section(spec, "enum_values")
        .get_mut(field)
        .and_then(Value::as_array_mut)
    {
        let before = values.len();
        values.retain(|candidate| candidate != value);
        assert!(values.len() < before, "{}", unknown(entry));
        return;
    }

    let kind = &mut lookup(spec, "types", field)[0];
    let alternatives: Vec<&str> = kind.as_str().unwrap_or_default().split(" or ").collect();
    let kept: Vec<&str> = alternatives
        .iter()
        .copied()
        .filter(|alternative| *alternative != value)
        .collect();
    assert!(kept.len() < alternatives.len(), "{}", unknown(entry));
    *kind = json!(kept.join(" or "));
}

/// Gives a renamed type back the name the crate still uses, everywhere it is
/// mentioned.
fn rename_type(spec: &mut Value, new: &str, old: &str) {
    let types = section(spec, "types");
    assert!(
        !types.contains_key(old),
        "`{old}` is pending as renamed to `{new}`, but the snapshot still has it"
    );
    let fields = types
        .remove(new)
        .unwrap_or_else(|| panic!("{}", unknown(new)));
    types.insert(old.to_owned(), fields);

    for fields in types.values_mut() {
        for field in fields.as_object_mut().into_iter().flat_map(Map::values_mut) {
            let kind = field[0].as_str().unwrap_or_default();
            if kind.split(' ').any(|word| word == new) {
                let renamed: Vec<&str> = kind
                    .split(' ')
                    .map(|word| if word == new { old } else { word })
                    .collect();
                field[0] = json!(renamed.join(" "));
            }
        }
    }
}
