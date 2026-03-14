"use client";
import React from "react";

const SUBSYSTEMS = [
  { key: "SE", label: "Sudeste/CO" },
  { key: "S", label: "Sul" },
  { key: "NE", label: "Nordeste" },
  { key: "N", label: "Norte" },
];

interface Props {
  value: string;
  onChange: (value: string) => void;
  includeAll?: boolean;
}

export default function SubsystemTabs({ value, onChange, includeAll }: Props) {
  const tabs = includeAll ? [{ key: "", label: "Todos" }, ...SUBSYSTEMS] : SUBSYSTEMS;

  return (
    <div className="flex gap-2 flex-wrap">
      {tabs.map((s) => (
        <button
          key={s.key}
          onClick={() => onChange(s.key)}
          className={`px-4 py-2 rounded-lg text-sm font-medium transition-colors ${
            value === s.key
              ? "bg-primary-600 text-white"
              : "bg-white text-stone-600 hover:bg-stone-100 border border-stone-200"
          }`}
        >
          {s.label}
        </button>
      ))}
    </div>
  );
}
