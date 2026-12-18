export type Preset = "new" | "novel" | "subtitle" | "encodingOnly";
export type Yamok = "keep" | "spaced";
export type Ellipsis = "keep" | "char" | "dots";
export type Quotes = "keep" | "curly" | "straight";
export type QuoteScope = "line" | "text";
export type Digits = "keep" | "arabic" | "thai";
export type Level = "sure" | "check" | "unfixed";

export type FixKind =
  | "DoubleSaraE"
  | "Reordered"
  | "DuplicateMark"
  | "ConflictingMarks"
  | "TagMoved"
  | "OrphanMark"
  | "OrphanMarkRemoved"
  | "RepeatedLeadingVowel"
  | "RepeatedLeadingVowelCollapsed"
  | "MixedLeadingVowels"
  | "ImpossibleMarks"
  | "SaraAmComposed"
  | "SaraAaForLakkhangyao"
  | "InvisibleRemoved"
  | "Space"
  | "TrailingSpace"
  | "YamokSpacing"
  | "PaiyanSpacing"
  | "Ellipsis"
  | "Quote"
  | "QuoteSpacing"
  | "Digit"
  | "AmPmSpace"
  | "PdfCode";

export interface Options {
  preset?: Preset;
  fixPdfCodes?: boolean;
  removeInvisible?: boolean;
  dropOrphanMarks?: boolean;
  unifySpaces?: boolean;
  collapseSpaces?: boolean;
  yamok?: Yamok;
  ellipsis?: Ellipsis;
  spacedDots?: boolean;
  quotes?: Quotes;
  tightQuotes?: boolean;
  quoteScope?: QuoteScope;
  digits?: Digits;
  spaceBeforeAmPm?: boolean;
  trimTrailingSpaces?: boolean;
  paiyanSpacing?: boolean;
  allowPlaceholderBase?: boolean;
  collapseRepeatedLeadingVowels?: boolean;
}

export interface SearchOptions {
  repairs?: Options;
  sameQuotes?: boolean;
  sameDigits?: boolean;
  ignoreCase?: boolean;
  ignoreYamokSpaces?: boolean;
  ignorePaiyanSpaces?: boolean;
  ignoreAmPmSpaces?: boolean;
  ignoreTonemarks?: boolean;
}

/** A single repair. `index`, `length`, and `pieceIndex` are UTF-16 code units (for String.prototype.slice); `byte*` are UTF-8 byte offsets. */
export interface Fix {
  kind: FixKind;
  level: Level;
  index: number;
  length: number;
  byteIndex: number;
  byteLen: number;
  piece: number;
  pieceIndex: number;
  pieceByteIndex: number;
}

/** A proposed change covering one stretch of the input. `index`, `length`, and `pieceIndex` are UTF-16 code units; `byte*` are UTF-8 byte offsets. */
export interface Change {
  index: number;
  length: number;
  byteIndex: number;
  byteLen: number;
  piece: number;
  pieceIndex: number;
  pieceByteIndex: number;
  level: Level;
  replacement: string;
  fixes: Fix[];
}

export interface ReportResult {
  fixed: string;
  fixes: Fix[];
}

export interface ChangesResult {
  fixed: string;
  changes: Change[];
}

export interface PiecesResult {
  pieces: string[];
  fixes: Fix[];
}

export interface PiecesChangesResult {
  pieces: string[];
  changes: Change[];
}

/** A match range in `haystack`. `start` and `end` are UTF-16 code units (for String.prototype.slice); `byteStart` and `byteEnd` are UTF-8 byte offsets. */
export interface MatchRange {
  start: number;
  end: number;
  byteStart: number;
  byteEnd: number;
}

export function normalize(text: string, options?: Options): string;
export function normalizeReport(text: string, options?: Options): ReportResult;
export function normalizeChanges(text: string, options?: Options): ChangesResult;
export function normalizePieces(pieces: string[], options?: Options): PiecesResult;
export function normalizePiecesChanges(pieces: string[], options?: Options): PiecesChangesResult;
export function searchKey(text: string): string;
export function searchKeyWith(text: string, searchOptions?: SearchOptions): string;
export function findAll(haystack: string, needle: string): MatchRange[];
export function findAllWith(
  haystack: string,
  needle: string,
  searchOptions?: SearchOptions,
): MatchRange[];
export function applyChange(text: string, change: Change): string;
export function applyChangeToPieces(pieces: readonly string[], change: Change): string[];
