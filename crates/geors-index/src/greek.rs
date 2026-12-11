//! Greek accent folding for the text analyzer.
//!
//! tantivy's `AsciiFoldingFilter` only folds Latin letters, so "Λευκωσία"
//! and "λευκωσια" (Greek is often typed without the tonos) were different
//! words. Runs after `LowerCaser`: strips tonos and dialytika from lowercase
//! Greek letters and maps final sigma to sigma.

use std::mem;

use tantivy::tokenizer::{Token, TokenFilter, TokenStream, Tokenizer};

/// Token filter folding Greek accents ("λευκωσία" -> "λευκωσια").
#[derive(Clone)]
pub struct GreekFolding;

impl TokenFilter for GreekFolding {
    type Tokenizer<T: Tokenizer> = GreekFoldingFilter<T>;

    fn transform<T: Tokenizer>(self, tokenizer: T) -> Self::Tokenizer<T> {
        GreekFoldingFilter {
            tokenizer,
            buffer: String::new(),
        }
    }
}

#[derive(Clone)]
pub struct GreekFoldingFilter<T> {
    tokenizer: T,
    buffer: String,
}

impl<T: Tokenizer> Tokenizer for GreekFoldingFilter<T> {
    type TokenStream<'a> = GreekFoldingTokenStream<'a, T::TokenStream<'a>>;

    fn token_stream<'a>(&'a mut self, text: &'a str) -> Self::TokenStream<'a> {
        self.buffer.clear();
        GreekFoldingTokenStream {
            tail: self.tokenizer.token_stream(text),
            buffer: &mut self.buffer,
        }
    }
}

pub struct GreekFoldingTokenStream<'a, T> {
    buffer: &'a mut String,
    tail: T,
}

/// Lowercase Greek letter without accents; other characters unchanged.
pub fn fold_char(c: char) -> char {
    match c {
        'ά' | 'ἀ' | 'ἁ' | 'ὰ' | 'ᾶ' => 'α',
        'έ' | 'ἐ' | 'ἑ' | 'ὲ' => 'ε',
        'ή' | 'ἠ' | 'ἡ' | 'ὴ' | 'ῆ' => 'η',
        'ί' | 'ϊ' | 'ΐ' | 'ἰ' | 'ἱ' | 'ὶ' | 'ῖ' => 'ι',
        'ό' | 'ὀ' | 'ὁ' | 'ὸ' => 'ο',
        'ύ' | 'ϋ' | 'ΰ' | 'ὐ' | 'ὑ' | 'ὺ' | 'ῦ' => 'υ',
        'ώ' | 'ὠ' | 'ὡ' | 'ὼ' | 'ῶ' => 'ω',
        'ς' => 'σ',
        _ => c,
    }
}

fn needs_folding(text: &str) -> bool {
    text.chars().any(|c| fold_char(c) != c)
}

impl<T: TokenStream> TokenStream for GreekFoldingTokenStream<'_, T> {
    fn advance(&mut self) -> bool {
        if !self.tail.advance() {
            return false;
        }
        let text = &self.tail.token().text;
        if !text.is_ascii() && needs_folding(text) {
            self.buffer.clear();
            self.buffer.extend(text.chars().map(fold_char));
            mem::swap(&mut self.tail.token_mut().text, self.buffer);
        }
        true
    }

    fn token(&self) -> &Token {
        self.tail.token()
    }

    fn token_mut(&mut self) -> &mut Token {
        self.tail.token_mut()
    }
}

#[cfg(test)]
mod tests {
    use crate::text::{analyzer, tokenize};

    #[test]
    fn folds_tonos_dialytika_and_final_sigma() {
        let mut a = analyzer();
        assert_eq!(tokenize(&mut a, "Λευκωσία"), vec!["λευκωσια"]);
        assert_eq!(tokenize(&mut a, "λευκωσια"), vec!["λευκωσια"]);
        assert_eq!(tokenize(&mut a, "ΛΕΥΚΩΣΙΑΣ"), vec!["λευκωσιασ"]);
        assert_eq!(tokenize(&mut a, "Λευκωσίας"), vec!["λευκωσιασ"]);
        assert_eq!(
            tokenize(&mut a, "Πειραιάς Προϊόν"),
            vec!["πειραιασ", "προιον"]
        );
        // Latin is left to the ASCII folding filter.
        assert_eq!(tokenize(&mut a, "Städtle"), vec!["stadtle"]);
    }
}
