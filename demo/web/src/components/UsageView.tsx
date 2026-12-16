import { useState } from "react";
import { Check, Copy, Terminal, Code2, Package, Sparkles } from "lucide-react";
import type { Dict } from "../i18n";
import type { BoolOptionKey, PresetKey, WebOptions } from "../types";
import { BITS, CRATE_VERSION } from "../wasm";

interface UsageViewProps {
  t: Dict;
  preset: PresetKey;
  opts: WebOptions;
  presets: Record<PresetKey, WebOptions>;
}

const PRESET_RUST: Record<PresetKey, string> = {
  novel: "Options::novel()",
  subtitle: "Options::subtitle()",
  new: "Options::new()",
  encoding: "Options::encoding_only()",
};

const PRESET_JS: Record<PresetKey, string> = {
  novel: "novel",
  subtitle: "subtitle",
  new: "new",
  encoding: "encodingOnly",
};

const YAMOK_RUST = ["Yamok::Keep", "Yamok::Spaced"];
const ELLIPSIS_RUST = ["Ellipsis::Keep", "Ellipsis::Char", "Ellipsis::Dots"];
const QUOTES_RUST = ["Quotes::Keep", "Quotes::Curly", "Quotes::Straight"];
const DIGITS_RUST = ["Digits::Keep", "Digits::Arabic", "Digits::Thai"];

const YAMOK_JS = ['"keep"', '"spaced"'];
const ELLIPSIS_JS = ['"keep"', '"char"', '"dots"'];
const QUOTES_JS = ['"keep"', '"curly"', '"straight"'];
const DIGITS_JS = ['"keep"', '"arabic"', '"thai"'];

const toCamel = (s: string) => s.replace(/_([a-z])/g, (_, c: string) => c.toUpperCase());

function buildRustSnippet(preset: PresetKey, opts: WebOptions, base: WebOptions): string {
  const calls: string[] = [];
  const imports = new Set<string>(["normalize_with", "Options"]);

  for (const k of BITS) {
    if (opts[k] !== base[k]) {
      if (k === "quote_scope") {
        imports.add("QuoteScope");
        calls.push(`.quote_scope(${opts[k] ? "QuoteScope::Text" : "QuoteScope::Line"})`);
      } else {
        calls.push(`.${k}(${opts[k]})`);
      }
    }
  }
  if (opts.yamok !== base.yamok) {
    imports.add("Yamok");
    calls.push(`.yamok(${YAMOK_RUST[opts.yamok] ?? "Yamok::Keep"})`);
  }
  if (opts.ellipsis !== base.ellipsis) {
    imports.add("Ellipsis");
    calls.push(`.ellipsis(${ELLIPSIS_RUST[opts.ellipsis] ?? "Ellipsis::Keep"})`);
  }
  if (opts.quotes !== base.quotes) {
    imports.add("Quotes");
    calls.push(`.quotes(${QUOTES_RUST[opts.quotes] ?? "Quotes::Keep"})`);
  }
  if (opts.digits !== base.digits) {
    imports.add("Digits");
    calls.push(`.digits(${DIGITS_RUST[opts.digits] ?? "Digits::Keep"})`);
  }

  const optsExpr =
    calls.length === 0
      ? PRESET_RUST[preset]
      : `${PRESET_RUST[preset]}\n        ${calls.join("\n        ")}`;

  return `use thai_tidy::{${Array.from(imports).join(", ")}};

fn main() {
    let opts = ${optsExpr};
    let fixed = normalize_with("เเม่บอกว่าเด็กๆ ไปนอน...", opts);
    println!("{fixed}");
}`;
}

function buildJsSnippet(preset: PresetKey, opts: WebOptions, base: WebOptions): string {
  const fields: string[] = [`preset: "${PRESET_JS[preset]}"`];
  for (const k of BITS as BoolOptionKey[]) {
    if (opts[k] !== base[k]) {
      if (k === "quote_scope") {
        fields.push(`quoteScope: "${opts[k] ? "text" : "line"}"`);
      } else {
        fields.push(`${toCamel(k)}: ${opts[k]}`);
      }
    }
  }
  if (opts.yamok !== base.yamok) fields.push(`yamok: ${YAMOK_JS[opts.yamok] ?? '"keep"'}`);
  if (opts.ellipsis !== base.ellipsis) {
    fields.push(`ellipsis: ${ELLIPSIS_JS[opts.ellipsis] ?? '"keep"'}`);
  }
  if (opts.quotes !== base.quotes) fields.push(`quotes: ${QUOTES_JS[opts.quotes] ?? '"keep"'}`);
  if (opts.digits !== base.digits) fields.push(`digits: ${DIGITS_JS[opts.digits] ?? '"keep"'}`);

  return `import { normalize, normalizeChanges } from "thai-tidy";

const options = {
  ${fields.join(",\n  ")},
};

const fixed = normalize("เเม่บอกว่าเด็กๆ ไปนอน...", options);
const { changes } = normalizeChanges("เเม่บอกว่าเด็กๆ ไปนอน...", options);
console.log(fixed, changes);`;
}

