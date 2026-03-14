"use client";

import React, { useState, useRef, useEffect } from "react";
import { usePathname } from "next/navigation";
import { Sun, Moon, Monitor, ChevronRight } from "lucide-react";
import { useTheme } from "@/contexts/ThemeContext";
import { classNames } from "@/lib/format";

const BREADCRUMB_MAP: Record<string, { label: string; parent?: string }> = {
  "/": { label: "Painel Geral" },
  "/generation": { label: "Geracao de Energia", parent: "Dados" },
  "/prices": { label: "Precos PLD", parent: "Dados" },
  "/dg": { label: "Geracao Distribuida", parent: "Inteligencia" },
  "/concessions": { label: "Concessionarias", parent: "Inteligencia" },
  "/tariffs": { label: "Tarifas", parent: "Inteligencia" },
  "/reservoirs": { label: "Reservatorios", parent: "Ferramentas" },
  "/payback": { label: "Calculadora Payback", parent: "Ferramentas" },
  "/migration": { label: "Migracao ACL", parent: "Ferramentas" },
};

interface HeaderProps {
  onMobileMenuToggle?: () => void;
  showMobileMenu?: boolean;
}

export default function Header({ onMobileMenuToggle, showMobileMenu }: HeaderProps) {
  const { theme, setTheme, effectiveTheme } = useTheme();
  const pathname = usePathname();
  const [showThemeMenu, setShowThemeMenu] = useState(false);
  const themeMenuRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const handleClickOutside = (event: MouseEvent) => {
      if (themeMenuRef.current && !themeMenuRef.current.contains(event.target as Node)) {
        setShowThemeMenu(false);
      }
    };
    document.addEventListener("mousedown", handleClickOutside);
    return () => document.removeEventListener("mousedown", handleClickOutside);
  }, []);

  const basePath = "/" + (pathname.split("/")[1] || "");
  const pageInfo = BREADCRUMB_MAP[basePath] || { label: "CENTELHA" };

  return (
    <header className="h-16 bg-white/80 backdrop-blur-xl border-b border-stone-200/60 flex items-center justify-between px-4 sm:px-6 sticky top-0 z-40 shadow-[0_1px_3px_rgba(0,0,0,0.04)]">
      {/* Left side */}
      <div className="flex items-center gap-3 flex-1 min-w-0">
        {onMobileMenuToggle && (
          <button
            onClick={onMobileMenuToggle}
            className="lg:hidden p-2 rounded-lg hover:bg-stone-100 transition-colors"
            aria-label="Toggle menu"
          >
            <svg className="w-6 h-6" fill="none" strokeLinecap="round" strokeLinejoin="round" strokeWidth="2" viewBox="0 0 24 24" stroke="currentColor">
              {showMobileMenu ? <path d="M6 18L18 6M6 6l12 12" /> : <path d="M4 6h16M4 12h16M4 18h16" />}
            </svg>
          </button>
        )}

        <div className="hidden sm:flex flex-col min-w-0">
          {pageInfo.parent && (
            <div className="flex items-center gap-1 text-[11px] text-stone-400 font-medium">
              <span>{pageInfo.parent}</span>
              <ChevronRight className="w-3 h-3" />
              <span className="text-stone-500">{pageInfo.label}</span>
            </div>
          )}
          <h1 className={classNames("text-lg font-semibold text-stone-900 truncate", !pageInfo.parent && "mt-0")}>
            {pageInfo.label}
          </h1>
        </div>
      </div>

      {/* Right side */}
      <div className="flex items-center gap-2">
        <div className="relative" ref={themeMenuRef}>
          <button
            onClick={() => setShowThemeMenu(!showThemeMenu)}
            className="p-2 rounded-lg text-stone-500 hover:text-stone-700 hover:bg-stone-100 transition-all duration-200"
          >
            {effectiveTheme === "dark" ? <Moon className="w-[18px] h-[18px]" /> : <Sun className="w-[18px] h-[18px]" />}
          </button>

          {showThemeMenu && (
            <div className="absolute right-0 top-full mt-2 w-40 bg-white/95 backdrop-blur-lg rounded-xl shadow-lg border border-stone-200/60 py-1.5 z-50">
              {(["light", "dark", "system"] as const).map((t) => (
                <button
                  key={t}
                  onClick={() => { setTheme(t); setShowThemeMenu(false); }}
                  className={classNames(
                    "w-full px-3 py-2 text-left text-sm flex items-center gap-2 hover:bg-stone-50 rounded-lg mx-auto transition-colors",
                    theme === t ? "text-primary-600 font-medium" : "text-stone-700"
                  )}
                >
                  {t === "light" && <Sun className="w-4 h-4" />}
                  {t === "dark" && <Moon className="w-4 h-4" />}
                  {t === "system" && <Monitor className="w-4 h-4" />}
                  {t === "light" ? "Claro" : t === "dark" ? "Escuro" : "Sistema"}
                </button>
              ))}
            </div>
          )}
        </div>
      </div>
    </header>
  );
}
