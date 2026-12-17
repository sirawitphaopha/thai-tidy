//! The settings: which style choices are on, with three ready-made sets.

use crate::style::{Digits, Ellipsis, QuoteScope, Quotes, Yamok};

/// Settings for [`normalize_with`](crate::normalize_with) and [`normalize_report`](crate::normalize_report).
///
/// The encoding fixes are always on. [`Options::new`] also spaces mai yamok
/// the Royal Institute way; every other style choice starts off. Turn them
/// on with the builder methods, start from [`Options::novel`], or use
/// [`Options::encoding_only`] for no style changes at all.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(default))]
#[non_exhaustive]
pub struct Options {
    /// Turn old PDF font codes (Windows fonts U+F700 to U+F71A, Mac fonts
    /// U+F884 to U+F89E) back into Thai letters and
    /// marks. Codes next to each other form a group, converted only when it
    /// touches Thai text or holds a tail-less consonant (ฐ ญ) plus another
    /// code, because icon fonts use the same range. On in every preset.
    pub fix_pdf_codes: bool,
    /// Remove zero width spaces, zero width non-joiners, zero width joiners,
    /// word joiners, byte order marks and soft hyphens. A zero width joiner
    /// between two emoji is kept, because it is part of the emoji (👨‍👩‍👧).
    /// Off by default because some programs insert zero width spaces on
    /// purpose to mark word breaks for line wrapping.
    pub remove_invisible: bool,
    /// Remove vowels and tone marks that have no consonant in front of them
    /// (at the start of a line, after a space, after a digit or a leading
    /// vowel). Screens usually draw nothing for them, so they go unnoticed,
    /// but they show up as a stray mark or a dotted circle when the text is
    /// printed or opened in another program. Each removal is reported as
    /// [`FixKind::OrphanMarkRemoved`](crate::FixKind::OrphanMarkRemoved),
    /// level [`Level::Check`](crate::Level::Check), because the mark may
    /// have belonged to a letter that was lost. Off in every preset; when
    /// off, such marks are kept and reported as
    /// [`FixKind::OrphanMark`](crate::FixKind::OrphanMark).
    pub drop_orphan_marks: bool,
    /// Turn no-break spaces and other look-alike spaces into a plain space.
    pub unify_spaces: bool,
    /// Turn two or more plain spaces in a row into one. Line breaks and tabs
    /// are not touched.
    pub collapse_spaces: bool,
    /// Spacing around mai yamok (ๆ).
    pub yamok: Yamok,
    /// How to write an ellipsis.
    pub ellipsis: Ellipsis,
    /// Read full stops with spaces between them (`. . .`, at least three)
    /// as an ellipsis, as left by scanned books and typewriter habits, and
    /// write it in the chosen [`Ellipsis`] style: `…` with
    /// [`Ellipsis::Char`], otherwise `...`. Only full stops and spaces may
    /// stand in the run, so `1. 2. 3.` and `A. B. C.` are left alone. With
    /// [`Options::collapse_spaces`] the gaps may hold several spaces, with
    /// [`Options::unify_spaces`] look-alike spaces. Off in every preset.
    pub spaced_dots: bool,
    /// How to write quotation marks.
    pub quotes: Quotes,
    /// Remove spaces just after an opening quote and just before a closing
    /// quote: `“ ไปกัน ”` becomes `“ไปกัน”`. Quotes are paired the same way
    /// as [`Quotes::Curly`].
    pub tight_quotes: bool,
    /// How far a pair of quotation marks may reach: one line (default) or
    /// the whole text passed in.
    pub quote_scope: QuoteScope,
    /// Which digits to use. Digits that are part of an English word or code
    /// (`x265`, `1080p`, `COVID-19`) are never converted, nor is a time
    /// followed by AM or PM (`10:30 PM`, `10:30PM`).
    pub digits: Digits,
    /// Put a space between a time and AM or PM, as English style guides
    /// write it: `10:30PM` becomes `10:30 PM`, `9am` becomes `9 am`, and
    /// `a.m.` `p.m.` work the same. The letters are left as typed. Only a
    /// real clock time counts (hour 0 to 23, then optional minutes and
    /// seconds 00 to 59 after `:` or `.`), so codes such as `x265pm` and
    /// numbers such as `1000pm` are left alone. On in every preset except
    /// [`Options::encoding_only`].
    pub space_before_am_pm: bool,
    /// Remove spaces, tabs and look-alike spaces right before a line break or
    /// at the very end of the text. On in [`Options::subtitle`], off in the
    /// other presets.
    pub trim_trailing_spaces: bool,
    /// Space paiyanyai (`ฯลฯ`) and paiyannoi (`ฯ`) the Royal Institute way:
    /// `ขนมฯลฯมากมาย` becomes `ขนม ฯลฯ มากมาย`, and `กรุงเทพ ฯ เป็นเมือง`
    /// becomes `กรุงเทพฯ เป็นเมือง`. `ฯพณฯ` is never touched. Off in every
    /// preset.
    pub paiyan_spacing: bool,
    /// Treat grammatical placeholder characters (`-`, en-dash `–`, dotted circle
    /// `◌`, and the HTML entity `&nbsp;`) right before a Thai vowel or tone
    /// mark as a valid base instead of flagging `FixKind::OrphanMark` (or
    /// removing the mark when `drop_orphan_marks` is on). Useful for Thai
    /// dictionaries, grammar notes, and Wikipedia tables (`เ–ีย`, `(-่)`,
    /// `&nbsp;ั`). Off in every preset.
    pub allow_placeholder_base: bool,
    /// Collapse two or more identical leading vowels in a row (`แแ` → `แ`,
    /// `โโ` → `โ`, `ไไ` → `ไ`, `ใใ` → `ใ`) down to one, reported as
    /// [`FixKind::RepeatedLeadingVowelCollapsed`](crate::FixKind::RepeatedLeadingVowelCollapsed)
    /// (`Level::Check`). Mixed leading vowels (`เแ`) are not guessed, and `เเ`
    /// is always repaired to `แ`. On in `new()`, `novel()`, and `subtitle()`;
    /// off in `encoding_only()`.
    pub collapse_repeated_leading_vowels: bool,
}