export function UsageView({ t, preset, opts, presets }: UsageViewProps) {
  const [copiedId, setCopiedId] = useState<string | null>(null);
  const base = presets[preset] ?? opts;
  const cargoCmd = `cargo add thai-tidy@${CRATE_VERSION}`;
  const rustCode = buildRustSnippet(preset, opts, base);
  const jsCode = buildJsSnippet(preset, opts, base);

  const copy = async (id: string, value: string) => {
    try {
      await navigator.clipboard.writeText(value);
      setCopiedId(id);
      setTimeout(() => setCopiedId((prev) => (prev === id ? null : prev)), 1800);
    } catch {
      // ignore clipboard errors
    }
  };

  return (
    <main className="mx-auto max-w-4xl px-4 py-8 sm:px-6">
      <div className="mb-6 flex flex-col gap-2 sm:flex-row sm:items-end sm:justify-between">
        <div>
          <h1 className="text-2xl font-bold tracking-tight text-slate-900">{t.usage.title}</h1>
          <p className="mt-1 text-sm text-slate-600">{t.usage.subtitle}</p>
        </div>
        <span className="inline-flex w-fit items-center gap-1.5 rounded-full bg-teal-50 px-3 py-1 text-xs font-semibold text-teal-800 ring-1 ring-inset ring-teal-600/20">
          <Sparkles className="h-3.5 w-3.5 text-teal-600" />
          {t.usage.liveNote}
        </span>
      </div>

      <div className="space-y-5">
        {/* Cargo install */}
        <section className="overflow-hidden rounded-2xl border border-slate-200 bg-white shadow-sm">
          <div className="flex items-center justify-between border-b border-slate-100 bg-slate-50/70 px-4 py-3">
            <div className="flex items-center gap-2 text-sm font-semibold text-slate-800">
              <Terminal className="h-4 w-4 text-teal-600" />
              <span>{t.usage.rustInstall}</span>
            </div>
            <button
              type="button"
              onClick={() => copy("cargo", cargoCmd)}
              className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-2.5 py-1 text-xs font-medium text-slate-700 transition hover:border-teal-300 hover:bg-teal-50 hover:text-teal-800"
            >
              {copiedId === "cargo" ? (
                <Check className="h-3.5 w-3.5 text-emerald-600" />
              ) : (
                <Copy className="h-3.5 w-3.5" />
              )}
              <span>{copiedId === "cargo" ? t.copied : t.usage.copyCode}</span>
            </button>
          </div>
          <pre className="overflow-x-auto bg-slate-950 px-4 py-3.5 font-mono text-sm text-teal-300">
            <code>{cargoCmd}</code>
          </pre>
        </section>

        {/* Rust snippet */}
        <section className="overflow-hidden rounded-2xl border border-slate-200 bg-white shadow-sm">
          <div className="flex items-center justify-between border-b border-slate-100 bg-slate-50/70 px-4 py-3">
            <div className="flex items-center gap-2 text-sm font-semibold text-slate-800">
              <Code2 className="h-4 w-4 text-teal-600" />
              <span>{t.usage.rustCode}</span>
            </div>
            <button
              type="button"
              onClick={() => copy("rust", rustCode)}
              className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-2.5 py-1 text-xs font-medium text-slate-700 transition hover:border-teal-300 hover:bg-teal-50 hover:text-teal-800"
            >
              {copiedId === "rust" ? (
                <Check className="h-3.5 w-3.5 text-emerald-600" />
              ) : (
                <Copy className="h-3.5 w-3.5" />
              )}
              <span>{copiedId === "rust" ? t.copied : t.usage.copyCode}</span>
            </button>
          </div>
          <pre className="overflow-x-auto bg-slate-950 p-4 font-mono text-xs leading-relaxed text-slate-100 sm:text-sm">
            <code>{rustCode}</code>
          </pre>
        </section>

        {/* JS / TS snippet */}
        <section className="overflow-hidden rounded-2xl border border-slate-200 bg-white shadow-sm">
          <div className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-100 bg-slate-50/70 px-4 py-3">
            <div className="flex items-center gap-2 text-sm font-semibold text-slate-800">
              <Package className="h-4 w-4 text-sky-600" />
              <span>{t.usage.npmTitle}</span>
              <span className="rounded-md bg-sky-50 px-2 py-0.5 font-mono text-[11px] font-medium text-sky-700 ring-1 ring-inset ring-sky-600/20">
                {t.usage.npmBadge}
              </span>
            </div>
            <button
              type="button"
              onClick={() => copy("js", jsCode)}
              className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-2.5 py-1 text-xs font-medium text-slate-700 transition hover:border-teal-300 hover:bg-teal-50 hover:text-teal-800"
            >
              {copiedId === "js" ? (
                <Check className="h-3.5 w-3.5 text-emerald-600" />
              ) : (
                <Copy className="h-3.5 w-3.5" />
              )}
              <span>{copiedId === "js" ? t.copied : t.usage.copyCode}</span>
            </button>
          </div>
          <p className="border-b border-slate-100 px-4 py-2.5 text-xs text-slate-600">
            {t.usage.npmNote}
          </p>
          <pre className="overflow-x-auto bg-slate-950 p-4 font-mono text-xs leading-relaxed text-slate-100 sm:text-sm">
            <code>{jsCode}</code>
          </pre>
        </section>
      </div>
    </main>
  );
}
