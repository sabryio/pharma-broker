//! What makes two posts the same post.
//!
//! The same shop posts the same text in several pharmacy groups. Each copy is its own message and
//! keeps its own row, because each really was posted in that group - but one offer costs one model
//! call, not three, and appears once in the list.
//!
//! The key is built from the content and nothing else: the sender, the words with the accents and
//! the punctuation taken out, and every figure in the text. Deliberately not from the reading, which
//! is where the same feature fails in the older app: a copy the model spelled differently ("5" against
//! "٥", a shortened drug name) would key differently and become a second post.
//!
//! Conservative in the direction that costs money: two different senders never match, and a changed
//! price, quantity, strength or expiry changes the key, so a shop re-posting at a new price is a new
//! post even inside the window.

/// FNV-1a, 64-bit. Small, dependency-free and stable across releases, which `std`'s hasher is not -
/// a key that changes between builds would silently re-parse yesterday's posts.
fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;

    for byte in bytes {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }

    hash
}

/// Arabic-Indic digits and the Arabic decimal separator, folded to the characters the rest of the
/// app compares. A post written with ٥ and one written with 5 are the same post.
fn fold_digits(text: &str) -> String {
    text.chars()
        .map(|character| match character {
            '\u{0660}'..='\u{0669}' => char::from(b'0' + (character as u32 - 0x0660) as u8),
            '\u{06F0}'..='\u{06F9}' => char::from(b'0' + (character as u32 - 0x06F0) as u8),
            '\u{066B}' | '\u{066C}' => '.',
            other => other,
        })
        .collect()
}

/// The words, with what does not change the meaning taken out: the tatweel that stretches letters,
/// the diacritics that only carry pronunciation, and every mark that is not a letter or a digit.
fn fold_words(text: &str) -> String {
    let mut folded = String::with_capacity(text.len());
    let mut last_was_space = true;

    for character in text.chars() {
        let keep = match character {
            '\u{0640}' => false,
            '\u{064B}'..='\u{065F}' | '\u{0670}' => false,
            other => other.is_alphanumeric(),
        };

        if keep {
            for lowered in character.to_lowercase() {
                folded.push(lowered);
            }

            last_was_space = false;
        } else if !last_was_space {
            folded.push(' ');
            last_was_space = true;
        }
    }

    folded.trim().to_owned()
}

/// The figures in the text, in the order they were written.
///
/// Not sorted, deliberately: sorting would let "5 at 450" and "450 at 5" key the same, and those are a
/// quantity and a price swapped. A miss costs one model call; a wrong match puts a wrong price on a
/// card a shop acts on, so the key is conservative about order too.
fn figures(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut current = String::new();

    for character in fold_digits(text).chars() {
        if character.is_ascii_digit() || (character == '.' && !current.is_empty()) {
            current.push(character);
        } else if !current.is_empty() {
            found.push(std::mem::take(&mut current));
        }
    }

    if !current.is_empty() {
        found.push(current);
    }

    found
}

/// The fingerprint of one post: the sender, the folded words and the figures, hashed.
pub fn of(sender: &str, body: &str) -> String {
    // The digits are folded first, so the words and the figures are looking at the same characters:
    // otherwise "٥" survives in the words while the figures read "5", and the two posts key apart.
    let folded_body = fold_digits(body);

    let sender = fold_words(&fold_digits(sender));
    let words = fold_words(&folded_body);
    let figures = figures(&folded_body).join(",");

    format!(
        "{:016x}",
        fnv1a(format!("{sender}\u{1f}{words}\u{1f}{figures}").as_bytes())
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const SENDER: &str = "201000000001";

    #[test]
    fn the_same_words_and_figures_key_the_same() {
        let first = of(SENDER, "متوفر اوجمنتين 20 علبه سعر 95");
        let second = of(SENDER, "متوفر اوجمنتين 20 علبه سعر 95");
        assert_eq!(first, second);
    }

    #[test]
    fn the_arabic_digits_are_the_same_figures_as_the_latin_ones() {
        // The failure this prevents: the model writes ٥, the next copy says 5, and the older app
        // keys them differently and shows two posts for one offer.
        assert_eq!(of(SENDER, "متوفر ٥ علب سعر ٩٥"), of(SENDER, "متوفر 5 علب سعر 95"));
    }

    #[test]
    fn a_changed_price_is_a_different_post() {
        assert_ne!(
            of(SENDER, "متوفر اوجمنتين 20 علبه سعر 95"),
            of(SENDER, "متوفر اوجمنتين 20 علبه سعر 90")
        );
    }

    #[test]
    fn a_changed_quantity_is_a_different_post() {
        assert_ne!(
            of(SENDER, "متوفر اوجمنتين 20 علبه سعر 95"),
            of(SENDER, "متوفر اوجمنتين 25 علبه سعر 95")
        );
    }

    #[test]
    fn swapped_figures_are_not_the_same_post() {
        // A quantity and a price the other way round. Sorted, these would key the same and a shop
        // would see a wrong price; a miss here costs one model call, which is the cheaper mistake.
        assert_ne!(of(SENDER, "متوفر 5 علب بسعر 450"), of(SENDER, "متوفر 450 علبه بسعر 5"));
    }

    #[test]
    fn two_senders_never_share_a_key() {
        // Two shops offering the same medicine at the same price are two real offers.
        assert_ne!(
            of("201000000001", "متوفر اوجمنتين 20 علبه سعر 95"),
            of("201000000002", "متوفر اوجمنتين 20 علبه سعر 95")
        );
    }

    #[test]
    fn punctuation_and_spacing_do_not_change_the_key() {
        assert_eq!(
            of(SENDER, "متوفر اوجمنتين 20 علبه سعر 95"),
            of(SENDER, "متوفر  اوجمنتين، 20 علبه — سعر 95!")
        );
    }
}