impl Options {
    /// The default: encoding fixes, plus mai yamok spaced the Royal
    /// Institute way and a space between a time and AM or PM. Every other
    /// style choice is off.
    #[must_use]
    pub const fn new() -> Self {
        Self::encoding_only()
            .yamok(Yamok::Spaced)
            .space_before_am_pm(true)
            .collapse_repeated_leading_vowels(true)
    }

    /// Encoding fixes only (old PDF codes included). Every style choice is
    /// off, mai yamok included.
    #[must_use]
    pub const fn encoding_only() -> Self {
        Options {
            fix_pdf_codes: true,
            remove_invisible: false,
            drop_orphan_marks: false,
            unify_spaces: false,
            collapse_spaces: false,
            yamok: Yamok::Keep,
            ellipsis: Ellipsis::Keep,
            spaced_dots: false,
            quotes: Quotes::Keep,
            tight_quotes: false,
            quote_scope: QuoteScope::Line,
            digits: Digits::Keep,
            space_before_am_pm: false,
            trim_trailing_spaces: false,
            paiyan_spacing: false,
            allow_placeholder_base: false,
            collapse_repeated_leading_vowels: false,
        }
    }

    /// A set for Thai fiction manuscripts: invisible characters removed,
    /// spaces made plain and single, ๆ spaced the Royal Institute way,
    /// `...` written as `…`, curly quotes facing the right way, no spaces
    /// just inside quotes, and a space between a time and AM or PM. Digits
    /// are left alone. Change any of these with the builder methods.
    #[must_use]
    pub const fn novel() -> Self {
        Options {
            fix_pdf_codes: true,
            remove_invisible: true,
            drop_orphan_marks: false,
            unify_spaces: true,
            collapse_spaces: true,
            yamok: Yamok::Spaced,
            ellipsis: Ellipsis::Char,
            spaced_dots: false,
            quotes: Quotes::Curly,
            tight_quotes: true,
            quote_scope: QuoteScope::Line,
            digits: Digits::Keep,
            space_before_am_pm: true,
            trim_trailing_spaces: false,
            paiyan_spacing: false,
            allow_placeholder_base: false,
            collapse_repeated_leading_vowels: true,
        }
    }

