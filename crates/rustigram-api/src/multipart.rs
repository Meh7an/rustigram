//! Turning serialisable parameters into a multipart form.
//!
//! # Why these methods cannot use the per-field forms the sending methods use
//!
//! A few files may only ever be uploaded. Profile photos and story content
//! cannot be reused, so Telegram refuses a `file_id` or an HTTP URL for them,
//! and the bytes have to travel with the request.
//!
//! What makes them awkward is that the file is referenced from *inside* a
//! nested object — `{"type":"static","photo":"attach://photo"}` — so the
//! surrounding object still has to arrive as JSON while the bytes arrive as a
//! part whose name matches the reference. The sending methods name every field
//! by hand, which works when there are three of them and stops working at
//! `postStory`'s nine.
//!
//! Media can be reused, but it is nested the same way, and one item can refer to
//! several files. There the caller names each file, and [`check_attachments`]
//! compares those names with the references. Those methods all send through
//! `BotClient::post_with_attachments`.

use std::collections::{BTreeMap, BTreeSet};

use reqwest::multipart::{Form, Part};
use rustigram_types::file::InputFile;
use serde::ser::Error as _;
use serde::Serialize;

use crate::error::{Error, Result};

/// Files to upload, by the name the parameters refer to them with.
pub(crate) type Attachments = BTreeMap<String, InputFile>;

/// The fields of an `InputMedia` or `InputPaidMedia` that can refer to an
/// uploaded file.
///
/// Nothing else inside a rich message has a string under one of these names.
/// [`collect_references`] relies on that.
const MEDIA_FILE_FIELDS: [&str; 4] = ["media", "photo", "thumbnail", "cover"];

/// One parameter, flattened into what a form field needs.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Field {
    /// The field name.
    pub name: String,
    /// The value, already in the form the Bot API expects.
    pub value: String,
}

/// Flattens parameters into form fields.
///
/// Scalars go as themselves, objects and arrays as JSON — which is what the Bot
/// API asks for in a multipart request, and it is not the same as serialising
/// the whole thing and hoping.
///
/// Absent fields are dropped rather than sent as the string `null`. A parameter
/// the caller omitted must not arrive looking like a value, and `null` is a
/// value Telegram will read.
///
/// # Errors
///
/// If the parameters do not serialise to a JSON object.
pub(crate) fn text_fields<P: Serialize>(params: &P) -> Result<Vec<Field>> {
    let value = serde_json::to_value(params).map_err(|e| Error::Decode(e.to_string()))?;
    let serde_json::Value::Object(fields) = value else {
        return Err(Error::Decode(
            "multipart parameters must serialise to an object".to_owned(),
        ));
    };

    fields
        .into_iter()
        .filter(|(_, value)| !value.is_null())
        .map(|(name, value)| {
            let value = match value {
                // Taken as-is. Quoting a string here would send the quotes.
                serde_json::Value::String(text) => text,
                other => serde_json::to_string(&other).map_err(|e| Error::Decode(e.to_string()))?,
            };
            Ok(Field { name, value })
        })
        .collect()
}

/// A form carrying the parameters and one uploaded file.
///
/// `field` must match the name the parameters refer to with `attach://`, or
/// Telegram receives a reference to a part that is not there.
///
/// # Errors
///
/// If the parameters do not serialise to an object, or the file's MIME type is
/// not usable.
pub(crate) fn form_with_file<P: Serialize>(
    params: &P,
    field: &str,
    file: InputFile,
) -> Result<Form> {
    form_with_files(params, Attachments::from([(field.to_owned(), file)]))
}

/// A form carrying the parameters and every attached file.
///
/// # Errors
///
/// If the parameters do not serialise to an object, a file is not given as
/// bytes, or its MIME type is not usable.
pub(crate) fn form_with_files<P: Serialize>(params: &P, files: Attachments) -> Result<Form> {
    let mut form = Form::new();
    for Field { name, value } in text_fields(params)? {
        form = form.text(name, value);
    }
    for (name, file) in files {
        form = form.part(name, file_part(file)?);
    }
    Ok(form)
}

