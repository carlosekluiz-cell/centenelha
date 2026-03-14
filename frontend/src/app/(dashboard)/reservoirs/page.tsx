"use client";

import React, { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import PageHeader from "@/components/PageHeader";
import { StatCard } from "@/components/StatCard";
import { SkeletonTable } from "@/components/ui/Skeleton";
import { TrendingUp, Database, Droplets } from "lucide-react";
import SubsystemTabs from "@/components/SubsystemTabs";
import * as api from "@/lib/api";
import { formatNumber, formatPercent, toNumber, classNames } from "@/lib/format";
import { LineChart, Line, XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer } from "recharts";

function levelColor(pct: number): string {
  if (pct >= 60) return "bg-green-500";
  if (pct >= 30) return "bg-yellow-500";
  return "bg-red-500";
}

function levelTextColor(pct: number): string {
  if (pct >= 60) return "text-green-700";
  if (pct >= 30) return "text-yellow-700";
  return "text-red-700";
}

export default function ReservoirsPage() {
  const [subsystem, setSubsystem] = useState("");
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [basinFilter, setBasinFilter] = useState("");

  const { data, isLoading } = useQuery({
    queryKey: ["reservoirs-all"],
    queryFn: () => api.getReservoirs({ per_page: 200 }),
  });

  const { data: levelsData, isLoading: levelsLoading } = useQuery({
    queryKey: ["reservoir-levels", selectedId],
    queryFn: () => api.getReservoirLevels({ reservoir_id: selectedId!, per_page: 100 }),
    enabled: selectedId !== null,
  });

  const allRows = data?.data || [];
  const basins = Array.from(new Set(allRows.map(r => r.basin).filter(Boolean))) as string[];

  const rows = allRows.filter(r => {
    if (subsystem && r.subsystem !== subsystem) return false;
    if (basinFilter && r.basin !== basinFilter) return false;
    return true;
  });

  const levels = levelsData?.data || [];
  const chartData = levels.map(l => ({
    ts: l.ts?.slice(0, 10),
    "Energia Armazenada (%)": toNumber(l.stored_energy_pct),
  }));

  // Compute average stored energy from latest levels
  const latestLevels = levels.length > 0 ? levels : [];
  const avgStored = latestLevels.length > 0
    ? latestLevels.reduce((s, l) => s + toNumber(l.stored_energy_pct), 0) / latestLevels.length
    : 0;

  const totalVolume = allRows.reduce((s, r) => s + toNumber(r.useful_volume_hm3), 0);

  return (
    <div className="space-y-6">
      <PageHeader
        icon={<Droplets className="w-6 h-6" />}
        title="Reservatorios"
        subtitle="Niveis de armazenamento dos reservatorios hidreletricos"
        badges={[
          { label: "Total", value: formatNumber(data?.total || 0) },
          { label: "Exibindo", value: formatNumber(rows.length) },
        ]}
      />

      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
        <StatCard label="Total Reservatorios" value={formatNumber(data?.total || 0)} icon={<Database className="w-5 h-5" />} accentColor="primary" />
        <StatCard label="Subsistemas" value={formatNumber(new Set(allRows.map(r => r.subsystem).filter(Boolean)).size)} icon={<TrendingUp className="w-5 h-5" />} accentColor="success" />
        <StatCard label="Bacias" value={formatNumber(basins.length)} icon={<Droplets className="w-5 h-5" />} accentColor="warning" />
        <StatCard label="Volume Util Total" value={`${(totalVolume / 1000).toFixed(1)} mil hm3`} icon={<Database className="w-5 h-5" />} accentColor="danger" />
      </div>

      {/* Filters */}
      <div className="flex flex-wrap items-center gap-4">
        <SubsystemTabs value={subsystem} onChange={setSubsystem} includeAll />
        <div className="ml-auto">
          <select
            value={basinFilter}
            onChange={(e) => setBasinFilter(e.target.value)}
            className="px-3 py-2 rounded-lg border border-stone-200 text-sm bg-white focus:ring-2 focus:ring-primary-500/30 focus:border-primary-300"
          >
            <option value="">Todas as bacias</option>
            {basins.sort().map(b => (
              <option key={b} value={b}>{b}</option>
            ))}
          </select>
        </div>
      </div>

      {/* Level chart for selected reservoir */}
      {selectedId !== null && (
        <div className="card p-6">
          <h3 className="text-lg font-semibold text-stone-900 mb-4">
            Nivel de Armazenamento — {allRows.find(r => r.id === selectedId)?.name || `#${selectedId}`}
          </h3>
          {levelsLoading ? (
            <SkeletonTable rows={3} />
          ) : chartData.length > 0 ? (
            <>
              <ResponsiveContainer width="100%" height={300}>
                <LineChart data={chartData}>
                  <CartesianGrid strokeDasharray="3 3" stroke="#e7e5e4" />
                  <XAxis dataKey="ts" tick={{ fontSize: 11 }} />
                  <YAxis domain={[0, 100]} tick={{ fontSize: 11 }} />
                  <Tooltip />
                  <Line type="monotone" dataKey="Energia Armazenada (%)" stroke="#0ea5e9" strokeWidth={2} dot={false} />
                </LineChart>
              </ResponsiveContainer>
              {avgStored > 0 && (
                <p className="text-sm text-stone-500 mt-2">
                  Media no periodo: <span className={classNames("font-bold", levelTextColor(avgStored))}>{formatPercent(avgStored)}</span>
                </p>
              )}
            </>
          ) : (
            <p className="text-center py-8 text-stone-500">Sem dados de nivel para este reservatorio.</p>
          )}
        </div>
      )}

      {/* Table */}
      <div className="card overflow-hidden">
        <div className="overflow-x-auto">
          {isLoading ? (
            <div className="p-6"><SkeletonTable rows={10} /></div>
          ) : rows.length > 0 ? (
            <table className="table-default">
              <thead>
                <tr>
                  <th>Nome</th>
                  <th>Subsistema</th>
                  <th>Bacia</th>
                  <th>Volume Util (hm3)</th>
                  <th>Armazenamento Max (MW.mes)</th>
                  <th>Acao</th>
                </tr>
              </thead>
              <tbody>
                {rows.map((row) => (
                  <tr
                    key={row.id}
                    className={classNames("cursor-pointer hover:bg-stone-50", selectedId === row.id && "bg-primary-50")}
                    onClick={() => setSelectedId(selectedId === row.id ? null : row.id)}
                  >
                    <td className="font-medium">{row.name || "-"}</td>
                    <td>{row.subsystem || "-"}</td>
                    <td>{row.basin || "-"}</td>
                    <td>{formatNumber(Math.round(toNumber(row.useful_volume_hm3)))}</td>
                    <td>{formatNumber(Math.round(toNumber(row.max_storage_mwmonth)))}</td>
                    <td>
                      <button
                        className={classNames(
                          "px-3 py-1 text-xs font-medium rounded-lg transition-colors",
                          selectedId === row.id
                            ? "bg-primary-600 text-white"
                            : "bg-stone-100 text-stone-600 hover:bg-stone-200"
                        )}
                        onClick={(e) => { e.stopPropagation(); setSelectedId(selectedId === row.id ? null : row.id); }}
                      >
                        {selectedId === row.id ? "Selecionado" : "Ver Niveis"}
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          ) : (
            <div className="text-center py-12 text-stone-500">
              <Droplets className="w-12 h-12 mx-auto mb-3 text-stone-300" />
              <p>Sem reservatorios cadastrados. Execute a ingestao ONS primeiro.</p>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