    /// A set for subtitles, one line at a time: invisible characters
    /// removed, spaces made plain and single, ๆ spaced the Royal Institute
    /// way, and a space between a time and AM or PM. Ellipses, quotes and
    /// digits are off, left to the
    /// team's own style; turn them on with the builder methods like in any
    /// other set. Quotes pair within one line.
    ///
    /// The crate knows no subtitle format: the program that reads the file
    /// passes each line's visible text (tags hidden, see
    /// [`normalize_pieces`](crate::normalize_pieces)).
    ///
    /// ```
    /// use thai_tidy::{normalize_with, Ellipsis, Options};
    /// let line = "เเม่บอกว่า\u{200B}เด็กๆ\u{00A0}ไปนอน...  \"เดี๋ยวนี้\"";
    /// assert_eq!(
    ///     normalize_with(line, Options::subtitle()),
    ///     "แม่บอกว่าเด็ก ๆ ไปนอน... \"เดี๋ยวนี้\""
    /// );
    /// // Every option works here too, for example a one-character ellipsis:
    /// let mine = Options::subtitle().ellipsis(Ellipsis::Char);
    /// assert_eq!(normalize_with("ไปนอน...", mine), "ไปนอน…");
    /// ```
    #[must_use]
    pub const fn subtitle() -> Self {
        Self::encoding_only()
            .remove_invisible(true)
            .unify_spaces(true)
            .collapse_spaces(true)
            .yamok(Yamok::Spaced)
            .space_before_am_pm(true)
            .trim_trailing_spaces(true)
            .collapse_repeated_leading_vowels(true)
    }

    /// Turn old PDF font codes back into Thai, or not.
    #[must_use]
    pub const fn fix_pdf_codes(mut self, on: bool) -> Self {
        self.fix_pdf_codes = on;
        self
    }

    /// Remove invisible characters, or not.
    #[must_use]
    pub const fn remove_invisible(mut self, on: bool) -> Self {
        self.remove_invisible = on;
        self
    }

    /// Remove vowels and tone marks with no consonant in front, or not.
    #[must_use]
    pub const fn drop_orphan_marks(mut self, on: bool) -> Self {
        self.drop_orphan_marks = on;
        self
    }

    /// Make look-alike spaces plain, or not.
    #[must_use]
    pub const fn unify_spaces(mut self, on: bool) -> Self {
        self.unify_spaces = on;
        self
    }

    /// Collapse repeated spaces, or not.
    #[must_use]
    pub const fn collapse_spaces(mut self, on: bool) -> Self {
        self.collapse_spaces = on;
        self
    }

    /// Choose how to space mai yamok (ๆ).
    #[must_use]
    pub const fn yamok(mut self, style: Yamok) -> Self {
        self.yamok = style;
        self
    }

    /// Choose how to write an ellipsis.
    #[must_use]
    pub const fn ellipsis(mut self, style: Ellipsis) -> Self {
        self.ellipsis = style;
        self
    }

    /// Read `. . .` as an ellipsis, or not.
    #[must_use]
    pub const fn spaced_dots(mut self, on: bool) -> Self {
        self.spaced_dots = on;
        self
    }

    /// Choose how to write quotation marks.
    #[must_use]
    pub const fn quotes(mut self, style: Quotes) -> Self {
        self.quotes = style;
        self
    }

    /// Remove spaces just inside quotation marks, or not.
    #[must_use]
    pub const fn tight_quotes(mut self, on: bool) -> Self {
        self.tight_quotes = on;
        self
    }

    /// Choose how far a pair of quotation marks may reach.
    #[must_use]
    pub const fn quote_scope(mut self, scope: QuoteScope) -> Self {
        self.quote_scope = scope;
        self
    }

    /// Choose which digits to use.
    #[must_use]
    pub const fn digits(mut self, style: Digits) -> Self {
        self.digits = style;
        self
    }

    /// Put a space between a time and AM or PM, or not.
    #[must_use]
    pub const fn space_before_am_pm(mut self, on: bool) -> Self {
        self.space_before_am_pm = on;
        self
    }

    /// Remove spaces, tabs and look-alike spaces at line ends and the end of
    /// the text, or not.
    #[must_use]
    pub const fn trim_trailing_spaces(mut self, on: bool) -> Self {
        self.trim_trailing_spaces = on;
        self
    }

    /// Space paiyanyai (`ฯลฯ`) and paiyannoi (`ฯ`) the Royal Institute way,
    /// or not.
    #[must_use]
    pub const fn paiyan_spacing(mut self, on: bool) -> Self {
        self.paiyan_spacing = on;
        self
    }

    /// Treat `-`, `–`, `◌`, and `&nbsp;` before a Thai mark as a valid
    /// placeholder base instead of an orphan mark, or not.
    #[must_use]
    pub const fn allow_placeholder_base(mut self, on: bool) -> Self {
        self.allow_placeholder_base = on;
        self
    }

    /// Collapse repeated identical leading vowels (`แแ`, `โโ`, `ไไ`, `ใใ`)
    /// down to one, or leave them as `Unfixed` warnings.
    #[must_use]
    pub const fn collapse_repeated_leading_vowels(mut self, on: bool) -> Self {
        self.collapse_repeated_leading_vowels = on;
        self
    }
}

impl Default for Options {
    /// Same as [`Options::new`].
    fn default() -> Self {
        Self::new()
    }
}
