import { useCallback, useEffect, useRef, useState } from "react";
import { guessLang, SAMPLE, TEXT } from "./i18n";
import { getStressSample355kb } from "./stressSample";
import type {
  BoolOptionKey,
  CheckResult,
  ChoiceOptionKey,
  Lang,
  PresetKey,
  TabId,
  WebOptions,
} from "./types";
import { computePositions, loadPresets, loadWasm, runCheck, runFind } from "./wasm";
import { Navbar } from "./components/Navbar";
import { Playground } from "./components/Playground";
import { UsageView } from "./components/UsageView";
import { ChangelogView } from "./components/ChangelogView";

const DEFAULT_OPTS: WebOptions = {
  fix_pdf_codes: true,
  remove_invisible: true,
  drop_orphan_marks: false,
  unify_spaces: true,
  collapse_spaces: true,
  trim_trailing_spaces: false,
  paiyan_spacing: false,
  tight_quotes: true,
  quote_scope: false,
  spaced_dots: false,
  space_before_am_pm: true,
  allow_placeholder_base: false,
  collapse_repeated_leading_vowels: true,
  yamok: 1,
  ellipsis: 1,
  quotes: 1,
  digits: 0,
};

export function App() {
  const [lang, setLang] = useState<Lang>(guessLang);
  const [tab, setTab] = useState<TabId>("playground");
  const [ready, setReady] = useState(false);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [presets, setPresets] = useState<Record<PresetKey, WebOptions>>({
    novel: DEFAULT_OPTS,
    subtitle: DEFAULT_OPTS,
    new: DEFAULT_OPTS,
    encoding: DEFAULT_OPTS,
  });
  const [preset, setPreset] = useState<PresetKey>("novel");
  const [opts, setOpts] = useState<WebOptions>(DEFAULT_OPTS);
  const [text, setText] = useState("");
  const [result, setResult] = useState<CheckResult | null>(null);
  const [undoStack, setUndoStack] = useState<string[]>([]);
  const [fileName, setFileName] = useState("");
  const [needle, setNeedle] = useState("");
  const [ignoreTones, setIgnoreTones] = useState(false);
  const [hits, setHits] = useState<[number, number][]>([]);
  const [hitCur, setHitCur] = useState(-1);
  const [toast, setToast] = useState<string | null>(null);

  const wasmRef = useRef<Awaited<ReturnType<typeof loadWasm>> | null>(null);
  const toastTimer = useRef<number | null>(null);
  const t = TEXT[lang];

  const showToast = useCallback((msg: string) => {
    setToast(msg);
    if (toastTimer.current) window.clearTimeout(toastTimer.current);
    toastTimer.current = window.setTimeout(() => setToast(null), 2400);
  }, []);

  useEffect(() => {
    loadWasm()
      .then((w) => {
        wasmRef.current = w;
        const loaded = loadPresets(w);
        setPresets(loaded);
        setOpts(loaded.novel);
        setReady(true);
      })
      .catch((err) => setLoadError(String(err)));
  }, []);

  const executeCheck = useCallback((src: string, activeOpts: WebOptions) => {
    const w = wasmRef.current;
    if (!w) return;
    const r = runCheck(w, src, activeOpts);
    const pos = computePositions(src);
    setResult({
      text: src,
      cps: pos.cps,
      lineOf: pos.lineOf,
      colOf: pos.colOf,
      fixed: r.fixed,
      changes: r.changes,
      tookMs: r.tookMs,
    });
  }, []);

  const updateHits = useCallback((src: string, q: string, noTones: boolean) => {
    const w = wasmRef.current;
    if (!w || !q) {
      setHits([]);
      setHitCur(-1);
      return;
    }
    const found = runFind(w, src, q, noTones);
    setHits(found);
    setHitCur(found.length > 0 ? 0 : -1);
  }, []);

  const handleTextChange = (next: string) => {
    setText(next);
    if (needle) updateHits(next, needle, ignoreTones);
  };

  const applyWithUndo = (next: string, toastMsg: string) => {
    setUndoStack((s) => [...s.slice(-24), text]);
    setText(next);
    executeCheck(next, opts);
    if (needle) updateHits(next, needle, ignoreTones);
    showToast(toastMsg);
  };

  const handleFixAll = () => {
    if (!result || result.text !== text) return;
    const fixable = result.changes.filter((c) => c.l !== 2).length;
    if (fixable === 0) return;
    applyWithUndo(result.fixed, t.fixedAll(fixable));
  };

  const handleFixOne = (idx: number) => {
    if (!result || result.text !== text) return;
    const c = result.changes[idx];
    if (!c || c.l === 2) return;
    const cps = result.cps;
    const next = cps.slice(0, c.c).join("") + c.r + cps.slice(c.c + c.n).join("");
    applyWithUndo(next, t.fixedOne);
  };

  const handleUndo = () => {
    if (undoStack.length === 0) return;
    const prev = undoStack[undoStack.length - 1];
    setUndoStack((s) => s.slice(0, -1));
    setText(prev);
    executeCheck(prev, opts);
    if (needle) updateHits(prev, needle, ignoreTones);
    showToast(t.undone);
  };

  const handleSample = () => {
    setText(SAMPLE);
    executeCheck(SAMPLE, opts);
    if (needle) updateHits(SAMPLE, needle, ignoreTones);
  };

  const handleStressSample = () => {
    const big = getStressSample355kb();
    setText(big);
    executeCheck(big, opts);
    if (needle) updateHits(big, needle, ignoreTones);
    showToast(t.stressLoaded);
  };

  const handlePaste = async () => {
    try {
      const clip = await navigator.clipboard.readText();
      if (!clip) {
        showToast(t.pasteEmpty);
        return;
      }
      setText(clip);
      executeCheck(clip, opts);
      if (needle) updateHits(clip, needle, ignoreTones);
      showToast(t.pasted);
    } catch {
      showToast(t.pasteBlocked);
    }
  };

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(text);
      showToast(t.copied);
    } catch {
      // ignore
    }
  };

  const handleSave = () => {
    const blob = new Blob([text], { type: "text/plain;charset=utf-8" });
    const a = document.createElement("a");
    a.href = URL.createObjectURL(blob);
    a.download = fileName ? fileName.replace(/(\.[^.]+)?$/, "-fixed$1") : "thai-tidy-fixed.txt";
    a.click();
    URL.revokeObjectURL(a.href);
  };

  const handleOpenFile = (file: File) => {
    setFileName(file.name);
    const reader = new FileReader();
    reader.onload = () => {
      const content = String(reader.result ?? "");
      setText(content);
      executeCheck(content, opts);
      if (needle) updateHits(content, needle, ignoreTones);
    };
    reader.readAsText(file);
  };

  const handleClear = () => {
    setText("");
    setResult(null);
    setHits([]);
    setHitCur(-1);
  };

  const handleSelectPreset = (p: PresetKey) => {
    const next = presets[p];
    setPreset(p);
    setOpts(next);
    if (text) executeCheck(text, next);
  };

  const handleToggleBool = (k: BoolOptionKey) => {
    const next = { ...opts, [k]: !opts[k] };
    setOpts(next);
    if (text) executeCheck(text, next);
  };

  const handleChangeChoice = (k: ChoiceOptionKey, val: number) => {
    const next = { ...opts, [k]: val };
    setOpts(next);
    if (text) executeCheck(text, next);
  };

  const handleToggleLang = () => {
    const next: Lang = lang === "th" ? "en" : "th";
    setLang(next);
    localStorage.setItem("thai-tidy-lang", next);
  };

  return (
    <div className="flex min-h-screen flex-col bg-gradient-to-b from-slate-50 to-teal-50/30">
      <Navbar
        t={t}
        lang={lang}
        tab={tab}
        onTab={setTab}
        onToggleLang={handleToggleLang}
      />

      {tab === "playground" && (
        <Playground
          t={t}
          ready={ready}
          loadError={loadError}
          text={text}
          result={result}
          preset={preset}
          opts={opts}
          baseOpts={presets[preset] ?? opts}
          canUndo={undoStack.length > 0}
          needle={needle}
          ignoreTones={ignoreTones}
          hits={hits}
          hitCur={hitCur}
          onTextChange={handleTextChange}
          onCheck={() => executeCheck(text, opts)}
          onFixAll={handleFixAll}
          onFixOne={handleFixOne}
          onUndo={handleUndo}
          onSample={handleSample}
          onStressSample={handleStressSample}
          onOpenFile={handleOpenFile}
          onPaste={handlePaste}
          onCopy={handleCopy}
          onSave={handleSave}
          onClear={handleClear}
          onSelectPreset={handleSelectPreset}
          onToggleBool={handleToggleBool}
          onChangeChoice={handleChangeChoice}
          onNeedleChange={(val) => {
            setNeedle(val);
            updateHits(text, val, ignoreTones);
          }}
          onToggleIgnoreTones={() => {
            const next = !ignoreTones;
            setIgnoreTones(next);
            if (needle) updateHits(text, needle, next);
          }}
          onStepHit={(step) => {
            if (!hits.length) return;
            setHitCur((c) => (c + step + hits.length) % hits.length);
          }}
        />
      )}

      {tab === "usage" && (
        <UsageView t={t} preset={preset} opts={opts} presets={presets} />
      )}

      {tab === "changelog" && <ChangelogView t={t} />}

      {toast && (
        <div
          role="status"
          className="fixed bottom-4 right-4 z-50 rounded-xl bg-slate-900 px-4 py-2 text-xs font-semibold text-white shadow-lg ring-1 ring-white/10"
        >
          {toast}
        </div>
      )}
    </div>
  );
}
