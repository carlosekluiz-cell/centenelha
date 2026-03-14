"use client";

import React, { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import PageHeader from "@/components/PageHeader";
import { StatCard } from "@/components/StatCard";
import { SkeletonTable } from "@/components/ui/Skeleton";
import { Sun, TrendingUp, MapPin, Award } from "lucide-react";
import PaginationControls from "@/components/PaginationControls";
import * as api from "@/lib/api";
import { formatNumber, formatPercent, scoreBgColor, classNames } from "@/lib/format";

const STATES = ["", "AC", "AL", "AM", "AP", "BA", "CE", "DF", "ES", "GO", "MA", "MG", "MS", "MT", "PA", "PB", "PE", "PI", "PR", "RJ", "RN", "RO", "RR", "RS", "SC", "SE", "SP", "TO"];
const PER_PAGE_OPTIONS = [25, 50, 100];

export default function DgPage() {
  const [minScore, setMinScore] = useState(0);
  const [stateFilter, setStateFilter] = useState("");
  const [page, setPage] = useState(1);
  const [perPage, setPerPage] = useState(50);

  const { data, isLoading } = useQuery({
    queryKey: ["dg-municipalities", minScore, stateFilter, page, perPage],
    queryFn: () => api.getDgMunicipalities({
      per_page: perPage,
      page,
      min_score: minScore || undefined,
      state: stateFilter || undefined,
    }),
  });

  const { data: opportunities } = useQuery({
    queryKey: ["dg-opportunities"],
    queryFn: () => api.getDgOpportunities({ per_page: 1 }),
  });

  const rows = data?.data || [];
  const total = data?.total || 0;
  const totalPages = Math.ceil(total / perPage);

  return (
    <div className="space-y-6">
      <PageHeader
        icon={<Sun className="w-6 h-6" />}
        title="Geracao Distribuida"
        subtitle="Inteligencia de mercado GD por municipio"
        badges={[
          { label: "Municipios", value: formatNumber(total) },
          { label: "Oportunidades", value: formatNumber(opportunities?.total || 0) },
        ]}
      />

      {/* Stats */}
      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
        <StatCard label="Total Municipios" value={formatNumber(total)} icon={<MapPin className="w-5 h-5" />} accentColor="primary" />
        <StatCard label="Oportunidades (60+)" value={formatNumber(opportunities?.total || 0)} icon={<Award className="w-5 h-5" />} accentColor="success" />
        <StatCard
          label="Maior Score"
          value={rows.length > 0 ? String(rows[0].opportunity_score || "-") : "-"}
          sub={rows.length > 0 ? `${rows[0].municipality_name || ""} - ${rows[0].state_abbr || ""}` : ""}
          icon={<TrendingUp className="w-5 h-5" />}
          accentColor="warning"
        />
        <StatCard
          label="Payback Medio"
          value={rows.length > 0 ? `${(rows.reduce((s, r) => s + (r.simple_payback_years || 0), 0) / rows.length).toFixed(1)} anos` : "-"}
          icon={<Sun className="w-5 h-5" />}
          accentColor="danger"
        />
      </div>

      {/* Filters */}
      <div className="flex flex-wrap items-center gap-4">
        <div className="flex items-center gap-2">
          <label className="text-sm font-medium text-stone-700">Score minimo:</label>
          <input
            type="range"
            min={0}
            max={100}
            value={minScore}
            onChange={(e) => { setMinScore(Number(e.target.value)); setPage(1); }}
            className="w-48 accent-primary-600"
          />
          <span className="text-sm font-bold text-primary-600 w-8">{minScore}</span>
        </div>
        <div className="flex items-center gap-2">
          <label className="text-sm font-medium text-stone-700">Estado:</label>
          <select
            value={stateFilter}
            onChange={(e) => { setStateFilter(e.target.value); setPage(1); }}
            className="px-3 py-2 rounded-lg border border-stone-200 text-sm bg-white focus:ring-2 focus:ring-primary-500/30 focus:border-primary-300"
          >
            <option value="">Todos</option>
            {STATES.filter(Boolean).map(s => (
              <option key={s} value={s}>{s}</option>
            ))}
          </select>
        </div>
        <div className="flex items-center gap-2 ml-auto">
          <label className="text-sm font-medium text-stone-700">Por pagina:</label>
          <select
            value={perPage}
            onChange={(e) => { setPerPage(Number(e.target.value)); setPage(1); }}
            className="px-3 py-2 rounded-lg border border-stone-200 text-sm bg-white focus:ring-2 focus:ring-primary-500/30 focus:border-primary-300"
          >
            {PER_PAGE_OPTIONS.map(n => (
              <option key={n} value={n}>{n}</option>
            ))}
          </select>
        </div>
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
                  <th>Municipio</th>
                  <th>UF</th>
                  <th>Instalacoes</th>
                  <th>Capacidade kW</th>
                  <th>Penetracao</th>
                  <th>Crescimento MoM</th>
                  <th>Payback</th>
                  <th>Saturacao</th>
                  <th>Setor</th>
                  <th>Competicao</th>
                  <th>Score</th>
                </tr>
              </thead>
              <tbody>
                {rows.map((row, i) => (
                  <tr key={i}>
                    <td className="font-medium">{row.municipality_name || `Municipio ${row.municipality_id}`}</td>
                    <td>{row.state_abbr || "-"}</td>
                    <td>{formatNumber(row.installations_total)}</td>
                    <td>{formatNumber(row.capacity_total_kw)}</td>
                    <td>{formatPercent(row.penetration_pct)}</td>
                    <td>{formatPercent(row.growth_rate_mom)}</td>
                    <td>{row.simple_payback_years ? `${row.simple_payback_years} a` : "-"}</td>
                    <td>{formatPercent(row.market_saturation_pct)}</td>
                    <td>
                      <div className="text-xs space-y-0.5">
                        {row.residential_pct ? <div>Res: {formatPercent(row.residential_pct)}</div> : null}
                        {row.commercial_pct ? <div>Com: {formatPercent(row.commercial_pct)}</div> : null}
                        {row.industrial_pct ? <div>Ind: {formatPercent(row.industrial_pct)}</div> : null}
                        {row.rural_pct ? <div>Rur: {formatPercent(row.rural_pct)}</div> : null}
                      </div>
                    </td>
                    <td>
                      {row.competition_density !== null && row.competition_density !== undefined ? (
                        <span className={classNames(
                          "px-2 py-0.5 rounded-full text-xs font-medium",
                          row.competition_density > 5 ? "bg-red-100 text-red-700" :
                          row.competition_density > 2 ? "bg-yellow-100 text-yellow-700" :
                          "bg-green-100 text-green-700"
                        )}>
                          {row.competition_density > 5 ? "Alta" : row.competition_density > 2 ? "Media" : "Baixa"}
                        </span>
                      ) : "-"}
                    </td>
                    <td>
                      <span className={classNames("px-2.5 py-1 rounded-full text-xs font-bold", scoreBgColor(row.opportunity_score || 0))}>
                        {row.opportunity_score || 0}
                      </span>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          ) : (
            <div className="text-center py-12 text-stone-500">
              <Sun className="w-12 h-12 mx-auto mb-3 text-stone-300" />
              <p>Sem dados de GD. Execute compute-dg-intelligence primeiro.</p>
            </div>
          )}
        </div>
        <PaginationControls
          page={page}
          totalPages={totalPages}
          total={total}
          label="municipios"
          onPageChange={setPage}
        />
      </div>
    </div>
  );
}
