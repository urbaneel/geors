//! Greeklish: Greek typed in Latin letters the way people do it on phones
//! ("texniki", "exarxeia", "lefkosia", "pireas"), which matches neither the
//! English names nor the scholarly transliteration of the Greek ones.
//!
//! Both sides go through one lossy key: Greek names are transliterated
//! letter by letter, then the Latin text (that or the user's query) is
//! folded so that the usual spellings collapse: ch/kh/h/x -> x, ks -> x,
//! y -> i, ei/oi -> i, ai -> e, ou -> u, au/eu and af/ef before a consonant
//! -> av/ev, mp -> b, nt -> d, gk/gg -> g, ph -> f, doubled letters -> one.
//! The key is only ever an extra alternative of a word, never a
//! replacement, so its collisions can add matches but not lose any.

use crate::greek::fold_char;

fn is_greek(c: char) -> bool {
    ('\u{0370}'..='\u{03FF}').contains(&c) || ('\u{1F00}'..='\u{1FFF}').contains(&c)
}

/// Whether `text` contains Greek letters.
pub fn has_greek(text: &str) -> bool {
    text.chars().any(is_greek)
}

/// Letter-by-letter transliteration of lowercase Greek ("τεχνική" -> "techniki").
fn greek_to_latin(word: &str) -> String {
    let mut out = String::with_capacity(word.len());
    let mut prev = ' ';
    for c in word.chars().flat_map(char::to_lowercase).map(fold_char) {
        let after = std::mem::replace(&mut prev, c);
        out.push_str(match c {
            // ου, αυ, ευ: the folding turns them into u, av/ev.
            'υ' if matches!(after, 'α' | 'ε' | 'ο') => "u",
            'α' => "a",
            'β' => "v",
            'γ' => "g",
            'δ' => "d",
            'ε' => "e",
            'ζ' => "z",
            'η' => "i",
            'θ' => "th",
            'ι' => "i",
            'κ' => "k",
            'λ' => "l",
            'μ' => "m",
            'ν' => "n",
            'ξ' => "ks",
            'ο' => "o",
            'π' => "p",
            'ρ' => "r",
            'σ' => "s",
            'τ' => "t",
            'υ' => "y",
            'φ' => "f",
            'χ' => "ch",
            'ψ' => "ps",
            'ω' => "o",
            _ => {
                out.push(c);
                continue;
            }
        });
    }
    out
}

fn is_vowel(c: u8) -> bool {
    matches!(c, b'a' | b'e' | b'i' | b'o' | b'u' | b'y' | b'w')
}

/// Fold lowercase Latin letters into the Greeklish key. `None` unless the
/// word is all ASCII letters.
fn latin_fold(word: &str) -> Option<String> {
    let b = word.as_bytes();
    if b.is_empty() || !b.iter().all(u8::is_ascii_lowercase) {
        return None;
    }
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let two = if i + 1 < b.len() {
            &b[i..i + 2]
        } else {
            &b[i..i + 1]
        };
        let (rep, used): (&[u8], usize) = match two {
            b"th" => (b"th", 2),
            b"ph" => (b"f", 2),
            b"ch" | b"kh" | b"ks" => (b"x", 2),
            b"ps" => (b"ps", 2),
            b"ou" => (b"u", 2),
            b"ei" | b"oi" | b"yi" => (b"i", 2),
            b"ai" => (b"e", 2),
            b"au" => (b"av", 2),
            b"eu" => (b"ev", 2),
            b"mp" => (b"b", 2),
            b"nt" => (b"d", 2),
            b"gk" | b"gg" | b"gh" => (b"g", 2),
            b"dh" => (b"d", 2),
            b"ck" => (b"k", 2),
            // af/ef before a consonant is the diphthong αυ/ευ ("lefkosia").
            b"af" | b"ef" if i + 2 < b.len() && !is_vowel(b[i + 2]) => {
                (if b[i] == b'a' { b"av" } else { b"ev" }, 2)
            }
            _ => (
                match b[i] {
                    b'h' | b'x' => b"x",
                    b'y' => b"i",
                    b'w' => b"o",
                    b'c' | b'q' => b"k",
                    _ => &b[i..i + 1],
                },
                1,
            ),
        };
        out.extend_from_slice(rep);
        i += used;
    }
    out.dedup();
    String::from_utf8(out).ok()
}

/// Key of a single Latin query word, if it differs from the word itself.
pub fn latin_key(word: &str) -> Option<String> {
    latin_fold(word).filter(|k| k != word)
}

/// Key of a Greek name, word by word ("Τεχνική Σχολή" -> "texniki sxoli").
/// `None` for text without Greek letters.
pub fn greek_key(name: &str) -> Option<String> {
    if !has_greek(name) {
        return None;
    }
    let words: Vec<String> = name
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .filter_map(|w| {
            let latin = greek_to_latin(w);
            latin_fold(&latin).or(Some(latin))
        })
        .collect();
    (!words.is_empty()).then(|| words.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn same(greek: &str, typed: &[&str]) {
        let g = greek_key(greek).unwrap();
        for t in typed {
            let k = latin_fold(t).unwrap();
            assert_eq!(k, g, "{t:?} vs {greek:?}");
        }
    }

    #[test]
    fn usual_spellings_meet_the_greek_name() {
        same("Τεχνική", &["texniki", "techniki", "tehniki"]);
        same(
            "Εξάρχεια",
            &["exarxeia", "exarcheia", "eksarxia", "exarhia"],
        );
        same("Λευκωσία", &["lefkosia", "leukosia", "levkosia"]);
        same("Πειραιάς", &["pireas", "peiraias", "peireas"]);
        same("Γλυφάδα", &["glyfada", "glifada"]);
        same("Χαλάνδρι", &["halandri", "chalandri", "xalandri"]);
        same("Αμπελόκηποι", &["ampelokipoi", "abelokipi"]);
        same("Σύνταγμα", &["syntagma", "sidagma", "sintagma"]);
        same("Θησείο", &["thiseio", "thisio"]);
        same("Κηφισιά", &["kifisia", "kifissia", "kifisia"]);
        same("Λεμεσός", &["lemesos"]);
        same("Μοναστηράκι", &["monastiraki"]);
    }

    #[test]
    fn keys() {
        assert_eq!(greek_key("Τεχνική Σχολή").as_deref(), Some("texniki sxoli"));
        assert_eq!(greek_key("Limassol"), None);
        assert_eq!(latin_key("texniki").as_deref(), None); // already a key
        assert_eq!(latin_key("techniki").as_deref(), Some("texniki"));
        assert_eq!(latin_key("café"), None);
        assert_eq!(latin_key("bus20"), None);
    }
}
