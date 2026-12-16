import { useState } from "react";
import { Calendar, CheckCircle2, Globe, Layers, Package } from "lucide-react";
import type { Dict } from "../i18n";

interface ChangelogViewProps {
  t: Dict;
}

type ChangelogFilter = "all" | "web" | "crate";

export function ChangelogView({ t }: ChangelogViewProps) {
  const [filter, setFilter] = useState<ChangelogFilter>("all");

  const entries = t.changelog.entries;
  const webCount = entries.filter((e) => e.kind === "web").length;
  const crateCount = entries.filter((e) => e.kind === "crate").length;
  const visible = filter === "all" ? entries : entries.filter((e) => e.kind === filter);

  const filters: { id: ChangelogFilter; label: string; count: number; icon: typeof Layers }[] = [
    { id: "all", label: t.changelog.filterAll, count: entries.length, icon: Layers },
    { id: "web", label: t.changelog.filterWeb, count: webCount, icon: Globe },
    { id: "crate", label: t.changelog.filterCrate, count: crateCount, icon: Package },
  ];

  return (
    <main className="mx-auto max-w-4xl px-4 py-8 sm:px-6">
      <div className="mb-8 flex flex-wrap items-end justify-between gap-4">
        <div>
          <h1 className="text-2xl font-bold tracking-tight text-slate-900">{t.changelog.title}</h1>
          <p className="mt-1 text-sm text-slate-600">{t.changelog.subtitle}</p>
        </div>

        {/* Web / Crate filter pills */}
        <div
          role="group"
          aria-label="Filter changelog"
          className="inline-flex items-center gap-1 rounded-xl border border-slate-200 bg-white p-1 shadow-xs"
        >
          {filters.map(({ id, label, count, icon: Icon }) => {
            const active = filter === id;
            const activeCls =
              id === "web"
                ? "bg-teal-600 text-white shadow-xs"
                : id === "crate"
                  ? "bg-sky-600 text-white shadow-xs"
                  : "bg-slate-800 text-white shadow-xs";
            return (
              <button
                key={id}
                type="button"
                onClick={() => setFilter(id)}
                className={`inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-semibold transition ${
                  active ? activeCls : "text-slate-600 hover:bg-slate-100 hover:text-slate-900"
                }`}
              >
                <Icon className="h-3.5 w-3.5" />
                <span>{label}</span>
                <span
                  className={`rounded-full px-1.5 py-0.2 font-mono text-[11px] ${
                    active ? "bg-white/20 text-white" : "bg-slate-100 text-slate-500"
                  }`}
                >
                  {count}
                </span>
              </button>
            );
          })}
        </div>
      </div>

      <div className="relative space-y-6 before:absolute before:left-4 before:top-2 before:h-[calc(100%-1rem)] before:w-0.5 before:bg-gradient-to-b before:from-teal-500 before:via-sky-300 before:to-slate-200">
        {visible.map((entry) => {
          const isWeb = entry.kind === "web";
          const isLatestWeb = isWeb && Boolean(entry.badge);
          const isLatestCrate = !isWeb && Boolean(entry.badge);
          return (
            <article key={entry.version} className="relative pl-12">
              <div
                className={`absolute left-1.5 top-2 flex h-5 w-5 items-center justify-center rounded-full ring-4 ring-slate-50 ${
                  isLatestWeb
                    ? "bg-teal-600 text-white"
                    : isWeb
                      ? "bg-teal-100 text-teal-700"
                      : isLatestCrate
                        ? "bg-sky-600 text-white"
                        : "bg-slate-300 text-slate-700"
                }`}
              >
                {isWeb ? <Globe className="h-3 w-3" /> : <Package className="h-3 w-3" />}
              </div>

              <div
                className={`rounded-2xl border bg-white p-5 shadow-sm transition ${
                  isWeb ? "border-teal-200/80 hover:border-teal-300" : "border-slate-200 hover:border-sky-200"
                }`}
              >
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div className="flex items-center gap-2">
                    {isWeb ? (
                      <Globe
                        className={`h-4 w-4 shrink-0 ${isLatestWeb ? "text-teal-600" : "text-teal-500/80"}`}
                      />
                    ) : (
                      <Package
                        className={`h-4 w-4 shrink-0 ${isLatestCrate ? "text-sky-600" : "text-slate-400"}`}
                      />
                    )}
                    <h2 className="font-mono text-base font-bold text-slate-900">{entry.version}</h2>
                    {entry.badge && (
                      <span
                        className={`rounded-full px-2.5 py-0.5 text-xs font-semibold ring-1 ring-inset ${
                          isWeb
                            ? "bg-teal-50 text-teal-700 ring-teal-600/20"
                            : "bg-sky-50 text-sky-700 ring-sky-600/20"
                        }`}
                      >
                        {entry.badge}
                      </span>
                    )}
                  </div>
                  <span className="inline-flex items-center gap-1 font-mono text-xs text-slate-500">
                    <Calendar className="h-3.5 w-3.5" />
                    {entry.date}
                  </span>
                </div>

                <ul className="mt-3 space-y-2 text-sm text-slate-700">
                  {entry.items.map((item, i) => (
                    <li key={i} className="flex items-start gap-2">
                      <CheckCircle2
                        className={`mt-0.5 h-4 w-4 shrink-0 ${isWeb ? "text-teal-600" : "text-sky-600"}`}
                      />
                      <span>{item}</span>
                    </li>
                  ))}
                </ul>
              </div>
            </article>
          );
        })}
      </div>
    </main>
  );
}
