import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { createPortal } from "react-dom";
import {
  SlidersHorizontal,
  ChevronDown,
  ChevronUp,
  Info,
  BookOpen,
  Captions,
  Sparkles,
  Wrench,
  RotateCcw,
  X,
} from "lucide-react";
import type { Dict } from "../i18n";
import type { BoolOptionKey, ChoiceOptionKey, PresetKey, WebOptions } from "../types";
import { BITS, PRESET_NAMES } from "../wasm";

interface SettingsPanelProps {
  t: Dict;
  open: boolean;
  onToggleOpen: () => void;
  preset: PresetKey;
  opts: WebOptions;
  baseOpts: WebOptions;
  onSelectPreset: (p: PresetKey) => void;
  onToggleBool: (k: BoolOptionKey) => void;
  onChangeChoice: (k: ChoiceOptionKey, val: number) => void;
}

const CHOICE_KEYS: ChoiceOptionKey[] = ["yamok", "ellipsis", "quotes", "digits"];

const PRESET_ICONS: Record<PresetKey, typeof BookOpen> = {
  novel: BookOpen,
  subtitle: Captions,
  new: Sparkles,
  encoding: Wrench,
};

interface PopupPos {
  left: number;
  width: number;
  maxHeight: number;
  top?: number;
  bottom?: number;
}

type ActivePopover = { kind: "presets" } | { kind: "option"; key: BoolOptionKey };

