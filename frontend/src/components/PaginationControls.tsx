"use client";
import React from "react";
import { formatNumber } from "@/lib/format";

interface Props {
  page: number;
  totalPages: number;
  total: number;
  label?: string;
  onPageChange: (page: number) => void;
}

export default function PaginationControls({ page, totalPages, total, label = "registros", onPageChange }: Props) {
  if (totalPages <= 1) return null;

  return (
    <div className="flex items-center justify-between px-6 py-3 border-t border-stone-200">
      <button
        onClick={() => onPageChange(Math.max(1, page - 1))}
        disabled={page <= 1}
        className="px-3 py-1.5 text-sm font-medium rounded-lg bg-stone-100 text-stone-600 hover:bg-stone-200 disabled:opacity-40"
      >
        Anterior
      </button>
      <span className="text-sm text-stone-500">
        Pagina {page} de {totalPages} ({formatNumber(total)} {label})
      </span>
      <button
        onClick={() => onPageChange(Math.min(totalPages, page + 1))}
        disabled={page >= totalPages}
        className="px-3 py-1.5 text-sm font-medium rounded-lg bg-stone-100 text-stone-600 hover:bg-stone-200 disabled:opacity-40"
      >
        Proxima
      </button>
    </div>
  );
}
