import { useEffect, useRef } from "react";
import {
  Sparkles,
  ScanSearch,
  Code2,
  History,
  Globe,
  ExternalLink,
  Package,
} from "lucide-react";
import type { Dict } from "../i18n";
import type { Lang, TabId } from "../types";
import { CRATE_VERSION, WEB_VERSION } from "../wasm";

interface NavbarProps {
  t: Dict;
  lang: Lang;
  tab: TabId;
  onTab: (tab: TabId) => void;
  onToggleLang: () => void;
}

export function Navbar({ t, lang, tab, onTab, onToggleLang }: NavbarProps) {
  const headerRef = useRef<HTMLElement>(null);

  useEffect(() => {
    const el = headerRef.current;
    if (!el) return;
    const update = () => {
      document.documentElement.style.setProperty("--nav-h", `${el.offsetHeight}px`);
    };
    update();
    const ro = new ResizeObserver(update);
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  const tabs: { id: TabId; label: string; icon: typeof ScanSearch }[] = [
    { id: "playground", label: t.tabs.playground, icon: ScanSearch },
    { id: "usage", label: t.tabs.usage, icon: Code2 },
    { id: "changelog", label: t.tabs.changelog, icon: History },
  ];

  return (
    <header ref={headerRef} className="sticky top-0 z-30 border-b border-teal-900/10 bg-white/90 backdrop-blur-md">
      <div className="mx-auto flex max-w-[1600px] flex-wrap items-center justify-between gap-2 px-3 py-2.5 sm:px-5">
        {/* Brand */}
        <div className="flex items-center gap-2.5">
          <div className="flex h-9 w-9 items-center justify-center rounded-xl bg-gradient-to-br from-teal-600 to-sky-600 text-white shadow-sm shadow-teal-600/25">
            <Sparkles className="h-5 w-5" />
          </div>
          <div className="leading-tight">
            <div className="flex items-center gap-2">
              <span className="text-base font-bold tracking-tight text-slate-900">
                thai-tidy
              </span>
              <span className="rounded-md bg-teal-50 px-1.5 py-0.5 font-mono text-[11px] font-semibold text-teal-700 ring-1 ring-inset ring-teal-600/20">
                v{WEB_VERSION}
              </span>
              <span className="hidden rounded-md bg-sky-50 px-1.5 py-0.5 font-mono text-[11px] font-medium text-sky-700 ring-1 ring-inset ring-sky-600/20 sm:inline">
                crate {CRATE_VERSION}
              </span>
            </div>
            <p className="hidden text-xs text-slate-500 xl:block">
              {t.tagline}
            </p>
          </div>
        </div>

        {/* Navigation tabs */}
        <nav
          aria-label="Primary"
          className="order-3 flex w-full items-center gap-1 rounded-xl bg-slate-100/90 p-1 sm:order-2 sm:w-auto"
        >
          {tabs.map(({ id, label, icon: Icon }) => {
            const active = tab === id;
            return (
              <button
                key={id}
                type="button"
                onClick={() => onTab(id)}
                className={`flex flex-1 items-center justify-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-semibold transition sm:flex-none sm:text-sm ${
                  active
                    ? "bg-white text-teal-700 shadow-sm ring-1 ring-slate-900/5"
                    : "text-slate-600 hover:bg-white/60 hover:text-slate-900"
                }`}
              >
                <Icon className="h-4 w-4 shrink-0" />
                <span>{label}</span>
              </button>
            );
          })}
        </nav>

        {/* Actions */}
        <div className="order-2 flex items-center gap-1.5 sm:order-3">
          <button
            type="button"
            onClick={onToggleLang}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs font-semibold text-slate-700 transition hover:border-teal-300 hover:bg-teal-50/60 hover:text-teal-800"
            title="Switch language / สลับภาษา"
          >
            <Globe className="h-3.5 w-3.5 text-teal-600" />
            <span>{lang === "th" ? "EN" : "ไทย"}</span>
          </button>
          <a
            href="https://crates.io/crates/thai-tidy"
            target="_blank"
            rel="noreferrer"
            className="hidden items-center gap-1 rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs font-medium text-slate-700 transition hover:border-teal-300 hover:bg-teal-50/60 hover:text-teal-800 md:inline-flex"
          >
            <Package className="h-3.5 w-3.5 text-teal-600" />
            <span>crates.io</span>
            <ExternalLink className="h-3 w-3 text-slate-400" />
          </a>
          <a
            href="https://github.com/sirawitphaopha/thai-tidy"
            target="_blank"
            rel="noreferrer"
            className="inline-flex items-center gap-1 rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs font-medium text-slate-700 transition hover:border-teal-300 hover:bg-teal-50/60 hover:text-teal-800"
          >
            <span>GitHub</span>
            <ExternalLink className="h-3 w-3 text-slate-400" />
          </a>
        </div>
      </div>
    </header>
  );
}