fn file_part(file: InputFile) -> Result<Part> {
    let InputFile::Bytes {
        filename,
        data,
        mime_type,
    } = file
    else {
        return Err(Error::Decode(
            "this file can only be uploaded as bytes; a file_id or URL is not \
             accepted for it"
                .to_owned(),
        ));
    };

    Part::bytes(data)
        .file_name(filename)
        .mime_str(&mime_type)
        .map_err(Error::decode)
}

/// Checks that every `attach://` reference in the media has a file, and every
/// file a reference.
///
/// `media` is whatever holds the media: one item, a list of them, or a rich
/// message with media deep inside its blocks. Two items may refer to the same
/// file.
///
/// # Errors
///
/// [`Error::Serialization`], naming the first reference or file left over.
pub(crate) fn check_attachments<M: Serialize>(media: &M, files: &Attachments) -> Result<()> {
    let media = serde_json::to_value(media)?;
    let mut referenced = BTreeSet::new();
    collect_references(&media, &mut referenced);
    let attached: BTreeSet<&str> = files.keys().map(String::as_str).collect();

    let problem = if let Some(name) = referenced.difference(&attached).next() {
        format!("the media refers to `attach://{name}`, but no file is attached as `{name}`")
    } else if let Some(name) = attached.difference(&referenced).next() {
        format!("a file is attached as `{name}`, but no media refers to `attach://{name}`")
    } else {
        return Ok(());
    };
    Err(serde_json::Error::custom(problem).into())
}

/// Adds the name of every file that `value` refers to, at any depth.
///
/// Only the fields in [`MEDIA_FILE_FIELDS`] count. A rich message also carries
/// text, and a text that starts with `attach://` refers to nothing.
fn collect_references<'a>(value: &'a serde_json::Value, names: &mut BTreeSet<&'a str>) {
    match value {
        serde_json::Value::Array(items) => {
            for item in items {
                collect_references(item, names);
            }
        }
        serde_json::Value::Object(fields) => {
            for (field, value) in fields {
                match value.as_str() {
                    Some(file) if MEDIA_FILE_FIELDS.contains(&field.as_str()) => {
                        names.extend(file.strip_prefix("attach://"));
                    }
                    _ => collect_references(value, names),
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Serialize)]
    struct Nested {
        r#type: &'static str,
        photo: &'static str,
    }

    #[derive(Serialize)]
    struct Params {
        business_connection_id: &'static str,
        content: Nested,
        active_period: u32,
        protect_content: Option<bool>,
        caption: Option<&'static str>,
    }

    fn fields() -> Vec<Field> {
        text_fields(&Params {
            business_connection_id: "conn",
            content: Nested {
                r#type: "photo",
                photo: "attach://content",
            },
            active_period: 21600,
            protect_content: None,
            caption: Some("hello"),
        })
        .expect("serialises")
    }

    fn value_of(name: &str) -> Option<String> {
        fields()
            .into_iter()
            .find(|f| f.name == name)
            .map(|f| f.value)
    }

    /// A string field goes as itself, not as a quoted JSON string.
    ///
    /// Quoting would send the quotes, and Telegram would read a connection id
    /// that does not exist — a failure that looks like a stale connection.
    #[test]
    fn strings_are_not_quoted() {
        assert_eq!(value_of("business_connection_id").as_deref(), Some("conn"));
        assert_eq!(value_of("caption").as_deref(), Some("hello"));
    }

    /// A nested object goes as JSON, keeping the `attach://` reference intact.
    #[test]
    fn objects_go_as_json() {
        let content = value_of("content").expect("content is present");
        assert!(
            content.contains("\"photo\":\"attach://content\""),
            "the reference the part is named after must survive: {content}"
        );
    }

    /// A number goes as a bare number.
    #[test]
    fn numbers_are_not_quoted() {
        assert_eq!(value_of("active_period").as_deref(), Some("21600"));
    }

    /// An omitted field is absent, not the string `null`.
    ///
    /// `null` is a value Telegram reads, so sending it is not the same as
    /// leaving the parameter out — and every one of these params has optional
    /// fields that are usually unset.
    #[test]
    fn omitted_fields_are_dropped() {
        assert_eq!(
            value_of("protect_content"),
            None,
            "an unset optional must not arrive at all"
        );
    }
}
