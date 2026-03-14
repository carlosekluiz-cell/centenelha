"use client";

import React, { useState } from "react";
import Link from "next/link";
import { usePathname } from "next/navigation";
import {
  Zap,
  BarChart3,
  TrendingUp,
  Building2,
  Sun,
  DollarSign,
  Gauge,
  Calculator,
  ArrowRightLeft,
  ChevronLeft,
  ChevronRight,
  ChevronDown,
  ChevronUp,
  Flame,
} from "lucide-react";
import { classNames } from "@/lib/format";

interface NavItem {
  href: string;
  label: string;
  icon: React.ComponentType<{ className?: string }>;
}

const NAV_GROUPS: Array<{ title: string; items: NavItem[] }> = [
  {
    title: "Principal",
    items: [
      { href: "/", label: "Painel Geral", icon: Gauge },
      { href: "/generation", label: "Geracao", icon: Zap },
      { href: "/prices", label: "Precos PLD", icon: DollarSign },
      { href: "/plants", label: "Usinas", icon: Flame },
    ],
  },
  {
    title: "Inteligencia",
    items: [
      { href: "/dg", label: "Geracao Distribuida", icon: Sun },
      { href: "/concessions", label: "Concessionarias", icon: Building2 },
      { href: "/tariffs", label: "Tarifas", icon: BarChart3 },
    ],
  },
  {
    title: "Ferramentas",
    items: [
      { href: "/reservoirs", label: "Reservatorios", icon: TrendingUp },
      { href: "/payback", label: "Calculadora Payback", icon: Calculator },
      { href: "/migration", label: "Migracao ACL", icon: ArrowRightLeft },
    ],
  },
];

interface SidebarProps {
  collapsed: boolean;
  onToggle: () => void;
}

export default function Sidebar({ collapsed, onToggle }: SidebarProps) {
  const pathname = usePathname();
  const [expandedGroups, setExpandedGroups] = useState<Set<string>>(
    new Set(["Principal", "Inteligencia", "Ferramentas"])
  );

  const toggleGroup = (title: string) => {
    setExpandedGroups((prev) => {
      const newSet = new Set(prev);
      if (newSet.has(title)) newSet.delete(title);
      else newSet.add(title);
      return newSet;
    });
  };

  const isItemActive = (href: string) => {
    if (href === "/") return pathname === "/";
    return pathname.startsWith(href);
  };

  return (
    <aside
      className={classNames(
        "fixed left-0 top-0 h-screen flex flex-col z-50 transition-all duration-300 ease-in-out",
        "bg-gradient-to-b from-stone-900 via-primary-900 to-primary-800",
        collapsed ? "w-16" : "w-64"
      )}
    >
      {/* Energy-themed gradient overlay */}
      <div className="absolute inset-0 sidebar-energy-overlay pointer-events-none" />

      <div className="relative flex flex-col h-full z-10">
        {/* Logo */}
        <div className="flex items-center gap-3 px-4 py-5">
          <div className="relative flex-shrink-0">
            <div className="w-8 h-8 rounded-lg bg-gradient-to-br from-primary-400 to-primary-600 flex items-center justify-center shadow-lg shadow-primary-600/30">
              <Flame className="w-5 h-5 text-white" />
            </div>
          </div>
          {!collapsed && (
            <div className="flex flex-col">
              <span className="text-base font-bold tracking-tight text-white">CENTELHA</span>
              <span className="text-[10px] font-medium text-primary-300/70 tracking-widest uppercase">
                Energia
              </span>
            </div>
          )}
        </div>
        <div className="mx-4 h-px bg-gradient-to-r from-transparent via-primary-400/40 to-transparent" />

        {/* Navigation */}
        <nav className="flex-1 pt-4 pb-2 overflow-y-auto">
          {NAV_GROUPS.map((group, groupIndex) => {
            const isExpanded = expandedGroups.has(group.title);
            return (
              <div key={group.title} className="mb-1">
                {!collapsed && (
                  <>
                    {groupIndex > 0 && (
                      <div className="mx-4 mt-2 mb-3 h-px bg-gradient-to-r from-transparent via-white/[0.08] to-transparent" />
                    )}
                    <button
                      onClick={() => toggleGroup(group.title)}
                      className="flex items-center justify-between w-full px-4 py-2 text-[11px] font-semibold text-stone-400 hover:text-stone-200 uppercase tracking-wider transition-colors duration-200"
                    >
                      <span>{group.title}</span>
                      {isExpanded ? <ChevronUp className="w-3.5 h-3.5" /> : <ChevronDown className="w-3.5 h-3.5" />}
                    </button>
                  </>
                )}

                <div className={classNames(
                  "space-y-0.5",
                  collapsed ? "mt-1" : isExpanded ? "mt-0.5" : "hidden"
                )}>
                  {group.items.map((item) => {
                    const active = isItemActive(item.href);
                    return (
                      <Link
                        key={item.href}
                        href={item.href}
                        className={classNames(
                          "flex items-center gap-3 px-3 py-2.5 mx-2 rounded-lg transition-all duration-200 group relative nav-item-glow",
                          active
                            ? "bg-white/10 text-white shadow-lg shadow-black/10 backdrop-blur-sm"
                            : "text-stone-300 hover:bg-white/[0.07] hover:text-white"
                        )}
                        title={collapsed ? item.label : undefined}
                      >
                        {active && (
                          <span className="absolute left-0 top-1/2 -translate-y-1/2 w-[3px] h-5 rounded-r-full bg-primary-400" />
                        )}
                        <item.icon
                          className={classNames(
                            "w-5 h-5 flex-shrink-0 transition-colors",
                            active ? "text-primary-300" : "text-stone-400 group-hover:text-primary-300"
                          )}
                        />
                        {!collapsed && <span className="text-sm font-medium">{item.label}</span>}
                      </Link>
                    );
                  })}
                </div>
              </div>
            );
          })}
        </nav>

        {/* Collapse toggle */}
        <div className="mx-3 mb-3 rounded-xl bg-white/[0.06] backdrop-blur-md border border-white/[0.08] p-2.5">
          <button
            onClick={onToggle}
            className={classNames(
              "w-full flex items-center justify-center py-1.5 rounded-lg transition-all duration-200",
              "text-stone-400 hover:text-white hover:bg-white/10"
            )}
          >
            {collapsed ? <ChevronRight className="w-4 h-4" /> : <ChevronLeft className="w-4 h-4" />}
          </button>
        </div>
      </div>
    </aside>
  );
}
