//! Every value the docs list for a field is one the crate accepts.
//!
//! Telegram documents its string enums in prose, and adds to them without
//! adding a type or a field. Nothing else in this suite sees that: the generated
//! payloads use the first documented value of each field, so a new one further
//! down the list changes nothing.
//!
//! That is how Bot API 10.4 ended polling loops. It added the entity kinds
//! `bank_card_number` and `ton_address`, `MessageEntityKind` rejected both, and
//! an ordinary message containing a card number could not be decoded.
//!
//! The enums found inside a message now keep a value they do not know, so the
//! next one costs nothing. It still has to be noticed here, so a documented
//! value that lands in such a fallback counts as not accepted.
//!
//! The same goes for a field documented as `A or B or C`, where the generator
//! only ever builds the first alternative.

mod common;

use common::payload::{payload, round_trip_by_name, Fill, EXCLUDED};
use common::Spec;
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// Every documented value decodes, and encodes back to itself.
#[test]
fn every_documented_value_is_accepted() {
    let rejected = rejected_values(&common::load());

    assert!(
        rejected.is_empty(),
        "{} documented value(s) are not accepted, so an object carrying one is \
         lost as a whole:\n{}",
        rejected.len(),
        rejected
            .iter()
            .map(|(entry, why)| format!("  {entry}: {why}"))
            .collect::<Vec<_>>()
            .join("\n")
    );
}

/// A pending value that is now accepted must leave the pending list.
#[test]
fn every_pending_value_is_still_rejected() {
    let rejected = rejected_values(&common::load_full());
    let pending = common::snapshot::pending();

    let implemented: Vec<&String> = pending
        .values
        .iter()
        .filter(|entry| !rejected.contains_key(*entry))
        .collect();
    assert!(
        implemented.is_empty(),
        "{} pending value(s) are accepted already. Remove them from \
         tests/spec/pending.json: {implemented:?}",
        implemented.len()
    );
}

/// Each `Type.field=value` the crate rejects or changes, with the reason.
fn rejected_values(spec: &Spec) -> BTreeMap<String, String> {
    let mut rejected = BTreeMap::new();
    let mut checked = 0;

    for (type_name, fields) in &spec.types {
        if EXCLUDED.iter().any(|(excluded, _)| excluded == type_name) {
            continue;
        }
        for (field, spec_field) in fields {
            // The discriminant suite covers the tag, which only ever has one
            // value for a given type.
            if spec.discriminant_fields.get(type_name) == Some(field) {
                continue;
            }
            for (label, value) in candidates(spec, type_name, field, spec_field.kind()) {
                checked += 1;
                if let Err(why) = accepts(spec, type_name, field, &value) {
                    rejected.insert(format!("{type_name}.{field}={label}"), why);
                }
            }
        }
    }

    assert!(
        checked > 150,
        "only {checked} values were tried; the snapshot documents far more"
    );
    rejected
}

/// The values to try for one field: each documented string, or one payload per
/// alternative when the field takes several types.
fn candidates(spec: &Spec, type_name: &str, field: &str, kind: &str) -> Vec<(String, Value)> {
    if kind == "String" {
        return spec
            .enum_values
            .get(&format!("{type_name}.{field}"))
            .into_iter()
            .flatten()
            .map(|value| (value.clone(), json!(value)))
            .collect();
    }
    kind.split(" or ")
        .filter(|alternative| *alternative != kind && spec.types.contains_key(*alternative))
        .map(|alternative| {
            let value = payload(spec, alternative, Fill::Required, 0)
                .unwrap_or_else(|why| panic!("could not build a `{alternative}`: {why}"));
            (alternative.to_owned(), value)
        })
        .collect()
}

/// Whether `value` survives a round trip as `type_name.field`.
fn accepts(spec: &Spec, type_name: &str, field: &str, value: &Value) -> Result<(), String> {
    let mut object = payload(spec, type_name, Fill::Required, 0)?;
    object[field] = value.clone();

    let encoded = round_trip_by_name(type_name, &object)?;
    let same = match value {
        Value::String(_) => encoded.get(field) == Some(value),
        // An alternative is recognised by its tag. The rest of it is the
        // round-trip suite's subject.
        _ => encoded.get(field).map(|v| &v["type"]) == Some(&value["type"]),
    };
    if same {
        Ok(())
    } else {
        Err(format!("came back as {encoded}"))
    }
}

/// The check notices a value the crate does not know.
///
/// Without this, a generator that dropped the field or a type that ignored it
/// would make every value look accepted. The first field is one that only bots
/// send, so it has no reason to ever accept a value it does not know. The second
/// keeps such a value as unknown, which must not pass for supporting it.
#[test]
fn an_undocumented_value_is_noticed() {
    let spec = common::load();
    for (type_name, field, documented) in [
        ("InputSticker", "format", "video"),
        ("MessageEntity", "type", "bold"),
    ] {
        assert!(accepts(&spec, type_name, field, &json!(documented)).is_ok());
        assert!(
            accepts(&spec, type_name, field, &json!("hologram")).is_err(),
            "{type_name}.{field}: an invented value passed for a documented one"
        );
    }
}
