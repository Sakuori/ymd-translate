<div align="center">

<h1>ymd-translate</h1>

<p><strong>Translates text between 37 languages, on your own computer.</strong><br>Offline, with the models of Firefox.</p>

[![Release](https://img.shields.io/github/v/release/Sakuori/ymd-translate?display_name=tag&sort=semver)](https://github.com/Sakuori/ymd-translate/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Platforms: Windows, macOS and Linux](https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey)

[**Download**](https://github.com/Sakuori/ymd-translate/releases/latest) ·
[Translator](https://ymd.galexbh.dev/en/add-ons/traductor/) ·
[Usage](#usage) ·
[Protocol](PROTOCOL.md) ·
[ymd](https://github.com/Sakuori/ymd)

<p><img src=".github/cover.webp" alt="A speech bubble that turns into another one" width="560"></p>

</div>

`ymd-translate` is the program behind the [Translator](https://ymd.galexbh.dev/en/add-ons/traductor/), an add-on of [ymd](https://github.com/Sakuori/ymd) that translates transcripts and subtitles. It reads sentences and prints them in another language, as JSON lines.

> [!TIP]
> To translate subtitles without a terminal, [install ymd](https://ymd.galexbh.dev/en/descargar/) and add the Translator from its **Add-ons** section.

## Highlights

- **Offline by design.** It has no network code, and CI translates on Linux with the network cut off.
- **Fast on any processor.** The text of an hour of video takes less than a minute, without a graphics card and with about 150 MB of memory.
- **The models of Firefox**, made by Mozilla and used without changes.
- **Rust without `unsafe`** in its own code, on [fxtranslate](https://crates.io/crates/fxtranslate) by Greg Tatum: the Firefox engine, rewritten in Rust.

## Languages

Arabic, Bulgarian, Catalan, Chinese, Croatian, Czech, Danish, Dutch, English, Estonian, Finnish, French, German, Greek, Hebrew, Hindi, Hungarian, Indonesian, Italian, Japanese, Korean, Latvian, Lithuanian, Malay, Norwegian, Polish, Portuguese, Romanian, Russian, Slovak, Slovenian, Spanish, Swedish, Thai, Turkish, Ukrainian and Vietnamese.

Every model translates from English or into it. Between two other languages, the program goes through English with two models.

## Models

They come from [Firefox Translations](https://github.com/mozilla/translations), under the [MPL 2.0](https://www.mozilla.org/MPL/2.0/) license, and are published apart in the [`models-1`](https://github.com/Sakuori/ymd-translate/releases/tag/models-1) release: one package per direction, of 14 to 50 MB. [`models.lock.json`](models.lock.json) records where each file comes from and its SHA-256.

## Download

Get the package for your system from the [latest release](https://github.com/Sakuori/ymd-translate/releases/latest) and check it against `SHA256SUMS`.

| System                | Package                                         |
| --------------------- | ----------------------------------------------- |
| Windows (x64)         | `ymd-translate-x86_64-pc-windows-msvc.zip`      |
| Linux (x64)           | `ymd-translate-x86_64-unknown-linux-gnu.tar.gz` |
| macOS (Apple Silicon) | `ymd-translate-aarch64-apple-darwin.tar.gz`     |
| macOS (Intel)         | `ymd-translate-x86_64-apple-darwin.tar.gz`      |

On Intel and AMD it needs SSE4.2, which every processor has had since 2009.

## Usage

Write one sentence per line in `text.jsonl`:

```json
{"id":0,"text":"Hello, everyone."}
{"id":1,"text":"This never leaves your computer."}
```

Get a model, which `scripts/models.py` leaves in `models/en-es`, and translate:

```sh
python scripts/models.py get en-es
ymd-translate --protocol 1 --text text.jsonl --models models --from en --to es
```

It prints one JSON object per line:

```json
{"type":"ready","protocol":1,"from":"en","route":["en-es"]}
{"type":"sentence","id":0,"text":"Hola, todos."}
{"type":"sentence","id":1,"text":"Esto nunca deja tu computadora."}
{"type":"progress","done":2,"total":2}
{"type":"done"}
```

Without `--from`, the program works out the language from the text. [PROTOCOL.md](PROTOCOL.md) (in Spanish) describes every argument, message and error.

## Building from source

You need stable Rust, and Python to get the models.

```sh
cargo test                                            # without models
python scripts/models.py get en-es fr-en en-ja        # leaves them in ./models
cargo test --release -- --include-ignored             # translates for real
```

To publish other models, run `python scripts/models.py lock`, review the change in `models.lock.json` and start the **Models** workflow with a new name, such as `models-2`.

## License

[MIT](LICENSE). Each package includes the licenses of the libraries it carries. The models keep theirs, MPL 2.0.
