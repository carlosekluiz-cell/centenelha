import React, { ReactNode } from "react";
import { classNames } from "@/lib/format";

interface Props {
  label: string;
  value: string;
  sub?: string;
  icon?: ReactNode;
  trend?: "up" | "down" | "neutral";
  accentColor?: "primary" | "success" | "warning" | "danger";
  className?: string;
}

const accentStyles = {
  primary: {
    border: "border-l-primary-500",
    iconBg: "from-primary-500 to-primary-400",
    iconText: "text-white",
  },
  success: {
    border: "border-l-success-500",
    iconBg: "from-success-500 to-emerald-400",
    iconText: "text-white",
  },
  warning: {
    border: "border-l-warning-500",
    iconBg: "from-warning-500 to-amber-400",
    iconText: "text-white",
  },
  danger: {
    border: "border-l-danger-500",
    iconBg: "from-danger-500 to-red-400",
    iconText: "text-white",
  },
};

function TrendArrow({ trend }: { trend: "up" | "down" | "neutral" }) {
  if (trend === "up") {
    return (
      <span className="trend-arrow-up inline-flex items-center" aria-label="Trending up">
        <svg width="14" height="14" viewBox="0 0 14 14" fill="none" className="mr-0.5">
          <path d="M7 2.5L11.5 8H2.5L7 2.5Z" fill="currentColor" />
        </svg>
      </span>
    );
  }
  if (trend === "down") {
    return (
      <span className="trend-arrow-down inline-flex items-center" aria-label="Trending down">
        <svg width="14" height="14" viewBox="0 0 14 14" fill="none" className="mr-0.5">
          <path d="M7 11.5L2.5 6H11.5L7 11.5Z" fill="currentColor" />
        </svg>
      </span>
    );
  }
  return (
    <span className="inline-flex items-center" aria-label="No change">
      <svg width="14" height="14" viewBox="0 0 14 14" fill="none" className="mr-0.5">
        <path d="M2.5 7H11.5" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
      </svg>
    </span>
  );
}

export function StatCard({ label, value, sub, icon, trend, accentColor = "primary", className }: Props) {
  const accent = accentStyles[accentColor];

  return (
    <div
      className={classNames(
        "card group relative p-5 border-l-[3px] cursor-default",
        accent.border,
        className
      )}
      style={{ transform: "translateY(0)" }}
      onMouseEnter={(e) => { (e.currentTarget as HTMLElement).style.transform = "translateY(-2px)"; }}
      onMouseLeave={(e) => { (e.currentTarget as HTMLElement).style.transform = "translateY(0)"; }}
    >
      <div className="flex items-start justify-between gap-3">
        <div className="flex-1 min-w-0">
          <p className="text-[0.7rem] font-semibold uppercase tracking-widest text-[var(--foreground-muted)]">
            {label}
          </p>
          <p className="mt-1.5 text-[1.75rem] leading-tight font-bold gradient-text truncate">
            {value}
          </p>
          {sub && (
            <p className={classNames(
              "mt-1.5 text-xs font-medium inline-flex items-center gap-0.5",
              trend === "up" ? "text-success-500" : trend === "down" ? "text-danger-500" : "text-[var(--foreground-subtle)]"
            )}>
              {trend && <TrendArrow trend={trend} />}
              {sub}
            </p>
          )}
        </div>
        {icon && (
          <div className={classNames(
            "w-11 h-11 rounded-xl bg-gradient-to-br flex items-center justify-center shrink-0",
            "shadow-sm group-hover:shadow-md transition-shadow duration-200",
            accent.iconBg, accent.iconText
          )}>
            {icon}
          </div>
        )}
      </div>
      <div className="sparkline-placeholder" />
    </div>
  );
}

export default StatCard;
