//! The program as ymd runs it. The tests that translate need models, so they are ignored unless
//! asked for:
//!
//! `scripts/models.py get en-es fr-en en-ja && cargo test --release -- --include-ignored`
//!
//! `YMD_TRANSLATE_BIN` tests another copy of the program, such as the one of a package.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

use serde_json::{Value, json};

const ENGLISH: [&str; 3] = [
    "We now have four-month-old mice.",
    "They used to be ill, and are not any more.",
    "Thank you very much for coming to this talk.",
];

fn program() -> Command {
    let built = env!("CARGO_BIN_EXE_ymd-translate");
    Command::new(std::env::var_os("YMD_TRANSLATE_BIN").unwrap_or(built.into()))
}

fn models() -> PathBuf {
    let models = Path::new(env!("CARGO_MANIFEST_DIR")).join("models");
    assert!(
        models.is_dir(),
        "run scripts/models.py get en-es fr-en en-ja"
    );
    models
}

/// A folder of a test, gone when it ends.
struct Folder(PathBuf);

impl Folder {
    /// The name has a space, quotes and accents, as those of the people do.
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("ymd {} «{n}» ñ", std::process::id());
        let path = std::env::temp_dir().join(name);
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn text(&self, body: &str) -> PathBuf {
        let file = self.0.join("text.jsonl");
        std::fs::write(&file, body).unwrap();
        file
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn lines(texts: &[&str]) -> String {
    let numbered = texts.iter().enumerate();
    numbered
        // They don't have to be in a row.
        .map(|(i, text)| json!({ "id": i * 10, "text": text }).to_string() + "\n")
        .collect()
}

/// Whether it ended well, and what it said.
fn run(body: &str, models: &Path, more: &[&str]) -> (bool, Vec<Value>) {
    let folder = Folder::new();
    let output = program()
        .args(["--protocol", "1", "--text"])
        .arg(folder.text(body))
        .arg("--models")
        .arg(models)
        .args(more)
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    // Not a word of the text there either.
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    let text = String::from_utf8(output.stdout).unwrap();
    let lines = text.lines().map(|l| serde_json::from_str(l).expect(l));
    (output.status.success(), lines.collect())
}

fn kinds(events: &[Value]) -> Vec<&str> {
    events.iter().map(|e| e["type"].as_str().unwrap()).collect()
}

/// What `texts` are in another language.
fn translate(texts: &[&str], more: &[&str]) -> Vec<String> {
    let (ok, events) = run(&lines(texts), &models(), more);
    assert!(ok, "{events:?}");
    let said = events.iter().filter(|e| e["type"] == "sentence");
    let said: Vec<&Value> = said.collect();
    let ids: Vec<u64> = said.iter().map(|e| e["id"].as_u64().unwrap()).collect();
    let want: Vec<u64> = (0..texts.len() as u64).map(|i| i * 10).collect();
    assert_eq!(ids, want);
    said.iter()
        .map(|e| e["text"].as_str().unwrap().into())
        .collect()
}

#[test]
fn says_its_version() {
    let output = program().arg("--version").output().unwrap();
    let version = concat!("ymd-translate ", env!("CARGO_PKG_VERSION"), "\n");
    assert_eq!(String::from_utf8(output.stdout).unwrap(), version);
    assert!(output.status.success());
}

#[test]
fn says_why_it_fails() {
    let empty = Folder::new();
    let good = lines(&ENGLISH);
    let long = lines(&[&"word ".repeat(1_000)]);
    let endless = lines(&["word"; 200_000]);
    for (body, more, kind) in [
        (&*good, &["--to", "es"][..], "missing"),
        (&good, &["--to", "en"], "same"),
        (&good, &["--to", "es", "--from", "es"], "same"),
        (&good, &["--to", "xx"], "language"),
        (&good, &["--to", "../private"], "language"),
        (&good, &["--to", "es", "--from", "mt"], "language"),
        ("", &["--to", "es"], "language"),
        ("private words\n", &["--to", "es"], "text"),
        (&long, &["--to", "es"], "text"),
        (&endless, &["--to", "es"], "text"),
        (&good, &["--to", "es", "--private", "1"], "internal"),
        (&good, &[], "internal"),
    ] {
        let (ok, events) = run(body, &empty.0, more);
        assert!(!ok, "{more:?}");
        assert_eq!(kinds(&events), ["error"], "{more:?}");
        assert_eq!(events[0]["kind"], kind, "{more:?}");
        let detail = events[0]["detail"].as_str().unwrap();
        assert!(
            !detail.is_empty() && !detail.contains("private"),
            "{detail}"
        );
    }
}

#[test]
fn says_which_models_are_missing() {
    let empty = Folder::new();
    let french = [
        "Nous avons des souris de quatre mois.",
        "Elles étaient malades avant.",
    ];
    let (_, events) = run(&lines(&french), &empty.0, &["--to", "es"]);
    assert_eq!(events[0]["from"], "fr");
    assert_eq!(events[0]["pairs"], json!(["fr-en", "en-es"]));
}

#[test]
#[ignore = "needs models"]
fn translates_and_tells_how_far_it_is() {
    // More than a block, so that there are several notices.
    let texts: Vec<&str> = ENGLISH.iter().copied().cycle().take(300).collect();
    let (ok, events) = run(&lines(&texts), &models(), &["--to", "es"]);
    assert!(ok, "{events:?}");
    assert_eq!(
        events[0],
        json!({ "type": "ready", "protocol": 1, "from": "en", "route": ["en-es"] })
    );
    assert_eq!(events.last().unwrap(), &json!({ "type": "done" }));
    let progress = events.iter().filter(|e| e["type"] == "progress");
    let done: Vec<_> = progress.map(|e| (&e["done"], &e["total"])).collect();
    let total = json!(300);
    let want = [64, 128, 192, 256, 300].map(|n| json!(n));
    let want: Vec<_> = want.iter().map(|n| (n, &total)).collect();
    assert_eq!(done, want);

    let said = translate(&ENGLISH, &["--to", "es", "--from", "en"]);
    assert!(said[0].contains("ratones de cuatro meses"), "{said:?}");
    assert!(said[2].starts_with("Muchas gracias por"), "{said:?}");
    // The same ones whatever goes with them.
    let sentences = events.iter().filter(|e| e["type"] == "sentence");
    for (i, sentence) in sentences.enumerate() {
        assert_eq!(sentence["text"], said[i % 3]);
    }
}

#[test]
#[ignore = "needs models"]
fn goes_through_english() {
    let french = [
        "Nous avons maintenant des souris de quatre mois.",
        "Elles étaient malades avant, et ne le sont plus.",
        "Merci beaucoup.",
    ];
    let said = translate(&french, &["--to", "es"]);
    assert!(said[0].contains("cuatro meses"), "{said:?}");
    assert_eq!(said[2], "Muchas gracias.");
}

#[test]
#[ignore = "needs models"]
fn writes_languages_with_their_own_vocabulary() {
    let said = translate(&ENGLISH, &["--to", "ja"]);
    let japanese = |c: char| ('\u{3040}'..'\u{9fff}').contains(&c);
    for text in &said {
        assert!(text.chars().filter(|c| japanese(*c)).count() > 5, "{text}");
    }
}

#[test]
#[ignore = "needs models"]
fn odd_captions_come_out_whole() {
    let texts = [
        "Ebola is back.",
        "♪ Never gonna give you up ♪",
        "WHAT ARE YOU DOING?",
        "Write to a@b.com.",
        "[Music]",
        "",
        "42",
        // Invisible, and there are captions with just that.
        "\u{200b}\u{feff}\u{200e}",
    ];
    let said = translate(&texts, &["--to", "es", "--from", "en"]);
    assert!(said.iter().all(|s| !s.contains("<0x")), "{said:?}");
    assert!(said[0].contains("bola") && said[1].starts_with('♪') && said[1].ends_with('♪'));
    assert!(said[2].contains("QUÉ ESTÁS HACIENDO"), "{said:?}");
    assert!(said[3].contains("a@b.com"));
    assert_eq!(
        (&*said[4], &*said[5], &*said[6], &*said[7]),
        ("[Música]", "", "42", "")
    );
}

#[test]
#[ignore = "needs models"]
fn a_very_long_sentence_is_not_cut_short() {
    // Automatic captions can go on like this for minutes.
    let long = ["and then we went to the house near the river to see the dogs"; 20].join(" ");
    let said = translate(&[&long], &["--to", "es", "--from", "en"]).remove(0);
    assert!(said.matches("perros").count() >= 18, "{said}");
}

/// What it says of `text` with a model whose file `name` has other bytes, or isn't there.
fn with_damage(pair: &str, name: &str, bytes: Option<&[u8]>, text: &str) -> (bool, Vec<Value>) {
    let folder = Folder::new();
    let (whole, damaged) = (models().join(pair), folder.0.join(pair));
    std::fs::create_dir(&damaged).unwrap();
    for file in std::fs::read_dir(whole).unwrap() {
        let file = file.unwrap();
        if file.file_name() != name {
            std::fs::copy(file.path(), damaged.join(file.file_name())).unwrap();
        }
    }
    if let Some(bytes) = bytes {
        std::fs::write(damaged.join(name), bytes).unwrap();
    }
    let (from, to) = pair.split_once('-').unwrap();
    run(&lines(&[text]), &folder.0, &["--to", to, "--from", from])
}

#[test]
#[ignore = "needs models"]
fn a_damaged_model_is_told_and_nothing_else() {
    for name in ["model.bin", "words.bin", "source.spm"] {
        let good = std::fs::read(models().join("en-es").join(name)).unwrap();
        let mut changed = good.clone();
        for byte in changed.iter_mut().take(4_096) {
            *byte = !*byte;
        }
        // The number of words that go in every sentence.
        let mut greedy = good.clone();
        greedy[16..20].fill(0xff);
        let mut cases = vec![
            ("empty", &[][..]),
            ("cut", &good[..good.len() / 3]),
            ("changed", &changed),
        ];
        if name == "words.bin" {
            cases.push(("greedy", &greedy));
        }
        for (what, bytes) in cases {
            let (ok, events) = with_damage("en-es", name, Some(bytes), ENGLISH[0]);
            assert!(!ok, "{name}, {what}: {events:?}");
            let last = events.last().unwrap();
            assert_eq!(last["kind"], "model", "{name}, {what}: {events:?}");
        }
    }
}

#[test]
#[ignore = "needs models"]
fn damage_that_only_some_characters_find_is_told_too() {
    let name = "source.spm";
    let good = std::fs::read(models().join("en-es").join(name)).unwrap();
    // The words are whole and the table of equivalent characters is not.
    let cut = &good[..good.len() * 4 / 5];
    let (ok, events) = with_damage("en-es", name, Some(cut), "It costs\u{a0}10 º.");
    assert!(!ok, "{events:?}");
    assert_eq!(events.last().unwrap()["kind"], "model", "{events:?}");
}

#[test]
#[ignore = "needs models"]
fn a_language_with_its_own_vocabulary_needs_it() {
    let (ok, events) = with_damage("en-ja", "target.spm", None, ENGLISH[0]);
    assert!(!ok, "{events:?}");
    assert_eq!(events[0]["kind"], "model", "{events:?}");
}

#[test]
#[ignore = "needs models"]
fn ends_when_nobody_reads() {
    let folder = Folder::new();
    let texts: Vec<&str> = ENGLISH.iter().copied().cycle().take(20_000).collect();
    let mut child = program()
        .args(["--protocol", "1", "--to", "es", "--text"])
        .arg(folder.text(&lines(&texts)))
        .arg("--models")
        .arg(models())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    assert!(!child.wait().unwrap().success());
}
