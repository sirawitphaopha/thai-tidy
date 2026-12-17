export type Lang = "th" | "en";
export type TabId = "playground" | "usage" | "changelog";
export type PresetKey = "novel" | "subtitle" | "new" | "encoding";

export type BoolOptionKey =
  | "fix_pdf_codes"
  | "remove_invisible"
  | "drop_orphan_marks"
  | "unify_spaces"
  | "collapse_spaces"
  | "trim_trailing_spaces"
  | "paiyan_spacing"
  | "tight_quotes"
  | "quote_scope"
  | "spaced_dots"
  | "space_before_am_pm"
  | "allow_placeholder_base"
  | "collapse_repeated_leading_vowels";

export type ChoiceOptionKey = "yamok" | "ellipsis" | "quotes" | "digits";

export interface WebOptions {
  fix_pdf_codes: boolean;
  remove_invisible: boolean;
  drop_orphan_marks: boolean;
  unify_spaces: boolean;
  collapse_spaces: boolean;
  trim_trailing_spaces: boolean;
  paiyan_spacing: boolean;
  tight_quotes: boolean;
  quote_scope: boolean; // false = Line, true = Text
  spaced_dots: boolean;
  space_before_am_pm: boolean;
  allow_placeholder_base: boolean;
  collapse_repeated_leading_vowels: boolean;
  yamok: number; // 0 keep, 1 spaced
  ellipsis: number; // 0 keep, 1 char, 2 dots
  quotes: number; // 0 keep, 1 curly, 2 straight
  digits: number; // 0 keep, 1 arabic, 2 thai
}

export interface ChangeItem {
  /** Start index in Unicode code points */
  c: number;
  /** Length in Unicode code points */
  n: number;
  /** Proposed replacement */
  r: string;
  /** 0 = Sure, 1 = Check, 2 = Unfixed */
  l: 0 | 1 | 2;
  /** FixKind names */
  k: string[];
}

export interface CheckResult {
  text: string;
  cps: string[];
  lineOf: number[];
  colOf: number[];
  fixed: string;
  changes: ChangeItem[];
  tookMs: number;
}
