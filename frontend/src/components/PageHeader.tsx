"use client";
import React, { ReactNode } from "react";

interface PageHeaderProps {
  icon: ReactNode;
  title: string;
  subtitle?: string;
  actions?: ReactNode;
  badges?: { label: string; value: string }[];
}

export default function PageHeader({ icon, title, subtitle, actions, badges }: PageHeaderProps) {
  return (
    <div className="relative overflow-hidden rounded-2xl bg-gradient-to-r from-stone-900 via-primary-800 to-primary-600 p-6 sm:p-8 mb-6">
      {/* Decorative elements */}
      <div className="absolute top-0 right-0 w-96 h-96 bg-white/5 rounded-full -translate-y-1/2 translate-x-1/3" />
      <div className="absolute bottom-0 left-0 w-64 h-64 bg-white/5 rounded-full translate-y-1/2 -translate-x-1/4" />
      {/* Lightning bolt pattern */}
      <svg className="absolute bottom-0 left-0 right-0 h-16 text-white/5" viewBox="0 0 1440 64" preserveAspectRatio="none">
        <path d="M0,32 C360,0 720,64 1080,32 C1260,16 1350,48 1440,32 L1440,64 L0,64 Z" fill="currentColor" />
      </svg>

      <div className="relative flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
        <div className="flex items-center gap-4">
          <div className="w-12 h-12 rounded-xl bg-white/10 backdrop-blur-sm flex items-center justify-center text-white border border-white/20">
            {icon}
          </div>
          <div>
            <h1 className="text-2xl font-bold text-white tracking-tight">{title}</h1>
            {subtitle && <p className="text-sm text-white/60 mt-0.5">{subtitle}</p>}
          </div>
        </div>
        {actions && <div className="flex gap-2">{actions}</div>}
      </div>

      {badges && badges.length > 0 && (
        <div className="relative flex gap-3 mt-4 flex-wrap">
          {badges.map((b, i) => (
            <span key={i} className="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-white/10 backdrop-blur-sm text-xs font-medium text-white border border-white/10">
              <span className="text-white/60">{b.label}:</span>
              <span className="font-semibold">{b.value}</span>
            </span>
          ))}
        </div>
      )}
    </div>
  );
}
