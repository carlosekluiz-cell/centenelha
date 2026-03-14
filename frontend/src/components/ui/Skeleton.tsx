"use client";

import React from "react";

export function LoadingSpinner() {
  return (
    <div className="flex items-center justify-center">
      <div className="w-8 h-8 border-4 border-primary-200 border-t-primary-600 rounded-full animate-spin" />
    </div>
  );
}

export function SkeletonStatCard() {
  return (
    <div className="card p-5 border-l-[3px] border-l-gray-200">
      <div className="flex items-start justify-between gap-3">
        <div className="flex-1">
          <div className="h-3 w-24 bg-gray-200 rounded animate-shimmer" />
          <div className="h-8 w-20 bg-gray-200 rounded mt-2 animate-shimmer" />
          <div className="h-3 w-16 bg-gray-200 rounded mt-2 animate-shimmer" />
        </div>
        <div className="w-11 h-11 bg-gray-200 rounded-xl animate-shimmer" />
      </div>
      <div className="sparkline-placeholder" />
    </div>
  );
}

export function SkeletonTable({ rows = 5 }: { rows?: number }) {
  return (
    <div className="space-y-3">
      {Array.from({ length: rows }).map((_, i) => (
        <div key={i} className="h-12 bg-gray-100 rounded-lg animate-shimmer" />
      ))}
    </div>
  );
}
