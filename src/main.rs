//! Offline translation for [ymd](https://github.com/Sakuori/ymd): reads a file of sentences and
//! writes them in another language, as `PROTOCOL.md` says. It has no network code and writes no
//! files.

mod args;
mod events;
mod languages;
mod pair;

use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Read, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::process::ExitCode;

use args::Args;
use events::{Event, Kind, PROTOCOL, Sentence, Told, say};
use pair::Pair;

/// Why it could not finish.
enum Failure {
    Told(Told),
    /// Nobody is reading: there is no one to tell.
    Unheard,
}

impl From<Told> for Failure {
    fn from(told: Told) -> Self {
        Self::Told(told)
    }
}

/// Says something to whoever runs the program.
fn tell(out: &mut impl Write, event: &Event) -> Result<(), Failure> {
    say(out, event).map_err(|_| Failure::Unheard)
}

/// Ten hours of speech are less than one of these megabytes.
const TEXT_BYTES: u64 = 4 * 1024 * 1024;
/// Bytes of a sentence at most.
const SENTENCE_BYTES: usize = 4 * 1024;
/// Sentences translated between two notices of progress.
const BLOCK: usize = 64;
/// Each thread takes some more memory.
const MAX_THREADS: usize = 8;

fn main() -> ExitCode {
    // What a panic says could carry the text. The protocol tells that something failed.
    std::panic::set_hook(Box::new(|_| {}));
    let mut out = BufWriter::new(io::stdout().lock());
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.first().is_some_and(|a| a == "--version") {
        let version = concat!(env!("CARGO_PKG_NAME"), " ", env!("CARGO_PKG_VERSION"));
        return match writeln!(out, "{version}").and_then(|()| out.flush()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        };
    }
    let work = || {
        let args = args::parse(args).map_err(|why| Told::new(Kind::Internal, why))?;
        translate(&args, &mut out)
    };
    let done = catch_unwind(AssertUnwindSafe(work))
        .unwrap_or_else(|_| Err(Told::new(Kind::Internal, "it failed").into()));
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(Failure::Unheard) => ExitCode::FAILURE,
        Err(Failure::Told(told)) => {
            // The exit code says it failed even if this can't be read.
            let _ = say(&mut out, &Event::Error(&told)).and_then(|()| out.flush());
            ExitCode::FAILURE
        }
    }
}

/// The sentences in `file`, one JSON object per line.
fn read(file: &Path) -> Result<Vec<Sentence>, Told> {
    // What the system says of it is in the language of the person.
    let unreadable = |e: io::Error| Told::new(Kind::Text, e.kind().to_string());
    let file = File::open(file).map_err(unreadable)?;
    if file.metadata().map_err(unreadable)?.len() > TEXT_BYTES {
        return Err(Told::new(Kind::Text, "the text is too long"));
    }
    let mut sentences: Vec<Sentence> = Vec::new();
    for line in BufReader::new(file.take(TEXT_BYTES)).lines() {
        let line = line.map_err(unreadable)?;
        let sentence: Sentence = serde_json::from_str(&line)
            // Its message can quote the line.
            .map_err(|_| Told::new(Kind::Text, "a line is not a sentence"))?;
        if sentence.text.len() > SENTENCE_BYTES {
            return Err(Told::new(Kind::Text, "a sentence is too long"));
        }
        sentences.push(sentence);
    }
    Ok(sentences)
}

/// The languages to translate from and to.
fn languages(args: &Args, sentences: &[Sentence]) -> Result<(&'static str, &'static str), Told> {
    let known = |code: &String| {
        let unknown = || Told::new(Kind::Language, "there is no model for that language");
        languages::known(code).ok_or_else(unknown)
    };
    let to = known(&args.to)?;
    let from = match &args.from {
        Some(code) => known(code)?,
        None => {
            let unclear = || Told::new(Kind::Language, "the text doesn't tell its language");
            let found = languages::of(sentences).ok_or_else(unclear)?;
            known(&found.to_string())?
        }
    };
    if from == to {
        return Err(Told {
            from: Some(from),
            ..Told::new(Kind::Same, "it already is in that language")
        });
    }
    Ok((from, to))
}

fn load(folder: &Path, from: &'static str, route: &[String]) -> Result<Vec<Pair>, Told> {
    let there = |pair: &&String| folder.join(pair).join("model.bin").is_file();
    let missing: Vec<String> = route.iter().filter(|p| !there(p)).cloned().collect();
    if !missing.is_empty() {
        return Err(Told {
            from: Some(from),
            pairs: missing,
            ..Told::new(Kind::Missing, "some models are not there")
        });
    }
    let load = |pair: &String| {
        let to = pair.rsplit('-').next().unwrap_or_default();
        Pair::load(&folder.join(pair), languages::joins_without_space(to))
    };
    route.iter().map(load).collect()
}

fn translate(args: &Args, out: &mut impl Write) -> Result<(), Failure> {
    let sentences = read(&args.text)?;
    let (from, to) = languages(args, &sentences)?;
    let route = languages::route(from, to);
    let pairs = load(&args.models, from, &route)?;
    let ready = Event::Ready {
        protocol: PROTOCOL,
        from,
        route: &route,
    };
    tell(out, &ready)?;
    out.flush().map_err(|_| Failure::Unheard)?;

    // Half of them: the computer is somebody's.
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().div_ceil(2));
    let threads = threads.min(MAX_THREADS);
    let mut done = 0;
    for block in sentences.chunks(BLOCK) {
        let mut texts: Vec<String> = block.iter().map(|s| s.text.clone()).collect();
        for pair in &pairs {
            texts = pair.translate(&texts, threads)?;
        }
        for (sentence, text) in block.iter().zip(&texts) {
            let id = sentence.id;
            tell(out, &Event::Sentence { id, text })?;
        }
        done += block.len();
        let total = sentences.len();
        tell(out, &Event::Progress { done, total })?;
        out.flush().map_err(|_| Failure::Unheard)?;
    }
    tell(out, &Event::Done)?;
    out.flush().map_err(|_| Failure::Unheard)
}
