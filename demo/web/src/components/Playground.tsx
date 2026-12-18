import { useEffect, useMemo, useRef, useState } from "react";
import {
  ScanSearch,
  CheckCheck,
  Undo2,
  ClipboardPaste,
  BookOpen,
  FolderOpen,
  Copy,
  Download,
  Trash2,
  Search,
  X,
  ChevronUp,
  ChevronDown,
  Lock,
  Check,
  Eye,
  Code,
  ArrowDown,
  CheckCircle2,
  AlertTriangle,
  OctagonAlert,
  Sparkles,
  Zap,
} from "lucide-react";
import type { Dict } from "../i18n";
import type {
  BoolOptionKey,
  ChangeItem,
  CheckResult,
  ChoiceOptionKey,
  PresetKey,
  WebOptions,
} from "../types";
import { formatCodePoints } from "../wasm";
import { SettingsPanel } from "./SettingsPanel";

interface PlaygroundProps {
  t: Dict;
  ready: boolean;
  loadError: string | null;
  text: string;
  result: CheckResult | null;
  preset: PresetKey;
  opts: WebOptions;
  baseOpts: WebOptions;
  canUndo: boolean;
  needle: string;
  ignoreTones: boolean;
  hits: [number, number][];
  hitCur: number;
  onTextChange: (next: string) => void;
  onCheck: () => void;
  onFixAll: () => void;
  onFixOne: (idx: number) => void;
  onUndo: () => void;
  onSample: () => void;
  onStressSample: () => void;
  onOpenFile: (file: File) => void;
  onPaste: () => void;
  onCopy: () => void;
  onSave: () => void;
  onClear: () => void;
  onSelectPreset: (p: PresetKey) => void;
  onToggleBool: (k: BoolOptionKey) => void;
  onChangeChoice: (k: ChoiceOptionKey, val: number) => void;
  onNeedleChange: (val: string) => void;
  onToggleIgnoreTones: () => void;
  onStepHit: (step: number) => void;
}

const ZOOM_CLASSES = ["text-sm leading-6", "text-[15px] leading-7", "text-lg leading-8"];
const RESULT_ZOOM_CLASSES = ["text-xs leading-5", "text-sm leading-6", "text-base leading-7"];
const RESULT_META_ZOOM_CLASSES = ["text-[11px]", "text-xs", "text-sm"];

function visibleSpace(s: string): string {
  return s.replaceAll(" ", "␣").replaceAll("\t", "⇥").replaceAll("\n", "⏎");
}