export function SettingsPanel({
  t,
  open,
  onToggleOpen,
  preset,
  opts,
  baseOpts,
  onSelectPreset,
  onToggleBool,
  onChangeChoice,
}: SettingsPanelProps) {
  const [popover, setPopover] = useState<ActivePopover | null>(null);
  const [popupPos, setPopupPos] = useState<PopupPos | null>(null);
  const presetBtnRef = useRef<HTMLButtonElement>(null);
  const optBtnRefs = useRef<Partial<Record<BoolOptionKey, HTMLButtonElement | null>>>({});
  const popupRef = useRef<HTMLDivElement>(null);

  const modifiedCount = useMemo(() => {
    let n = 0;
    for (const k of BITS) if (opts[k] !== baseOpts[k]) n++;
    for (const k of CHOICE_KEYS) if (opts[k] !== baseOpts[k]) n++;
    return n;
  }, [opts, baseOpts]);

  const updatePos = useCallback(() => {
    if (!popover) return;
    const anchor =
      popover.kind === "presets" ? presetBtnRef.current : optBtnRefs.current[popover.key];
    if (!anchor) return;
    const rect = anchor.getBoundingClientRect();
    const vw = window.innerWidth;
    const vh = window.innerHeight;
    const pad = 12;
    const width = Math.min(popover.kind === "presets" ? 340 : 300, vw - pad * 2);
    const left = Math.max(pad, Math.min(rect.right - width, vw - width - pad));
    const spaceAbove = rect.top - pad;
    const spaceBelow = vh - rect.bottom - pad;

    if (spaceAbove >= 220 || spaceAbove >= spaceBelow) {
      setPopupPos({
        left,
        width,
        bottom: vh - rect.top + 8,
        maxHeight: Math.max(120, Math.min(460, spaceAbove - 8)),
      });
    } else {
      setPopupPos({
        left,
        width,
        top: rect.bottom + 8,
        maxHeight: Math.max(120, Math.min(460, spaceBelow - 8)),
      });
    }
  }, [popover]);

  useLayoutEffect(() => {
    if (!popover) {
      setPopupPos(null);
      return;
    }
    updatePos();
  }, [popover, updatePos]);

  useEffect(() => {
    if (!popover) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") setPopover(null);
    };
    const onDown = (e: MouseEvent) => {
      const target = e.target as Node;
      const anchor =
        popover.kind === "presets" ? presetBtnRef.current : optBtnRefs.current[popover.key];
      if (anchor?.contains(target) || popupRef.current?.contains(target)) {
        return;
      }
      setPopover(null);
    };
    window.addEventListener("keydown", onKey);
    window.addEventListener("mousedown", onDown);
    window.addEventListener("resize", updatePos);
    window.addEventListener("scroll", updatePos, true);
    return () => {
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("mousedown", onDown);
      window.removeEventListener("resize", updatePos);
      window.removeEventListener("scroll", updatePos, true);
    };
  }, [popover, updatePos]);

  return (
    <div className="border-t border-slate-200 bg-slate-50/80">
      <div className="flex flex-wrap items-center justify-between gap-2 px-3 py-2 md:flex-nowrap">
        <div className="flex shrink-0 items-center gap-1.5">
          <button
            type="button"
            onClick={onToggleOpen}
            className="inline-flex items-center gap-1.5 rounded-lg px-2 py-1 text-xs font-semibold text-slate-700 transition hover:bg-teal-50 hover:text-teal-800"
          >
            <SlidersHorizontal className="h-3.5 w-3.5 text-teal-600" />
            <span>{t.settings}</span>
            {open ? <ChevronUp className="h-3.5 w-3.5" /> : <ChevronDown className="h-3.5 w-3.5" />}
          </button>

          {modifiedCount > 0 && (
            <>
              <span className="inline-flex shrink-0 items-center rounded-md bg-amber-100 px-1.5 py-0.5 text-[11px] font-semibold text-amber-800 ring-1 ring-inset ring-amber-300">
                {t.presetModified(modifiedCount)}
              </span>
              <button
                type="button"
                onClick={() => onSelectPreset(preset)}
                title={t.presetReset}
                className="inline-flex shrink-0 items-center gap-1 rounded-md border border-amber-300 bg-amber-50 px-1.5 py-0.5 text-[11px] font-semibold text-amber-800 transition hover:bg-amber-100"
              >
                <RotateCcw className="h-3 w-3" />
                <span>{t.presetReset}</span>
              </button>
            </>
          )}
        </div>

        <div className="flex shrink-0 items-center gap-1.5">
          <div className="flex items-center gap-1">
            <span className="hidden text-[11px] font-medium text-slate-500 2xl:inline">
              {t.preset}:
            </span>
            <button
              ref={presetBtnRef}
              type="button"
              onClick={() =>
                setPopover((prev) => (prev?.kind === "presets" ? null : { kind: "presets" }))
              }
              aria-expanded={popover?.kind === "presets"}
              title={t.presetInfoTitle}
              className={`inline-flex h-5 w-5 items-center justify-center rounded-full transition ${
                popover?.kind === "presets"
                  ? "bg-teal-600 text-white"
                  : "text-slate-400 hover:bg-teal-50 hover:text-teal-700"
              }`}
            >
              <Info className="h-3.5 w-3.5" />
            </button>
          </div>

          <div className="flex flex-wrap items-center gap-1">
            {PRESET_NAMES.map((p) => {
              const active = preset === p;
              const isModified = active && modifiedCount > 0;
              const Icon = PRESET_ICONS[p];
              return (
                <button
                  key={p}
                  type="button"
                  onClick={() => onSelectPreset(p)}
                  title={t.presetDesc[p]}
                  className={`relative inline-flex items-center gap-1 rounded-md px-2 py-1 text-[11px] font-semibold transition ${
                    isModified
                      ? "bg-amber-500 text-white shadow-xs ring-1 ring-amber-600/40 hover:bg-amber-600"
                      : active
                        ? "bg-teal-600 text-white shadow-xs"
                        : "bg-white text-slate-600 ring-1 ring-inset ring-slate-200 hover:bg-teal-50 hover:text-teal-800"
                  }`}
                >
                  <Icon
                    className={`h-3 w-3 ${
                      isModified ? "text-amber-100" : active ? "text-teal-100" : "text-teal-600"
                    }`}
                  />
                  <span>{t.presets[p].split(" ")[0]}</span>
                  {isModified && (
                    <span
                      aria-hidden="true"
                      className="absolute -right-1 -top-1 h-2.5 w-2.5 rounded-full bg-amber-300 ring-2 ring-white"
                    />
                  )}
                </button>
              );
            })}
          </div>
        </div>
      </div>

      {popover &&
        popupPos &&
        createPortal(
          <div
            ref={popupRef}
            role="dialog"
            aria-label={popover.kind === "presets" ? t.presetInfoTitle : t.opt[popover.key]}
            style={{
              left: popupPos.left,
              width: popupPos.width,
              top: popupPos.top,
              bottom: popupPos.bottom,
              maxHeight: popupPos.maxHeight,
            }}
            className="fixed z-50 flex flex-col overflow-hidden rounded-xl border border-slate-200 bg-white shadow-xl ring-1 ring-slate-900/10"
          >
            <div className="flex shrink-0 items-center justify-between border-b border-slate-100 bg-white px-3 py-2">
              <span className="text-xs font-bold text-slate-800">
                {popover.kind === "presets" ? t.presetInfoTitle : t.opt[popover.key]}
              </span>
              <button
                type="button"
                onClick={() => setPopover(null)}
                className="rounded p-0.5 text-slate-400 hover:bg-slate-100 hover:text-slate-700"
              >
                <X className="h-3.5 w-3.5" />
              </button>
            </div>
            {popover.kind === "presets" ? (
              <div className="flex-1 space-y-2 overflow-y-auto overscroll-contain p-3">
                {PRESET_NAMES.map((p) => {
                  const Icon = PRESET_ICONS[p];
                  const active = preset === p;
                  return (
                    <div
                      key={p}
                      className={`rounded-lg p-2 text-xs ${
                        active ? "bg-teal-50/70 ring-1 ring-teal-200" : "bg-slate-50/70"
                      }`}
                    >
                      <div className="flex items-center gap-1.5 font-semibold text-slate-800">
                        <Icon className="h-3.5 w-3.5 shrink-0 text-teal-600" />
                        <span>{t.presets[p]}</span>
                      </div>
                      <p className="mt-0.5 leading-relaxed text-slate-600">{t.presetDesc[p]}</p>
                    </div>
                  );
                })}
              </div>
            ) : (
              <p className="overflow-y-auto overscroll-contain p-3 text-xs leading-relaxed text-slate-600">
                {t.optTip[popover.key]}
              </p>
            )}
          </div>,
          document.body,
        )}

      {open && (
        <div className="border-t border-slate-200/80 bg-white px-3 py-2.5">
          {/* Choice dropdowns */}
          <div className="mb-2.5 grid grid-cols-2 gap-2 sm:grid-cols-4">
            {CHOICE_KEYS.map((k) => {
              const changed = opts[k] !== baseOpts[k];
              return (
                <label key={k} className="flex flex-col gap-1">
                  <span className="flex items-center gap-1 text-[11px] font-semibold text-slate-600">
                    {changed && <span className="h-1.5 w-1.5 rounded-full bg-amber-500" />}
                    <span>{t.opt[k]}</span>
                  </span>
                  <select
                    value={opts[k]}
                    onChange={(e) => onChangeChoice(k, Number(e.target.value))}
                    className={`rounded-lg border px-2 py-1 text-xs text-slate-800 outline-none transition focus:border-teal-500 focus:bg-white focus:ring-2 focus:ring-teal-500/20 ${
                      changed
                        ? "border-amber-300 bg-amber-50/50"
                        : "border-slate-200 bg-slate-50"
                    }`}
                  >
                    {t.choice[k].map((label, idx) => (
                      <option key={idx} value={idx}>
                        {label}
                      </option>
                    ))}
                  </select>
                </label>
              );
            })}
          </div>

          {/* Boolean toggles */}
          <div className="grid grid-cols-1 gap-1.5 sm:grid-cols-2 xl:grid-cols-3">
            {BITS.map((k) => {
              const tip = t.optTip[k];
              const changed = opts[k] !== baseOpts[k];
              const isTipOpen = popover?.kind === "option" && popover.key === k;
              return (
                <div
                  key={k}
                  className={`flex items-center justify-between gap-2 rounded-lg border px-2.5 py-1 transition ${
                    changed
                      ? "border-amber-300 bg-amber-50/50 hover:border-amber-400"
                      : "border-slate-100 bg-slate-50/70 hover:border-teal-200 hover:bg-teal-50/40"
                  }`}
                >
                  <div className="flex min-w-0 flex-1 items-center gap-1">
                    <label htmlFor={`opt-${k}`} className="flex min-w-0 flex-1 cursor-pointer items-center gap-1.5 text-xs text-slate-700">
                      {changed && <span className="h-1.5 w-1.5 shrink-0 rounded-full bg-amber-500" />}
                      <span className="truncate">{t.opt[k]}</span>
                    </label>
                    {tip && (
                      <button
                        ref={(el) => {
                          optBtnRefs.current[k] = el;
                        }}
                        type="button"
                        onClick={(e) => {
                          e.stopPropagation();
                          setPopover((prev) =>
                            prev?.kind === "option" && prev.key === k
                              ? null
                              : { kind: "option", key: k },
                          );
                        }}
                        title={tip}
                        aria-expanded={isTipOpen}
                        className={`inline-flex h-4 w-4 shrink-0 items-center justify-center rounded-full transition ${
                          isTipOpen
                            ? "bg-teal-600 text-white"
                            : "text-slate-400 hover:bg-teal-100 hover:text-teal-700"
                        }`}
                      >
                        <Info className="h-3 w-3" />
                      </button>
                    )}
                  </div>
                  <input
                    id={`opt-${k}`}
                    type="checkbox"
                    checked={opts[k]}
                    onChange={() => onToggleBool(k)}
                    className="h-4 w-4 shrink-0 cursor-pointer rounded border-slate-300 text-teal-600 accent-teal-600 focus:ring-teal-500"
                  />
                </div>
              );
            })}
          </div>
        </div>
      )}
    </div>
  );
}
