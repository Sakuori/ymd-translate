//! One model, which translates from one language to another.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::Mutex;

use fxtranslate::engine::Engine;
use fxtranslate::shortlist::Shortlist;

use crate::events::{Kind, Told};

/// Tokens of a piece at most. The engine cuts what is past 127, and models lose words in very long
/// sentences well before.
const PIECE_TOKENS: usize = 96;
/// Pieces that are translated together, of about the same length.
const BATCH: usize = 8;

pub struct Pair {
    engine: Engine,
    /// What goes between two pieces of a sentence once translated.
    space: &'static str,
}

impl Pair {
    /// Loads the model in `folder`. `joined`: its language is written without spaces.
    pub fn load(folder: &Path, joined: bool) -> Result<Self, Told> {
        let damaged = || Told::new(Kind::Model, "a model is damaged");
        let source = folder.join("source.spm");
        let target = folder.join("target.spm");
        // The most common models have one vocabulary for both languages.
        let target = if target.exists() { &target } else { &source };
        // The engine checks a damaged model with assertions, so it panics.
        let engine = catch_unwind(|| {
            let engine = Engine::load_mmapped(folder.join("model.bin"), &source, target).ok()?;
            let words = Shortlist::load(folder.join("words.bin")).ok()?;
            Some(engine.with_shortlist(words))
        });
        Ok(Self {
            engine: engine.ok().flatten().ok_or_else(damaged)?,
            space: if joined { "" } else { " " },
        })
    }

    /// Translates every text, on `threads` threads.
    pub fn translate(&self, texts: &[String], threads: usize) -> Result<Vec<String>, Told> {
        let fits = |piece: &str| self.engine.src_ids(piece).len() <= PIECE_TOKENS;
        let mut pieces: Vec<(usize, &str)> = Vec::new();
        for (at, text) in texts.iter().enumerate() {
            cut(text, &fits, &mut |piece| pieces.push((at, piece)));
        }
        // Those of a batch are padded to the longest one.
        let mut order: Vec<usize> = (0..pieces.len()).collect();
        order.sort_by_key(|&i| pieces[i].1.len());
        let batches = Mutex::new(order.chunks(BATCH).rev());
        let next = || {
            let mut batches = batches.lock().unwrap_or_else(|e| e.into_inner());
            batches.next()
        };
        let work = || {
            let mut done = Vec::new();
            while let Some(batch) = next() {
                let texts: Vec<&str> = batch.iter().map(|&i| pieces[i].1).collect();
                let made = self.engine.translate_batch(&texts);
                done.extend(batch.iter().copied().zip(made));
            }
            done
        };
        let failed = || Told::new(Kind::Internal, "the engine failed");
        let done = catch_unwind(AssertUnwindSafe(|| {
            std::thread::scope(|scope| {
                let workers: Vec<_> = (0..threads.max(1)).map(|_| scope.spawn(work)).collect();
                workers.into_iter().map(|worker| worker.join()).collect()
            })
        }));
        let done: Result<Vec<Vec<(usize, String)>>, _> = done.map_err(|_| failed())?;
        let mut done: Vec<(usize, String)> =
            done.map_err(|_| failed())?.into_iter().flatten().collect();
        done.sort_by_key(|(i, _)| *i);

        let mut out = vec![String::new(); texts.len()];
        for (i, text) in done {
            let whole = &mut out[pieces[i].0];
            if !whole.is_empty() {
                whole.push_str(self.space);
            }
            whole.push_str(readable(&text).trim());
        }
        Ok(out)
    }
}

