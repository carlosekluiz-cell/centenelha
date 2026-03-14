"use client";

import React, { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import PageHeader from "@/components/PageHeader";
import { StatCard } from "@/components/StatCard";
import { SkeletonStatCard, SkeletonTable } from "@/components/ui/Skeleton";
import { Zap, Wind, Sun, Flame, Droplets } from "lucide-react";
import PaginationControls from "@/components/PaginationControls";
import * as api from "@/lib/api";
import { formatNumber, classNames, toNumber } from "@/lib/format";

const FUEL_FILTERS = [
  { label: "Todas", value: "" },
  { label: "Hidrica", value: "HIDRICA" },
  { label: "Eolica", value: "EOLICA" },
  { label: "Solar", value: "SOLAR" },
  { label: "Termica", value: "TERMICA" },
  { label: "Nuclear", value: "NUCLEAR" },
  { label: "Biomassa", value: "BIOMASSA" },
  { label: "PCH", value: "PCH" },
];

const fuelIcon = (fuel: string | null) => {
  const f = (fuel || "").toUpperCase();
  if (f.includes("HIDRI") || f.includes("PCH") || f.includes("CGH")) return <Droplets className="w-4 h-4 text-blue-500" />;
  if (f.includes("EOLI") || f.includes("WIND")) return <Wind className="w-4 h-4 text-teal-500" />;
  if (f.includes("SOLAR") || f.includes("FOTO")) return <Sun className="w-4 h-4 text-yellow-500" />;
  if (f.includes("NUCL")) return <Zap className="w-4 h-4 text-purple-500" />;
  return <Flame className="w-4 h-4 text-orange-500" />;
};

const formatCapacity = (kw: number | null | undefined) => {
  const n = toNumber(kw);
  if (!n) return "-";
  if (n >= 1000000) return `${(n / 1000000).toFixed(1)} GW`;
  if (n >= 1000) return `${(n / 1000).toFixed(1)} MW`;
  return `${n.toFixed(0)} kW`;
};

export default function PlantsPage() {
  const [fuelType, setFuelType] = useState("");
  const [page, setPage] = useState(1);
  const perPage = 25;

  const { data, isLoading } = useQuery({
    queryKey: ["plants", fuelType, page],
    queryFn: () => api.getPlants({ per_page: perPage, page, fuel_type: fuelType || undefined }),
  });

  const { data: allPlants } = useQuery({
    queryKey: ["plants-all-summary"],
    queryFn: () => api.getPlants({ per_page: 1 }),
  });

  const rows = data?.data || [];
  const total = data?.total || 0;
  const totalPages = Math.ceil(total / perPage);

  return (
    <div className="space-y-6">
      <PageHeader
        icon={<Zap className="w-6 h-6" />}
        title="Usinas de Energia"
        subtitle="Parque gerador brasileiro — hidricas, eolicas, solares, termicas e mais"
        badges={[
          { label: "Total", value: formatNumber(allPlants?.total || 0) },
          { label: "Exibindo", value: formatNumber(total) },
        ]}
      />

      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
        {isLoading ? (
          <>
            <SkeletonStatCard />
            <SkeletonStatCard />
            <SkeletonStatCard />
            <SkeletonStatCard />
          </>
        ) : (
          <>
            <StatCard label="Total Usinas" value={formatNumber(allPlants?.total || 0)} icon={<Zap className="w-5 h-5" />} accentColor="primary" />
            <StatCard label="Exibindo" value={formatNumber(total)} icon={<Zap className="w-5 h-5" />} accentColor="success" />
            <StatCard label="Maior Usina" value={rows.length > 0 ? rows[0].name || "-" : "-"} sub={rows.length > 0 ? formatCapacity(rows[0].capacity_kw) : ""} icon={<Zap className="w-5 h-5" />} accentColor="warning" />
            <StatCard label="Pagina" value={`${page}/${totalPages || 1}`} icon={<Zap className="w-5 h-5" />} accentColor="danger" />
          </>
        )}
      </div>

      {/* Fuel type filter */}
      <div className="flex flex-wrap gap-2">
        {FUEL_FILTERS.map((f) => (
          <button
            key={f.value}
            onClick={() => { setFuelType(f.value); setPage(1); }}
            className={classNames(
              "px-3 py-1.5 rounded-lg text-sm font-medium transition-colors",
              fuelType === f.value
                ? "bg-primary-600 text-white"
                : "bg-stone-100 text-stone-600 hover:bg-stone-200"
            )}
          >
            {f.label}
          </button>
        ))}
      </div>

      {/* Table */}
      <div className="card overflow-hidden">
        <div className="overflow-x-auto">
          {isLoading ? (
            <div className="p-6"><SkeletonTable rows={10} /></div>
          ) : rows.length > 0 ? (
            <table className="table-default">
              <thead>
                <tr>
                  <th>Tipo</th>
                  <th>Nome</th>
                  <th>Codigo ANEEL</th>
                  <th>Combustivel</th>
                  <th>Capacidade</th>
                  <th>Status</th>
                  <th>Comissionamento</th>
                  <th>Proprietario</th>
                </tr>
              </thead>
              <tbody>
                {rows.map((row) => (
                  <tr key={row.id}>
                    <td>{fuelIcon(row.fuel_type)}</td>
                    <td className="font-medium">{row.name || "-"}</td>
                    <td className="text-xs font-mono text-stone-500">{row.aneel_code}</td>
                    <td>{row.fuel_type || "-"}</td>
                    <td className="font-medium">{formatCapacity(row.capacity_kw)}</td>
                    <td>
                      <span className={classNames(
                        "px-2 py-0.5 rounded-full text-xs font-medium",
                        (row.status || "").includes("Opera") ? "bg-green-100 text-green-700" : "bg-stone-100 text-stone-600"
                      )}>
                        {row.status || "-"}
                      </span>
                    </td>
                    <td className="text-sm text-stone-600">{row.commissioning_date?.slice(0, 10) || "-"}</td>
                    <td className="text-sm text-stone-600 max-w-[200px] truncate">{row.owner || "-"}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          ) : (
            <div className="text-center py-12 text-stone-500">
              <Zap className="w-12 h-12 mx-auto mb-3 text-stone-300" />
              <p>Nenhuma usina encontrada para o filtro selecionado.</p>
            </div>
          )}
        </div>

        <PaginationControls
          page={page}
          totalPages={totalPages}
          total={total}
          label="usinas"
          onPageChange={setPage}
        />
      </div>
    </div>
  );
}
