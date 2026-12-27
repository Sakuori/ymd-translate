//! The command line. Paths are kept as the system gives them, so any name works.

use std::ffi::OsString;
use std::path::PathBuf;

use crate::events::PROTOCOL;

#[derive(Debug, PartialEq, Eq)]
pub struct Args {
    /// The sentences, one JSON object per line.
    pub text: PathBuf,
    /// The folder with a folder per model, such as `en-es`.
    pub models: PathBuf,
    /// The language to translate to, as an ISO 639-1 code.
    pub to: String,
    /// The language of the text. Without it, the text tells.
    pub from: Option<String>,
}

/// Reads the arguments that follow the name of the program. What it says of a wrong one never
/// repeats it, since it could be a path.
pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Args, String> {
    let (mut text, mut models, mut to, mut from, mut protocol) = (None, None, None, None, None);
    let mut args = args.into_iter();
    while let Some(name) = args.next() {
        let value = args.next().ok_or("an argument has no value")?;
        let as_text = value.to_string_lossy().into_owned();
        match name.to_string_lossy().as_ref() {
            "--protocol" => protocol = Some(as_text),
            "--text" => text = Some(PathBuf::from(value)),
            "--models" => models = Some(PathBuf::from(value)),
            "--to" => to = Some(as_text),
            "--from" => from = Some(as_text),
            _ => return Err("there is an unknown argument".into()),
        }
    }
    if protocol.as_deref() != Some(PROTOCOL.to_string().as_str()) {
        return Err(format!("this version speaks --protocol {PROTOCOL}"));
    }
    Ok(Args {
        text: text.ok_or("--text is missing")?,
        models: models.ok_or("--models is missing")?,
        to: to.ok_or("--to is missing")?,
        from,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(line: &str) -> Result<Args, String> {
        parse(line.split_whitespace().map(OsString::from))
    }

    #[test]
    fn reads_what_ymd_sends() {
        let args = read("--protocol 1 --text a.jsonl --models m --to es --from en").unwrap();
        assert_eq!(
            args,
            Args {
                text: "a.jsonl".into(),
                models: "m".into(),
                to: "es".into(),
                from: Some("en".into()),
            }
        );
        let args = read("--protocol 1 --to es --models m --text a.jsonl").unwrap();
        assert!(args.from.is_none());
    }

    #[test]
    fn says_what_is_wrong() {
        for (line, why) in [
            ("--text a --models m --to es", "--protocol 1"),
            ("--protocol 2 --text a --models m --to es", "--protocol 1"),
            ("--protocol 1 --models m --to es", "--text is missing"),
            ("--protocol 1 --text a --to es", "--models is missing"),
            ("--protocol 1 --text a --models m", "--to is missing"),
            ("--protocol 1 --text", "has no value"),
            ("--protocol 1 /private/a.jsonl v", "unknown argument"),
        ] {
            let error = read(line).unwrap_err();
            assert!(error.contains(why), "{line}: {error}");
            assert!(!error.contains("private"), "{line}: {error}");
        }
    }
}
