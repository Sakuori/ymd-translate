//! The languages there are models for, and how to get from one to another.

use whatlang::{Detector, Lang};

use crate::events::Sentence;

/// The code of each language, and how `whatlang` calls it. It doesn't know Malay, so that one has
/// to be told.
const LANGUAGES: [(&str, Option<Lang>); 50] = [
    ("ar", Some(Lang::Ara)),
    ("bg", Some(Lang::Bul)),
    ("ca", Some(Lang::Cat)),
    ("cs", Some(Lang::Ces)),
    ("da", Some(Lang::Dan)),
    ("de", Some(Lang::Deu)),
    ("el", Some(Lang::Ell)),
    ("en", Some(Lang::Eng)),
    ("es", Some(Lang::Spa)),
    ("et", Some(Lang::Est)),
    ("fi", Some(Lang::Fin)),
    ("fr", Some(Lang::Fra)),
    ("he", Some(Lang::Heb)),
    ("hi", Some(Lang::Hin)),
    ("hr", Some(Lang::Hrv)),
    ("hu", Some(Lang::Hun)),
    ("id", Some(Lang::Ind)),
    ("it", Some(Lang::Ita)),
    ("ja", Some(Lang::Jpn)),
    ("ko", Some(Lang::Kor)),
    ("lt", Some(Lang::Lit)),
    ("lv", Some(Lang::Lav)),
    ("ms", None),
    ("nl", Some(Lang::Nld)),
    ("no", Some(Lang::Nob)),
    ("pl", Some(Lang::Pol)),
    ("pt", Some(Lang::Por)),
    ("ro", Some(Lang::Ron)),
    ("ru", Some(Lang::Rus)),
    ("sk", Some(Lang::Slk)),
    ("sl", Some(Lang::Slv)),
    ("sv", Some(Lang::Swe)),
    ("th", Some(Lang::Tha)),
    ("tr", Some(Lang::Tur)),
    ("uk", Some(Lang::Ukr)),
    ("vi", Some(Lang::Vie)),
    ("zh", Some(Lang::Cmn)),
    // Known only so as not to take them for a language there is a model for.
    ("sr", Some(Lang::Srp)),
    ("mk", Some(Lang::Mkd)),
    ("be", Some(Lang::Bel)),
    ("fa", Some(Lang::Pes)),
    ("ur", Some(Lang::Urd)),
    ("mr", Some(Lang::Mar)),
    ("ne", Some(Lang::Nep)),
    ("yi", Some(Lang::Yid)),
    ("af", Some(Lang::Afr)),
    ("tl", Some(Lang::Tgl)),
    ("az", Some(Lang::Aze)),
    ("cy", Some(Lang::Cym)),
    ("la", Some(Lang::Lat)),
];

/// Those there is no model for.
const WITHOUT_MODEL: [&str; 13] = [
    "sr", "mk", "be", "fa", "ur", "mr", "ne", "yi", "af", "tl", "az", "cy", "la",
];

/// Every model translates to or from this one.
const PIVOT: &str = "en";

/// Sentences that are enough to tell a language.
const SAMPLE: usize = 200;

/// The code as this program writes it, if there are models for it.
pub fn known(code: &str) -> Option<&'static str> {
    let (known, _) = LANGUAGES.iter().find(|(known, _)| *known == code)?;
    (!WITHOUT_MODEL.contains(known)).then_some(known)
}

/// The models between two languages: one if either is English, and otherwise two, through it.
pub fn route(from: &str, to: &str) -> Vec<String> {
    let pair = |a: &str, b: &str| format!("{a}-{b}");
    if from == PIVOT || to == PIVOT {
        vec![pair(from, to)]
    } else {
        vec![pair(from, PIVOT), pair(PIVOT, to)]
    }
}

/// Whether it is written without spaces between sentences.
pub fn joins_without_space(code: &str) -> bool {
    matches!(code, "ja" | "zh" | "th")
}

/// The language most of the text is in, unless it can't be told.
pub fn of(sentences: &[Sentence]) -> Option<&'static str> {
    // From all over the text: it may start with a song or a greeting in another one.
    let step = sentences.len().div_ceil(SAMPLE).max(1);
    let some = sentences.iter().step_by(step).map(|s| s.text.as_str());
    let sample = some.collect::<Vec<_>>().join("\n");
    let names = LANGUAGES.iter().filter_map(|(_, name)| *name).collect();
    let found = Detector::with_allowlist(names).detect(&sample)?;
    let (code, _) = LANGUAGES
        .iter()
        .find(|(_, name)| *name == Some(found.lang()))?;
    found.is_reliable().then_some(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sentences(texts: &[&str]) -> Vec<Sentence> {
        let numbered = texts.iter().zip(0..);
        numbered
            .map(|(text, id)| Sentence {
                id,
                text: (*text).into(),
            })
            .collect()
    }

    #[test]
    fn goes_through_english_when_neither_is() {
        assert_eq!(route("en", "es"), ["en-es"]);
        assert_eq!(route("ja", "en"), ["ja-en"]);
        assert_eq!(route("fr", "es"), ["fr-en", "en-es"]);
    }

    #[test]
    fn a_code_is_never_anything_else() {
        for code in ["../en", "", "EN", "en-US", "mt", "sr", "xx"] {
            assert_eq!(known(code), None, "{code}");
        }
        assert_eq!(known("hr"), Some("hr"));
    }

    #[test]
    fn the_text_tells_its_language() {
        for (want, texts) in [
            (
                "en",
                &[
                    "Now we have four-month-old mice.",
                    "They used to be ill, and are not any more.",
                ][..],
            ),
            (
                "es",
                &[
                    "Ahora tenemos ratones de cuatro meses.",
                    "Antes estaban enfermos y ya no lo están.",
                ],
            ),
            (
                "fr",
                &[
                    "Nous avons maintenant des souris de quatre mois.",
                    "Elles étaient malades et ne le sont plus.",
                ],
            ),
            (
                "pt",
                &[
                    "Agora temos ratos com quatro meses de idade.",
                    "Eles estavam doentes e já não estão.",
                ],
            ),
            (
                "ja",
                &[
                    "今は四か月のマウスがいます。",
                    "以前は病気でしたが、今は違います。",
                ],
            ),
            (
                "ru",
                &[
                    "Теперь у нас есть четырёхмесячные мыши.",
                    "Раньше они болели, а теперь нет.",
                ],
            ),
        ] {
            assert_eq!(of(&sentences(texts)), Some(want));
        }
        // Not for the only one of its alphabet there is a model for.
        for text in [
            "این یک متن فارسی است و پس از آن ادامه می‌یابد.",
            "ही मराठी भाषा आहे आणि ती सुंदर आहे.",
        ] {
            let found = of(&sentences(&[text]));
            assert_eq!(found.and_then(known), None, "{found:?}");
        }
        assert_eq!(of(&sentences(&["42", "…"])), None);
        assert_eq!(of(&[]), None);
    }
}