export function Playground(props: PlaygroundProps) {
  const {
    t,
    ready,
    loadError,
    text,
    result,
    preset,
    opts,
    baseOpts,
    canUndo,
    needle,
    ignoreTones,
    hits,
    hitCur,
  } = props;

  const [settingsOpen, setSettingsOpen] = useState(false);
  const [filter, setFilter] = useState<-1 | 0 | 1 | 2>(-1);
  const [current, setCurrent] = useState(-1);
  const [showCp, setShowCp] = useState(false);
  const [zoom, setZoom] = useState(1);
  const [shown, setShown] = useState(300);
  const [scanTick, setScanTick] = useState(0);
  const [scanning, setScanning] = useState(false);

  const taRef = useRef<HTMLTextAreaElement>(null);
  const backdropRef = useRef<HTMLDivElement>(null);
  const fileRef = useRef<HTMLInputElement>(null);
  const scanTimerRef = useRef<number | null>(null);

  useEffect(() => {
    return () => {
      if (scanTimerRef.current) window.clearTimeout(scanTimerRef.current);
    };
  }, []);

  const triggerCheck = () => {
    setScanTick((n) => n + 1);
    setScanning(true);
    if (scanTimerRef.current) window.clearTimeout(scanTimerRef.current);
    scanTimerRef.current = window.setTimeout(() => setScanning(false), 400);
    props.onCheck();
  };

  const fresh = result !== null && result.text === text;
  const changes = useMemo(() => (fresh && result ? result.changes : []), [fresh, result]);
  const counts = useMemo(() => {
    const c = [0, 0, 0];
    for (const item of changes) c[item.l]++;
    return c;
  }, [changes]);
  const fixableCount = counts[0] + counts[1];

  const filtered = useMemo(
    () =>
      changes
        .map((c, idx) => ({ c, idx }))
        .filter(({ c }) => filter === -1 || c.l === filter),
    [changes, filter],
  );

  const charCount = useMemo(() => Array.from(text).length, [text]);
  const lineCount = text === "" ? 0 : text.split("\n").length;

  const syncScroll = () => {
    if (taRef.current && backdropRef.current) {
      backdropRef.current.scrollTop = taRef.current.scrollTop;
      backdropRef.current.scrollLeft = taRef.current.scrollLeft;
    }
  };

  const focusRange = (startCp: number, lenCp: number) => {
    const ta = taRef.current;
    if (!ta) return;
    const cps = fresh && result ? result.cps : Array.from(text);
    let u16Start = 0;
    for (let i = 0; i < Math.min(startCp, cps.length); i++) u16Start += cps[i].length;
    let u16Len = 0;
    for (let i = startCp; i < Math.min(startCp + lenCp, cps.length); i++) {
      u16Len += cps[i].length;
    }
    ta.focus();
    ta.setSelectionRange(u16Start, u16Start + u16Len);
  };

  const jumpToChange = (idx: number) => {
    const c = changes[idx];
    if (!c) return;
    setCurrent(idx);
    focusRange(c.c, c.n);
  };

  const nextChange = () => {
    if (!filtered.length) return;
    const pos = filtered.findIndex((x) => x.idx === current);
    const nextItem = filtered[(pos + 1) % filtered.length];
    jumpToChange(nextItem.idx);
  };

  const backdropNodes = useMemo(() => {
    if (!fresh && hits.length === 0) return null;
    const cps = fresh && result ? result.cps : Array.from(text);
    const n = cps.length;
    const chAt = new Int32Array(n).fill(-1);
    const hitAt = new Int32Array(n).fill(-1);
    if (fresh) {
      changes.forEach((c, i) => {
        const end = Math.min(n, c.c + c.n);
        for (let k = c.c; k < end; k++) chAt[k] = i;
      });
    }
    hits.forEach(([s, len], h) => {
      const end = Math.min(n, s + len);
      for (let k = s; k < end; k++) hitAt[k] = h;
    });

    const parts: React.ReactNode[] = [];
    let k = 0;
    while (k < n) {
      const a = chAt[k];
      const h = hitAt[k];
      let e = k + 1;
      while (e < n && chAt[e] === a && hitAt[e] === h) e++;
      const seg = cps.slice(k, e).join("");
      if (a < 0 && h < 0) {
        parts.push(seg);
      } else {
        const cls: string[] = [];
        if (a >= 0) {
          const lv = changes[a].l;
          cls.push(lv === 0 ? "hl-sure" : lv === 1 ? "hl-check" : "hl-unfixed");
          if (a === current) cls.push("hl-active");
        }
        if (h >= 0) {
          cls.push(h === hitCur ? "hl-hit-active" : "hl-hit");
        }
        parts.push(
          <mark key={k} className={`${cls.join(" ")} text-transparent`}>
            {seg}
          </mark>,
        );
      }
      k = e;
    }
    return parts;
  }, [fresh, result, text, changes, hits, hitCur, current]);

  const levelBadge = (c: ChangeItem) => {
    if (c.l === 0) {
      return (
        <span className="inline-flex items-center gap-1 rounded-full bg-emerald-50 px-2 py-0.5 text-[11px] font-semibold text-emerald-700 ring-1 ring-inset ring-emerald-600/20">
          <CheckCircle2 className="h-3 w-3" />
          {t.lv[0]}
        </span>
      );
    }
    if (c.l === 1) {
      return (
        <span className="inline-flex items-center gap-1 rounded-full bg-amber-50 px-2 py-0.5 text-[11px] font-semibold text-amber-800 ring-1 ring-inset ring-amber-600/20">
          <AlertTriangle className="h-3 w-3" />
          {t.lv[1]}
        </span>
      );
    }
    return (
      <span className="inline-flex items-center gap-1 rounded-full bg-rose-50 px-2 py-0.5 text-[11px] font-semibold text-rose-700 ring-1 ring-inset ring-rose-600/20">
        <OctagonAlert className="h-3 w-3" />
        {t.lv[2]}
      </span>
    );
  };

  return (
    <main className="mx-auto flex w-full max-w-[1600px] flex-1 flex-col gap-3 px-3 py-3 sm:px-5 lg:min-h-[calc(100vh-61px)]">
      {loadError && (
        <div className="rounded-xl border border-rose-200 bg-rose-50 px-4 py-2.5 text-sm font-medium text-rose-800">
          {t.loadFailed}: {loadError}
        </div>
      )}

      <div className="grid flex-1 grid-cols-1 gap-3 lg:min-h-0 lg:grid-cols-12 lg:items-start">
        {/* Left panel: editor + toolbar + settings */}
        <section
          className={`flex flex-col overflow-x-clip rounded-2xl border border-slate-200/90 bg-white shadow-sm lg:col-span-6 lg:min-h-0 ${
            settingsOpen
              ? "lg:h-auto lg:min-h-[calc(100vh-var(--nav-h,64px)-56px)]"
              : "lg:h-[calc(100vh-var(--nav-h,64px)-56px)]"
          }`}
        >
          {/* Pinned toolbar + search bar */}
          <div className="sticky top-[var(--nav-h,64px)] z-20 rounded-t-2xl bg-white">
          {/* Toolbar (always single row) */}
          <div className="flex items-center gap-1 overflow-x-auto rounded-t-2xl border-b border-slate-100 bg-slate-50/95 px-2.5 py-2 backdrop-blur-xs">
            <button
              type="button"
              disabled={!ready}
              onClick={triggerCheck}
              className={`inline-flex shrink-0 cursor-pointer items-center gap-1.5 rounded-lg bg-teal-600 px-3 py-1.5 text-xs font-semibold text-white shadow-[0_2px_0_0_#115e59] transition-all hover:bg-teal-500 active:translate-y-[1.5px] active:shadow-none disabled:cursor-not-allowed disabled:opacity-50 ${
                scanning ? "ring-2 ring-teal-300/80 ring-offset-1" : ""
              }`}
              title={t.run}
            >
              <ScanSearch className={`h-3.5 w-3.5 transition-transform ${scanning ? "scale-110" : ""}`} />
              <span>{t.run}</span>
            </button>

            <button
              type="button"
              disabled={!fresh || fixableCount === 0}
              onClick={props.onFixAll}
              className="inline-flex shrink-0 items-center gap-1.5 rounded-lg bg-sky-600 px-2.5 py-1.5 text-xs font-semibold text-white shadow-xs transition hover:bg-sky-700 disabled:bg-slate-200 disabled:text-slate-400"
              title={t.fixAll}
            >
              <CheckCheck className="h-3.5 w-3.5" />
              <span className="hidden sm:inline">{t.fixAll}</span>
            </button>

            <button
              type="button"
              disabled={!canUndo}
              onClick={props.onUndo}
              className="inline-flex shrink-0 items-center gap-1 rounded-lg border border-slate-200 bg-white px-2 py-1.5 text-xs font-medium text-slate-700 transition hover:bg-slate-100 disabled:opacity-40"
              title={t.undo}
            >
              <Undo2 className="h-3.5 w-3.5" />
              <span className="hidden xl:inline">{t.undo}</span>
            </button>

            <div className="mx-0.5 h-5 w-px shrink-0 bg-slate-200" />

            <button
              type="button"
              onClick={props.onSample}
              className="inline-flex h-8 shrink-0 items-center gap-1 rounded-lg border border-slate-200 bg-white px-2.5 text-xs font-medium text-slate-700 transition hover:border-teal-300 hover:bg-teal-50/60 hover:text-teal-800"
              title={t.sample}
            >
              <BookOpen className="h-3.5 w-3.5 text-teal-600" />
              <span className="hidden md:inline">{t.sample}</span>
            </button>

            <button
              type="button"
              disabled={!ready}
              onClick={props.onStressSample}
              className="inline-flex h-8 shrink-0 items-center gap-1 rounded-lg border border-amber-200/90 bg-amber-50/60 px-2.5 text-xs font-medium text-amber-800 transition hover:border-amber-300 hover:bg-amber-100/80 disabled:opacity-40"
              title={t.stressSampleTitle}
            >
              <Zap className="h-3.5 w-3.5 text-amber-600" />
              <span>{t.stressSample}</span>
            </button>

            <div className="mx-0.5 h-5 w-px shrink-0 bg-slate-200" />

            <button
              type="button"
              onClick={props.onPaste}
              className="inline-flex h-8 shrink-0 items-center gap-1 rounded-lg border border-slate-200 bg-white px-2.5 text-xs font-medium text-slate-700 transition hover:border-teal-300 hover:bg-teal-50/60 hover:text-teal-800"
              title={t.paste}
            >
              <ClipboardPaste className="h-3.5 w-3.5 text-teal-600" />
              <span>{t.paste}</span>
            </button>

            <button
              type="button"
              disabled={!text}
              onClick={props.onCopy}
              className="inline-flex h-8 shrink-0 items-center gap-1 rounded-lg border border-slate-200 bg-white px-2.5 text-xs font-medium text-slate-700 transition hover:bg-slate-100 disabled:opacity-40"
              title={t.copy}
            >
              <Copy className="h-3.5 w-3.5" />
              <span className="hidden 2xl:inline">{t.copy}</span>
            </button>

            <div className="mx-0.5 h-5 w-px shrink-0 bg-slate-200" />

            <button
              type="button"
              onClick={() => fileRef.current?.click()}
              className="inline-flex h-8 shrink-0 items-center gap-1 rounded-lg border border-slate-200 bg-white px-2.5 text-xs font-medium text-slate-700 transition hover:bg-slate-100"
              title={t.open}
            >
              <FolderOpen className="h-3.5 w-3.5" />
              <span className="hidden 2xl:inline">{t.open}</span>
            </button>
            <input
              ref={fileRef}
              type="file"
              accept=".txt,.md,.srt,.ass,.vtt,.csv,.json,.html,.xml,text/*"
              className="hidden"
              onChange={(e) => {
                const f = e.target.files?.[0];
                if (f) props.onOpenFile(f);
                e.target.value = "";
              }}
            />

            <button
              type="button"
              disabled={!text}
              onClick={props.onSave}
              className="inline-flex h-8 shrink-0 items-center gap-1 rounded-lg border border-slate-200 bg-white px-2.5 text-xs font-medium text-slate-700 transition hover:bg-slate-100 disabled:opacity-40"
              title={t.save}
            >
              <Download className="h-3.5 w-3.5" />
              <span className="hidden 2xl:inline">{t.save}</span>
            </button>

            <button
              type="button"
              disabled={!text}
              onClick={props.onClear}
              className="ml-auto inline-flex shrink-0 items-center gap-1 rounded-lg border border-slate-200 bg-white px-2 py-1.5 text-xs font-medium text-slate-500 transition hover:border-rose-200 hover:bg-rose-50 hover:text-rose-700 disabled:opacity-40"
              title={t.clear}
            >
              <Trash2 className="h-3.5 w-3.5" />
            </button>
          </div>

          {/* Search bar */}
          <div className="flex items-center gap-2 border-b border-slate-100 bg-white px-3 py-1.5">
            <Search className="h-3.5 w-3.5 shrink-0 text-slate-400" />
            <input
              type="text"
              value={needle}
              onChange={(e) => props.onNeedleChange(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  props.onStepHit(e.shiftKey ? -1 : 1);
                } else if (e.key === "Escape") {
                  props.onNeedleChange("");
                }
              }}
              placeholder={t.findPh}
              title={t.findTitle}
              className="w-full bg-transparent text-xs text-slate-800 outline-none placeholder:text-slate-400"
            />
            <button
              type="button"
              onClick={props.onToggleIgnoreTones}
              title={t.findIgnoreTonesTip}
              aria-pressed={ignoreTones}
              className={`shrink-0 rounded-md border px-2 py-0.5 text-[11px] font-medium transition ${
                ignoreTones
                  ? "border-teal-500 bg-teal-50 text-teal-800"
                  : "border-slate-200 bg-slate-50 text-slate-500 hover:border-slate-300 hover:text-slate-700"
              }`}
            >
              {t.findIgnoreTones}
            </button>
            {needle && (
              <div className="flex shrink-0 items-center gap-1">
                <span className="font-mono text-[11px] text-slate-500">
                  {hits.length > 0 ? `${hitCur + 1}/${hits.length}` : t.findNone}
                </span>
                <button
                  type="button"
                  disabled={hits.length === 0}
                  onClick={() => props.onStepHit(-1)}
                  className="rounded p-0.5 text-slate-500 hover:bg-slate-100 disabled:opacity-30"
                >
                  <ChevronUp className="h-3.5 w-3.5" />
                </button>
                <button
                  type="button"
                  disabled={hits.length === 0}
                  onClick={() => props.onStepHit(1)}
                  className="rounded p-0.5 text-slate-500 hover:bg-slate-100 disabled:opacity-30"
                >
                  <ChevronDown className="h-3.5 w-3.5" />
                </button>
                <button
                  type="button"
                  onClick={() => props.onNeedleChange("")}
                  title={t.findClear}
                  className="rounded p-0.5 text-slate-400 hover:bg-slate-100 hover:text-slate-700"
                >
                  <X className="h-3.5 w-3.5" />
                </button>
              </div>
            )}
          </div>
          </div>

          {/* Synchronized highlight editor */}
          <div
            className={`relative min-h-[260px] flex-1 overflow-hidden bg-white ${
              settingsOpen ? "lg:h-[220px] lg:flex-none" : "lg:min-h-0 lg:flex-1"
            }`}
          >
            <div
              ref={backdropRef}
              aria-hidden="true"
              className={`pointer-events-none absolute inset-0 overflow-auto whitespace-pre-wrap break-words p-4 text-transparent ${ZOOM_CLASSES[zoom]}`}
            >
              {backdropNodes}
            </div>
            <textarea
              ref={taRef}
              value={text}
              onChange={(e) => props.onTextChange(e.target.value)}
              onScroll={syncScroll}
              onKeyDown={(e) => {
                if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
                  e.preventDefault();
                  triggerCheck();
                }
              }}
              spellCheck={false}
              placeholder={t.emptyStart}
              className={`absolute inset-0 z-10 h-full w-full resize-none overflow-auto bg-transparent p-4 text-slate-900 outline-none placeholder:text-slate-400 ${ZOOM_CLASSES[zoom]}`}
            />
            {scanning && (
              <div
                key={scanTick}
                aria-hidden="true"
                className="animate-tidy-scan pointer-events-none absolute inset-x-0 z-20 flex h-16 flex-col justify-end"
              >
                <div className="h-full w-full bg-gradient-to-b from-transparent via-teal-400/15 to-teal-400/30" />
                <div className="h-0.5 w-full bg-gradient-to-r from-transparent via-teal-500 to-transparent shadow-[0_0_12px_2px_rgba(20,184,166,0.65)]" />
              </div>
            )}
          </div>

          {/* Status bar */}
          <div className="flex flex-wrap items-center justify-between gap-2 border-t border-slate-100 bg-slate-50/50 px-3 py-1.5 text-[11px] text-slate-500">
            <span className="inline-flex items-center gap-1.5">
              <Lock className="h-3 w-3 text-teal-600" />
              <span>{t.privateNote}</span>
            </span>
            <div className="flex items-center gap-2">
              <span className="font-mono">{t.count(charCount, lineCount)}</span>
              <div className="flex h-7 items-stretch overflow-hidden rounded-md border border-slate-200 bg-white">
                {([0, 1, 2] as const).map((z) => {
                  const sizeCls = z === 0 ? "text-[10px]" : z === 1 ? "text-[13px]" : "text-[16px]";
                  return (
                    <button
                      key={z}
                      type="button"
                      onClick={() => setZoom(z)}
                      title={t.zoomTitle[z]}
                      className={`cap-center flex items-center justify-center px-2 font-semibold transition ${sizeCls} ${
                        zoom === z ? "bg-teal-600 text-white" : "text-slate-600 hover:bg-slate-100"
                      }`}
                    >
                      {z === 0 ? "A-" : z === 1 ? "A" : "A+"}
                    </button>
                  );
                })}
              </div>
            </div>
          </div>

          {/* Collapsible settings */}
          <SettingsPanel
            t={t}
            open={settingsOpen}
            onToggleOpen={() => setSettingsOpen((v) => !v)}
            preset={preset}
            opts={opts}
            baseOpts={baseOpts}
            onSelectPreset={props.onSelectPreset}
            onToggleBool={props.onToggleBool}
            onChangeChoice={props.onChangeChoice}
          />
        </section>

        {/* Right panel: results */}
        <section className="flex min-h-[420px] flex-col overflow-x-clip rounded-2xl border border-slate-200/90 bg-white shadow-sm lg:sticky lg:top-[calc(var(--nav-h,64px)+12px)] lg:col-span-6 lg:h-[calc(100vh-var(--nav-h,64px)-56px)] lg:min-h-0">
          {/* Header + filter pills */}
          <div className="sticky top-[var(--nav-h,64px)] z-20 rounded-t-2xl border-b border-slate-100 bg-slate-50/95 px-3.5 py-2.5 backdrop-blur-xs">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div className="flex items-center gap-2">
                <h2 className="text-sm font-bold text-slate-800">{t.resultTitle}</h2>
                {fresh && result && (
                  <span className="rounded-full bg-teal-50 px-2 py-0.5 font-mono text-[11px] font-medium text-teal-700">
                    {t.took(result.tookMs)}
                  </span>
                )}
              </div>
              <div className="flex items-center gap-1.5">
                <button
                  type="button"
                  onClick={() => setShowCp((v) => !v)}
                  className={`inline-flex items-center gap-1 rounded-lg border px-2 py-1 text-xs font-medium transition ${
                    showCp
                      ? "border-teal-300 bg-teal-50 text-teal-800"
                      : "border-slate-200 bg-white text-slate-600 hover:bg-slate-100"
                  }`}
                >
                  <Code className="h-3.5 w-3.5" />
                  <span>{t.showCp}</span>
                </button>
                <button
                  type="button"
                  disabled={filtered.length === 0}
                  onClick={nextChange}
                  className="inline-flex items-center gap-1 rounded-lg border border-slate-200 bg-white px-2 py-1 text-xs font-medium text-slate-700 transition hover:bg-slate-100 disabled:opacity-40"
                >
                  <ArrowDown className="h-3.5 w-3.5" />
                  <span>{t.next}</span>
                </button>
              </div>
            </div>

            {/* Summary / filter chips */}
            <div className="mt-2.5 grid grid-cols-2 gap-2 sm:grid-cols-4">
              {(
                [
                  { id: -1 as const, label: t.all, count: changes.length, tone: "teal" },
                  { id: 0 as const, label: t.lv[0], count: counts[0], tone: "emerald" },
                  { id: 1 as const, label: t.lv[1], count: counts[1], tone: "amber" },
                  { id: 2 as const, label: t.lv[2], count: counts[2], tone: "rose" },
                ] as const
              ).map((chip) => {
                const active = filter === chip.id;
                const dotCls = active
                  ? "bg-white"
                  : chip.tone === "emerald"
                    ? "bg-emerald-500"
                    : chip.tone === "amber"
                      ? "bg-amber-500"
                      : chip.tone === "rose"
                        ? "bg-rose-500"
                        : "bg-teal-600";
                const idleCls =
                  chip.tone === "emerald"
                    ? "border-emerald-200/80 bg-gradient-to-br from-emerald-50/95 to-teal-50/70 text-emerald-900 hover:border-emerald-300"
                    : chip.tone === "amber"
                      ? "border-amber-200/80 bg-gradient-to-br from-amber-50/95 to-orange-50/70 text-amber-900 hover:border-amber-300"
                      : chip.tone === "rose"
                        ? "border-rose-200/80 bg-gradient-to-br from-rose-50/95 to-pink-50/70 text-rose-900 hover:border-rose-300"
                        : "border-teal-200/80 bg-gradient-to-br from-teal-50/95 to-sky-50/80 text-teal-900 hover:border-teal-300";
                const activeCls =
                  chip.tone === "emerald"
                    ? "border-emerald-700 bg-gradient-to-br from-emerald-600 to-teal-600 text-white shadow-sm shadow-emerald-600/20"
                    : chip.tone === "amber"
                      ? "border-amber-600 bg-gradient-to-br from-amber-500 to-orange-500 text-white shadow-sm shadow-amber-500/25"
                      : chip.tone === "rose"
                        ? "border-rose-700 bg-gradient-to-br from-rose-600 to-pink-600 text-white shadow-sm shadow-rose-600/20"
                        : "border-teal-700 bg-gradient-to-br from-teal-600 to-sky-600 text-white shadow-sm shadow-teal-600/25";
                return (
                  <button
                    key={chip.id}
                    type="button"
                    onClick={() => setFilter(chip.id)}
                    className={`flex items-center justify-between rounded-xl border px-3 py-2 text-left transition ${
                      active ? activeCls : idleCls
                    }`}
                  >
                    <span className="flex min-w-0 items-center gap-1.5">
                      <span className={`h-2 w-2 shrink-0 rounded-full ${dotCls}`} />
                      <span className="truncate text-xs font-semibold sm:text-[13px]">
                        {chip.label}
                      </span>
                    </span>
                    <span className="ml-2 font-mono text-base font-bold">{chip.count}</span>
                  </button>
                );
              })}
            </div>
          </div>

          {/* List */}
          <div className="flex-1 overflow-y-auto p-3">
            {!fresh ? (
              <div className="flex h-full flex-col items-center justify-center gap-2 py-12 text-center text-slate-400">
                <Sparkles className="h-8 w-8 text-teal-500/50" />
                <p className="max-w-xs text-sm">{t.emptyStart}</p>
              </div>
            ) : filtered.length === 0 ? (
              <div className="flex h-full flex-col items-center justify-center gap-2 py-12 text-center">
                <CheckCircle2 className="h-10 w-10 text-emerald-500" />
                <p className="text-sm font-semibold text-emerald-800">{t.clean}</p>
              </div>
            ) : (
              <div className="space-y-2.5">
                {filtered.slice(0, shown).map(({ c, idx }) => {
                  const cps = result!.cps;
                  const before = cps.slice(c.c, c.c + c.n).join("");
                  const ctxStart = Math.max(0, c.c - 12);
                  const ctxEnd = Math.min(cps.length, c.c + c.n + 12);
                  const left = cps.slice(ctxStart, c.c).join("");
                  const right = cps.slice(c.c + c.n, ctxEnd).join("");
                  const line = result!.lineOf[c.c] ?? 1;
                  const col = result!.colOf[c.c] ?? 1;
                  const isActive = idx === current;

                  return (
                    <div
                      key={idx}
                      onClick={() => jumpToChange(idx)}
                      className={`cursor-pointer rounded-xl border p-3 transition ${
                        isActive
                          ? "border-teal-500 bg-teal-50/40 shadow-xs ring-1 ring-teal-500/30"
                          : "border-slate-200 bg-white hover:border-teal-200 hover:bg-slate-50/60"
                      }`}
                    >
                      <div className="flex flex-wrap items-center justify-between gap-2">
                        <div className="flex items-center gap-2">
                          <span className="font-mono text-xs font-bold text-slate-400">
                            #{idx + 1}
                          </span>
                          {levelBadge(c)}
                          <span className="font-mono text-[11px] text-slate-500">
                            {t.where(line, col)}
                          </span>
                        </div>
                        <div className="flex items-center gap-1.5">
                          <button
                            type="button"
                            onClick={(e) => {
                              e.stopPropagation();
                              jumpToChange(idx);
                            }}
                            className="inline-flex items-center gap-1 rounded-lg border border-slate-200 bg-white px-2 py-1 text-[11px] font-medium text-slate-600 transition hover:bg-slate-100"
                          >
                            <Eye className="h-3 w-3" />
                            <span>{t.look}</span>
                          </button>
                          {c.l !== 2 && (
                            <button
                              type="button"
                              onClick={(e) => {
                                e.stopPropagation();
                                props.onFixOne(idx);
                              }}
                              className="inline-flex items-center gap-1 rounded-lg bg-teal-600 px-2.5 py-1 text-[11px] font-semibold text-white transition hover:bg-teal-700"
                            >
                              <Check className="h-3 w-3" />
                              <span>{t.fixOne}</span>
                            </button>
                          )}
                        </div>
                      </div>

                      {/* Diff preview */}
                      <div className={`mt-2 flex flex-wrap items-center gap-1.5 font-mono ${RESULT_ZOOM_CLASSES[zoom]}`}>
                        <span className="rounded bg-rose-50 px-1.5 py-0.5 text-rose-700 line-through">
                          {visibleSpace(before) || "∅"}
                        </span>
                        <span className="text-slate-400">→</span>
                        <span className="rounded bg-emerald-50 px-1.5 py-0.5 font-semibold text-emerald-800">
                          {c.l === 2
                            ? t.lookSelf
                            : c.r === ""
                              ? t.remove
                              : visibleSpace(c.r)}
                        </span>
                      </div>

                      {/* Context */}
                      <p className={`mt-1.5 break-all rounded-lg bg-slate-50 px-2.5 py-1.5 text-slate-600 ${RESULT_ZOOM_CLASSES[zoom]}`}>
                        {ctxStart > 0 && "…"}
                        {left}
                        <span className="rounded bg-teal-100 px-0.5 font-semibold text-teal-900">
                          {c.l === 2 ? before : c.r || "∅"}
                        </span>
                        {right}
                        {ctxEnd < cps.length && "…"}
                      </p>

                      {/* Reasons */}
                      <ul className={`mt-1.5 space-y-0.5 text-slate-600 ${RESULT_ZOOM_CLASSES[zoom]}`}>
                        {c.k.map((kind, ki) => (
                          <li key={ki} className="flex items-start gap-1.5">
                            <span className="mt-2 h-1.5 w-1.5 shrink-0 rounded-full bg-teal-500" />
                            <span>
                              <strong className={`font-mono text-slate-700 ${RESULT_META_ZOOM_CLASSES[zoom]}`}>
                                {kind}:
                              </strong>{" "}
                              {t.why[kind] ?? kind}
                            </span>
                          </li>
                        ))}
                      </ul>

                      {showCp && (
                        <div className={`mt-1.5 rounded bg-slate-900 px-2 py-1 font-mono text-teal-300 ${RESULT_META_ZOOM_CLASSES[zoom]}`}>
                          {t.was}: {formatCodePoints(before)}
                          {c.l !== 2 && `  →  ${t.now}: ${formatCodePoints(c.r) || "(removed)"}`}
                        </div>
                      )}
                    </div>
                  );
                })}

                {filtered.length > shown && (
                  <button
                    type="button"
                    onClick={() => setShown((s) => s + 300)}
                    className="w-full rounded-xl border border-slate-200 bg-slate-50 py-2 text-xs font-semibold text-slate-700 transition hover:bg-slate-100"
                  >
                    {t.more(filtered.length - shown)}
                  </button>
                )}
              </div>
            )}
          </div>
        </section>
      </div>

      {/* Footer note */}
      <p className="text-center text-[11px] text-slate-500">{t.footer}</p>
    </main>
  );
}