/// Gives `text` to `piece`, whole if it `fits` and otherwise in halves: after a punctuation mark
/// if there is one near the middle, or else between two words, or else between two characters.
fn cut<'a>(text: &'a str, fits: &impl Fn(&str) -> bool, piece: &mut impl FnMut(&'a str)) {
    let text = text.trim();
    let half = text.floor_char_boundary(text.len() / 2);
    if text.is_empty() {
        return;
    }
    if half == 0 || fits(text) {
        return piece(text);
    }
    let near = |from: &usize| from.abs_diff(half) <= text.len() / 4;
    let ends = |c: char| ".?!…;:,。？！；：，、".contains(c);
    let closest = |found: &mut dyn Iterator<Item = usize>| {
        let inside = found.filter(near);
        inside.min_by_key(|at| at.abs_diff(half))
    };
    let mark = closest(&mut text.match_indices(ends).filter_map(|(at, mark)| {
        let after = at + mark.len();
        // Not the point of 3.5, but Chinese and Japanese have no space after theirs.
        let next = text[after..].chars().next()?;
        (next.is_whitespace() || !mark.is_ascii()).then_some(after)
    }));
    let space = || closest(&mut text.match_indices(char::is_whitespace).map(|(at, _)| at));
    let (one, other) = text.split_at(mark.or_else(space).unwrap_or(half));
    cut(one, fits, piece);
    cut(other, fits, piece);
}

/// The engine leaves the characters its vocabulary lacks as their bytes: `<0xC3><0x89>bola`.
fn readable(text: &str) -> String {
    let mut out: Vec<u8> = Vec::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("<0x") {
        out.extend_from_slice(&rest.as_bytes()[..at]);
        rest = &rest[at..];
        let byte = rest
            .get(3..5)
            .filter(|_| rest[5..].starts_with('>'))
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match byte {
            Some(byte) => {
                out.push(byte);
                rest = &rest[6..];
            }
            None => {
                out.extend_from_slice(b"<0x");
                rest = &rest[3..];
            }
        }
    }
    out.extend_from_slice(rest.as_bytes());
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cut_at(text: &str, chars: usize) -> Vec<&str> {
        let mut pieces = Vec::new();
        cut(text, &|piece| piece.chars().count() <= chars, &mut |p| {
            pieces.push(p)
        });
        pieces
    }

    #[test]
    fn bytes_become_the_characters_they_are() {
        for (raw, want) in [
            ("El <0xC3><0x89>bola", "El Ébola"),
            ("a<0x40>b.com", "a@b.com"),
            ("<0xE2><0x99><0xAA> la <0xE2><0x99><0xAA>", "♪ la ♪"),
            ("<0xZZ> <0x4", "<0xZZ> <0x4"),
            ("<0xñ>", "<0xñ>"),
            ("<0xC3> solo", "\u{fffd} solo"),
            ("sin nada", "sin nada"),
        ] {
            assert_eq!(readable(raw), want, "{raw}");
        }
    }

    #[test]
    fn what_fits_is_not_cut() {
        assert_eq!(cut_at(" Hola, a todos. ", 20), ["Hola, a todos."]);
        assert!(cut_at("  ", 20).is_empty());
    }

    #[test]
    fn a_long_sentence_is_cut_where_it_hurts_least() {
        assert_eq!(
            cut_at("It costs 3.5 dollars, and that is all.", 25),
            ["It costs 3.5 dollars,", "and that is all."]
        );
        // The comma is too far from the middle.
        assert_eq!(
            cut_at("So, one two three four five six seven", 24),
            ["So, one two three", "four five six seven"]
        );
        assert_eq!(
            cut_at("今日は天気がいい。散歩に行こう。", 9),
            ["今日は天気がいい。", "散歩に行こう。"]
        );
        // Nothing to hold on to: not a character is lost.
        let endless = "ñ".repeat(1_000);
        let pieces = cut_at(&endless, 10);
        assert!(pieces.iter().all(|p| p.chars().count() <= 10));
        assert_eq!(pieces.concat(), endless);
    }

    #[test]
    fn cutting_ends_even_if_nothing_fits() {
        assert_eq!(cut_at("abcd", 0), ["a", "b", "c", "d"]);
        assert_eq!(cut_at("ñ", 0), ["ñ"]);
    }
}
