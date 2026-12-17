//! Input generators and option presets shared by the randomized property tests.

use proptest::prelude::*;
use thai_tidy::{Digits, Ellipsis, Options, QuoteScope, Quotes, Yamok};

/// Characters that tend to break things, mixed with ordinary ones.
const POOL: &[char] = &[
    'ก',
    'ข',
    'น',
    'ป',
    'ม',
    'ล',
    'ว',
    'อ',
    'ญ',
    'ฐ',
    'ฤ', // consonants
    'เ',
    'แ',
    'โ',
    'า',
    'ำ',
    'ะ',
    'ๅ', // vowels that are letters
    '\u{0E31}',
    '\u{0E34}',
    '\u{0E35}',
    '\u{0E37}',
    '\u{0E38}',
    '\u{0E39}',
    '\u{0E3A}',
    '\u{0E47}',
    '\u{0E48}',
    '\u{0E49}',
    '\u{0E4A}',
    '\u{0E4B}',
    '\u{0E4C}',
    '\u{0E4D}',
    'ๆ',
    'ฯ',
    '๑',
    '๒', // Thai signs and digits
    ' ',
    ' ',
    ' ',
    '\n',
    '\r',
    '\t', // spaces count double so runs appear
    '\u{00A0}',
    '\u{3000}',
    '\u{200B}',
    '\u{FEFF}', // odd and invisible
    '.',
    '…',
    ',',
    '!',
    '(',
    ')',
    '[',
    '「',
    '」',
    '『',
    '』',
    '【',
    '】',       // punctuation and brackets
    '\u{00AD}', // soft hyphen
    '"',
    '\'',
    '\u{201C}',
    '\u{201D}',
    '\u{2018}',
    '\u{2019}', // quotes
    'a',
    'b',
    's',
    'Z',
    '1',
    '9', // Latin and digits
    'p',
    'm',
    'P',
    'M',
    ':', // times with AM and PM
    '\u{F70A}',
    '\u{F705}',
    '\u{F701}',
    '\u{F718}',
    '\u{F70F}', // old PDF codes
    '\u{F88B}',
    '\u{F88C}',
    '\u{F885}',
    '\u{F89B}',
    '\u{F89E}', // the same from Mac fonts
    '\u{1F468}',
    '\u{1F469}',
    '\u{200D}',
    '\u{FE0F}',
    '\u{2194}', // emoji, joiner, arrow
    'โ',
    'ไ', // more leading vowels
];

/// Vowels and tone marks that sit on a consonant, sara am included.
pub(crate) fn is_thai_mark(c: char) -> bool {
    matches!(c, '\u{0E31}' | '\u{0E33}'..='\u{0E3A}' | '\u{0E47}'..='\u{0E4E}')
}

pub(crate) fn text() -> impl Strategy<Value = String> {
    proptest::collection::vec(proptest::sample::select(POOL), 0..40)
        .prop_map(|v| v.into_iter().collect())
}

pub(crate) fn presets() -> Vec<Options> {
    vec![
        Options::encoding_only(),
        Options::new(),
        Options::novel(),
        Options::novel()
            .yamok(Yamok::Keep)
            .ellipsis(Ellipsis::Dots)
            .quotes(Quotes::Straight)
            .digits(Digits::Thai),
        Options::novel()
            .digits(Digits::Arabic)
            .collapse_spaces(false)
            .remove_invisible(false),
        Options::encoding_only().tight_quotes(true),
        Options::new().fix_pdf_codes(false),
        Options::novel().quote_scope(QuoteScope::Text),
        Options::subtitle(),
        Options::novel().spaced_dots(true),
        Options::new().spaced_dots(true),
        Options::new().spaced_dots(true).ellipsis(Ellipsis::Dots),
        Options::new().spaced_dots(true).digits(Digits::Thai),
        Options::subtitle()
            .spaced_dots(true)
            .ellipsis(Ellipsis::Char),
        Options::encoding_only()
            .spaced_dots(true)
            .unify_spaces(true),
        Options::novel().drop_orphan_marks(true),
        Options::encoding_only().drop_orphan_marks(true),
        Options::new().drop_orphan_marks(true).fix_pdf_codes(false),
        Options::encoding_only()
            .space_before_am_pm(true)
            .digits(Digits::Thai),
        Options::novel()
            .space_before_am_pm(false)
            .digits(Digits::Arabic),
        Options::novel().trim_trailing_spaces(true),
        Options::encoding_only().trim_trailing_spaces(true),
        Options::novel().paiyan_spacing(true),
        Options::encoding_only().paiyan_spacing(true),
        Options::subtitle().paiyan_spacing(true),
    ]
}
