//! Writing-style choices: mai yamok spacing, ellipsis, quotes, digits, spaces.
//! Every one of these is off unless the caller asks for it.

/// How to space mai yamok (ๆ).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum Yamok {
    /// Leave spacing as it is (default).
    #[default]
    Keep,
    /// Royal Institute style: one space before ๆ and one after it
    /// (`เด็ก ๆ ชอบ`). No space is added before line ends or closing
    /// punctuation such as `”` `)` `.` `!` `?`. A no-break space already in
    /// front of ๆ counts as its space and is kept.
    Spaced,
}

/// How far a pair of quotation marks may reach when working out which mark
/// opens and which one closes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum QuoteScope {
    /// Start counting again on every line (default). A line that forgets
    /// to close its quote does not spill into the next one.
    #[default]
    Line,
    /// Count across the whole text you pass in. Use it when one call holds
    /// one piece of dialogue that may span lines, such as one subtitle event.
    Text,
}

/// How to write an ellipsis.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum Ellipsis {
    /// Leave as it is (default).
    #[default]
    Keep,
    /// Turn a run of three or more full stops (`...` `....`) into one
    /// ellipsis character `…`. A run of `……` typed on purpose is kept.
    Char,
    /// Turn every `…` into three full stops `...`.
    Dots,
}

/// How to write quotation marks.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum Quotes {
    /// Leave as they are (default).
    #[default]
    Keep,
    /// Curly quotes `“ ”` and `‘ ’`. Straight quotes become curly, and curly
    /// quotes that face the wrong way are turned around. Within each line
    /// (or the whole text, see [`QuoteScope`]) the first double quote opens,
    /// the next one closes, and so on, which
    /// also works for Thai dialogue written without spaces
    /// (`เขาว่า“ไป”แล้วเดิน`). An apostrophe between two letters (`don't`)
    /// becomes `’` and does not count as a quote. A mark right after a number
    /// while no quote is open (`24"`, `5'10"`) is a foot or inch mark and is
    /// left alone.
    Curly,
    /// Straight quotes `"` and `'` everywhere.
    Straight,
}

/// Which digits to use.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum Digits {
    /// Leave as they are (default).
    #[default]
    Keep,
    /// Thai digits ๐ to ๙ become 0 to 9.
    Arabic,
    /// 0 to 9 become Thai digits ๐ to ๙.
    Thai,
}
