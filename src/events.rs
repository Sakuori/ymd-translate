//! What the program reads and says: one JSON object per line. `PROTOCOL.md` describes them.

use std::io::{self, Write};

use serde::{Deserialize, Serialize};

pub const PROTOCOL: u32 = 1;

/// A line of the text to translate, and of its translation.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Sentence {
    pub id: u64,
    pub text: String,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event<'a> {
    Ready {
        protocol: u32,
        from: &'a str,
        /// The models it goes through, such as `en-es`.
        route: &'a [String],
    },
    Sentence {
        id: u64,
        text: &'a str,
    },
    Progress {
        done: usize,
        total: usize,
    },
    Done,
    Error(&'a Told),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// The models in `pairs` are not there.
    Missing,
    /// The language is not one it knows, or the text doesn't tell which one it is in.
    Language,
    /// The text already is in the language asked for.
    Same,
    /// A model is damaged.
    Model,
    Text,
    Internal,
}

/// Why it could not finish.
#[derive(Debug, Serialize)]
pub struct Told {
    pub kind: Kind,
    pub detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<&'static str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pairs: Vec<String>,
}

impl Told {
    pub fn new(kind: Kind, detail: impl Into<String>) -> Self {
        Self {
            kind,
            detail: detail.into(),
            from: None,
            pairs: Vec::new(),
        }
    }
}

/// Writes an event. It fails when nobody is reading any more.
pub fn say(out: &mut impl Write, event: &Event) -> io::Result<()> {
    serde_json::to_writer(&mut *out, event)?;
    out.write_all(b"\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(event: &Event) -> String {
        let mut out = Vec::new();
        say(&mut out, event).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn speaks_the_protocol() {
        let route = ["fr-en".to_string(), "en-es".to_string()];
        let missing = Told {
            from: Some("fr"),
            pairs: route.to_vec(),
            ..Told::new(Kind::Missing, "not there")
        };
        for (event, want) in [
            (
                Event::Ready {
                    protocol: PROTOCOL,
                    from: "fr",
                    route: &route,
                },
                r#"{"type":"ready","protocol":1,"from":"fr","route":["fr-en","en-es"]}"#,
            ),
            (
                Event::Sentence {
                    id: 7,
                    text: "«Hola»\ntú",
                },
                r#"{"type":"sentence","id":7,"text":"«Hola»\ntú"}"#,
            ),
            (
                Event::Progress {
                    done: 128,
                    total: 900,
                },
                r#"{"type":"progress","done":128,"total":900}"#,
            ),
            (Event::Done, r#"{"type":"done"}"#),
            (
                Event::Error(&missing),
                r#"{"type":"error","kind":"missing","detail":"not there","from":"fr","pairs":["fr-en","en-es"]}"#,
            ),
            (
                Event::Error(&Told::new(Kind::Model, "damaged")),
                r#"{"type":"error","kind":"model","detail":"damaged"}"#,
            ),
        ] {
            assert_eq!(line(&event), format!("{want}\n"));
        }
    }
}
