use laravel::numeric::Decimal;

use crate::models::ReadingKind;

/// A pharmacy post read into the fields the review queue needs.
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedListing {
    pub kind: ReadingKind,
    pub medication_name: String,
    pub quantity: Option<String>,
    pub price: Option<Decimal>,
    pub confidence: u8,
}

const OFFER_WORDS: [&str; 6] = ["متوفر", "متاح", "موجود", "معروض", "متوفرين", "بيع"];
const REQUEST_WORDS: [&str; 6] = ["محتاج", "مطلوب", "محتاجين", "مطلوبين", "عايز", "مطلوبه"];
const UNITS: [&str; 16] = [
    "علبه",
    "علب",
    "قرص",
    "اقراص",
    "شريط",
    "شرايط",
    "امبول",
    "امبولات",
    "كرتونه",
    "كراتين",
    "باكو",
    "زجاجه",
    "لبوس",
    "تحاميل",
    "نقطه",
    "فوار",
];
const PRICE_WORDS: [&str; 3] = ["سعر", "بسعر", "بـ"];
const CURRENCY_WORDS: [&str; 4] = ["جنيه", "جنيهات", "ج", "ج.م"];
const NOISE_WORDS: [&str; 8] = ["يا", "دكتور", "د", "لو", "سمحت", "رجاء", "من", "فضلك"];

/// Reads one WhatsApp group message. Returns `None` when the post is not an offer or a request.
pub fn parse(text: &str) -> Option<ParsedListing> {
    let normalized = normalize(text);
    let tokens: Vec<&str> = normalized.split_whitespace().collect();

    let (kind, intent_at) = find_intent(&tokens)?;

    let mut consumed = vec![false; tokens.len()];
    consumed[intent_at] = true;

    let quantity = take_quantity(&tokens, &mut consumed);
    let price = take_price(&tokens, &mut consumed);
    let medication_name = take_name(&tokens, &consumed);

    if medication_name.is_empty() {
        return None;
    }

    let confidence = confidence(quantity.is_some(), price.is_some());

    Some(ParsedListing {
        kind,
        medication_name,
        quantity,
        price,
        confidence,
    })
}

fn confidence(has_quantity: bool, has_price: bool) -> u8 {
    let mut score = 55;

    if has_quantity {
        score += 20;
    }

    if has_price {
        score += 10;
    }

    score.min(100)
}

fn find_intent(tokens: &[&str]) -> Option<(ReadingKind, usize)> {
    tokens.iter().enumerate().find_map(|(index, token)| {
        if OFFER_WORDS.contains(token) {
            Some((ReadingKind::Offer, index))
        } else if REQUEST_WORDS.contains(token) {
            Some((ReadingKind::Request, index))
        } else {
            None
        }
    })
}

fn take_quantity(tokens: &[&str], consumed: &mut [bool]) -> Option<String> {
    for index in 0..tokens.len() {
        let next = tokens.get(index + 1)?;

        if is_number(tokens[index]) && UNITS.contains(next) {
            consumed[index] = true;
            consumed[index + 1] = true;

            return Some(format!("{} {}", digits(tokens[index]), next));
        }
    }

    None
}

fn take_price(tokens: &[&str], consumed: &mut [bool]) -> Option<Decimal> {
    for index in 0..tokens.len() {
        let token = tokens[index];

        if PRICE_WORDS.contains(&token)
            && let Some(next) = tokens.get(index + 1)
            && is_number(next)
        {
            consumed[index] = true;
            consumed[index + 1] = true;

            return digits(next).parse().ok();
        }

        if is_number(token)
            && let Some(next) = tokens.get(index + 1)
            && CURRENCY_WORDS.contains(next)
        {
            consumed[index] = true;
            consumed[index + 1] = true;

            return digits(token).parse().ok();
        }
    }

    None
}

fn take_name(tokens: &[&str], consumed: &[bool]) -> String {
    tokens
        .iter()
        .enumerate()
        .filter(|(index, token)| {
            !consumed[*index]
                && !PRICE_WORDS.contains(token)
                && !CURRENCY_WORDS.contains(token)
                && !NOISE_WORDS.contains(token)
                && !is_number(token)
                && !UNITS.contains(token)
        })
        .map(|(_, token)| *token)
        .take(4)
        .collect::<Vec<_>>()
        .join(" ")
}

fn is_number(token: &str) -> bool {
    !token.is_empty() && token.chars().all(|character| character.is_ascii_digit())
}

fn digits(token: &str) -> String {
    token.chars().filter(char::is_ascii_digit).collect()
}

/// Folds the spelling differences Egyptian posts mix together, so one word list matches all of them.
fn normalize(text: &str) -> String {
    text.chars()
        .filter_map(|character| match character {
            'أ' | 'إ' | 'آ' | 'ٱ' => Some('ا'),
            'ى' | 'ئ' => Some('ي'),
            'ة' => Some('ه'),
            'ؤ' => Some('و'),
            '\u{064B}'..='\u{0652}' | '\u{0640}' => None,
            '\u{0660}'..='\u{0669}' => char::from_u32(character as u32 - 0x0660 + 0x30),
            '\u{06F0}'..='\u{06F9}' => char::from_u32(character as u32 - 0x06F0 + 0x30),
            other => Some(other),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_an_offer_with_a_quantity_and_a_price() {
        let listing = parse("متوفر اوجمنتين 1 جم 20 علبه سعر 95").unwrap();

        assert_eq!(listing.kind, ReadingKind::Offer);
        assert_eq!(listing.medication_name, "اوجمنتين جم");
        assert_eq!(listing.quantity.as_deref(), Some("20 علبه"));
        assert_eq!(listing.price, Some("95".parse::<Decimal>().unwrap()));
        assert_eq!(listing.confidence, 85);
    }

    #[test]
    fn reads_a_request_without_a_price() {
        let listing = parse("محتاج كونجستال 20 قرص").unwrap();

        assert_eq!(listing.kind, ReadingKind::Request);
        assert_eq!(listing.medication_name, "كونجستال");
        assert_eq!(listing.quantity.as_deref(), Some("20 قرص"));
        assert_eq!(listing.price, None);
        assert_eq!(listing.confidence, 75);
    }

    #[test]
    fn reads_arabic_indic_digits_and_a_currency_word() {
        let listing = parse("متاح بروفين ٤٠٠ مجم ١٢ جنيه").unwrap();

        assert_eq!(listing.kind, ReadingKind::Offer);
        assert_eq!(listing.price, Some("12".parse::<Decimal>().unwrap()));
    }

    #[test]
    fn ignores_a_message_that_is_not_an_offer_or_a_request() {
        assert_eq!(parse("ازيك يا دكتور عامل ايه النهاردة"), None);
    }

    #[test]
    fn reads_a_request_for_cartons() {
        let listing = parse("مطلوب انسولين 3 كرتونه").unwrap();

        assert_eq!(listing.kind, ReadingKind::Request);
        assert_eq!(listing.quantity.as_deref(), Some("3 كرتونه"));
    }
}
