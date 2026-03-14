"use client";

import React, { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import PageHeader from "@/components/PageHeader";
import { StatCard } from "@/components/StatCard";
import { SkeletonStatCard, SkeletonTable } from "@/components/ui/Skeleton";
import { Building2, Users, MapPin, Shield, ChevronDown, ChevronRight, AlertTriangle, CheckCircle, XCircle, Sun, TrendingUp } from "lucide-react";
import * as api from "@/lib/api";
import { formatNumber, formatPercent, scoreBgColor, classNames, toNumber } from "@/lib/format";

const STATES = ["", "AC", "AL", "AM", "AP", "BA", "CE", "DF", "ES", "GO", "MA", "MG", "MS", "MT", "PA", "PB", "PE", "PI", "PR", "RJ", "RN", "RO", "RR", "RS", "SC", "SE", "SP", "TO"];

export default function ConcessionsPage() {
  const [stateFilter, setStateFilter] = useState("");
  const [expandedId, setExpandedId] = useState<number | null>(null);

  const { data, isLoading } = useQuery({
    queryKey: ["concessions-all"],
    queryFn: () => api.getConcessions({ per_page: 100 }),
  });

  const { data: healthData, isLoading: healthLoading } = useQuery({
    queryKey: ["concession-health", expandedId],
    queryFn: () => api.getConcessionHealth(expandedId!),
    enabled: expandedId !== null,
  });

  const allRows = data?.data || [];
  const rows = stateFilter
    ? allRows.filter(r => (r.states || []).includes(stateFilter))
    : allRows;

  const totalConsumers = allRows.reduce((s, r) => s + (r.consumers_total || 0), 0);
  const totalNetworkKm = allRows.reduce((s, r) => s + toNumber(r.network_km), 0);
  const statesCount = new Set(allRows.flatMap(r => r.states || []).filter(Boolean)).size;

  const health = expandedId !== null ? healthData?.data : null;

  return (
    <div className="space-y-6">
      <PageHeader
        icon={<Building2 className="w-6 h-6" />}
        title="Concessionarias"
        subtitle="Distribuidoras de energia eletrica do Brasil"
        badges={[
          { label: "Total", value: formatNumber(data?.total || 0) },
          { label: "Exibindo", value: formatNumber(rows.length) },
        ]}
      />

      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
        <StatCard label="Total Concessionarias" value={formatNumber(data?.total || 0)} icon={<Building2 className="w-5 h-5" />} accentColor="primary" />
        <StatCard label="Total Consumidores" value={formatNumber(totalConsumers)} icon={<Users className="w-5 h-5" />} accentColor="success" />
        <StatCard label="Estados Cobertos" value={String(statesCount)} icon={<MapPin className="w-5 h-5" />} accentColor="warning" />
        <StatCard label="Rede (km)" value={formatNumber(Math.round(totalNetworkKm))} icon={<TrendingUp className="w-5 h-5" />} accentColor="danger" />
      </div>

      {/* State filter */}
      <div className="flex items-center gap-4">
        <label className="text-sm font-medium text-stone-700">Filtrar por estado:</label>
        <select
          value={stateFilter}
          onChange={(e) => setStateFilter(e.target.value)}
          className="px-3 py-2 rounded-lg border border-stone-200 text-sm bg-white focus:ring-2 focus:ring-primary-500/30 focus:border-primary-300"
        >
          <option value="">Todos os estados</option>
          {STATES.filter(Boolean).map(s => (
            <option key={s} value={s}>{s}</option>
          ))}
        </select>
      </div>

      <div className="card overflow-hidden">
        <div className="overflow-x-auto">
          {isLoading ? (
            <div className="p-6"><SkeletonTable rows={10} /></div>
          ) : rows.length > 0 ? (
            <table className="table-default">
              <thead>
                <tr>
                  <th className="w-8"></th>
                  <th>Nome</th>
                  <th>Nome Comercial</th>
                  <th>Estados</th>
                  <th>Consumidores</th>
                  <th>Rede (km)</th>
                  <th>Residencial</th>
                  <th>Comercial</th>
                  <th>Industrial</th>
                </tr>
              </thead>
              <tbody>
                {rows.map((row) => (
                  <React.Fragment key={row.id}>
                    <tr
                      className="cursor-pointer hover:bg-stone-50"
                      onClick={() => setExpandedId(expandedId === row.id ? null : row.id)}
                    >
                      <td>
                        {expandedId === row.id
                          ? <ChevronDown className="w-4 h-4 text-stone-400" />
                          : <ChevronRight className="w-4 h-4 text-stone-400" />
                        }
                      </td>
                      <td className="font-medium">{row.name}</td>
                      <td>{row.trading_name || "-"}</td>
                      <td>{(row.states || []).join(", ") || "-"}</td>
                      <td>{formatNumber(row.consumers_total)}</td>
                      <td>{formatNumber(Math.round(toNumber(row.network_km)))}</td>
                      <td>{formatNumber(row.consumers_residential)}</td>
                      <td>{formatNumber(row.consumers_commercial)}</td>
                      <td>{formatNumber(row.consumers_industrial)}</td>
                    </tr>

                    {/* Expanded health detail */}
                    {expandedId === row.id && (
                      <tr>
                        <td colSpan={9} className="!p-0">
                          <div className="bg-stone-50 p-6 border-t border-stone-200">
                            {healthLoading ? (
                              <div className="text-center py-4 text-stone-500">Carregando saude da concessionaria...</div>
                            ) : health ? (
                              <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
                                {/* Health Score */}
                                <div className="space-y-3">
                                  <h4 className="font-semibold text-stone-900 flex items-center gap-2">
                                    <Shield className="w-4 h-4" /> Saude Geral
                                  </h4>
                                  <div className="flex items-center gap-3">
                                    <span className={classNames("text-3xl font-bold px-3 py-1 rounded-lg", scoreBgColor(health.overall_health_score || 0))}>
                                      {health.overall_health_score || "-"}
                                    </span>
                                    <span className="text-sm text-stone-500">/ 100</span>
                                  </div>
                                  <div className="space-y-1.5 text-sm">
                                    <div className="flex justify-between">
                                      <span className="text-stone-500">Risco</span>
                                      <span className="font-medium">{health.risk_score ?? "-"}</span>
                                    </div>
                                    <div className="flex justify-between">
                                      <span className="text-stone-500">Adequacao Tarifaria</span>
                                      <span className="font-medium">{health.tariff_adequacy_score ?? "-"}</span>
                                    </div>
                                    <div className="flex justify-between">
                                      <span className="text-stone-500">Eficiencia Operacional</span>
                                      <span className="font-medium">{health.operational_efficiency_score ?? "-"}</span>
                                    </div>
                                    <div className="flex justify-between">
                                      <span className="text-stone-500">Investimento</span>
                                      <span className="font-medium">{health.investment_adequacy_score ?? "-"}</span>
                                    </div>
                                  </div>
                                </div>

                                {/* DEC/FEC */}
                                <div className="space-y-3">
                                  <h4 className="font-semibold text-stone-900 flex items-center gap-2">
                                    <AlertTriangle className="w-4 h-4" /> Indicadores DEC/FEC
                                  </h4>
                                  <div className="space-y-3">
                                    <div className="flex items-center justify-between p-3 bg-white rounded-lg border border-stone-200">
                                      <div>
                                        <span className="text-xs font-semibold text-stone-500 uppercase">DEC (horas)</span>
                                        <p className="font-bold text-lg">{toNumber(health.dec_actual).toFixed(2)}</p>
                                        <p className="text-xs text-stone-400">Meta: {toNumber(health.dec_target).toFixed(2)}</p>
                                      </div>
                                      {health.dec_compliance !== null && (
                                        health.dec_compliance
                                          ? <CheckCircle className="w-6 h-6 text-green-500" />
                                          : <XCircle className="w-6 h-6 text-red-500" />
                                      )}
                                    </div>
                                    <div className="flex items-center justify-between p-3 bg-white rounded-lg border border-stone-200">
                                      <div>
                                        <span className="text-xs font-semibold text-stone-500 uppercase">FEC (vezes)</span>
                                        <p className="font-bold text-lg">{toNumber(health.fec_actual).toFixed(2)}</p>
                                        <p className="text-xs text-stone-400">Meta: {toNumber(health.fec_target).toFixed(2)}</p>
                                      </div>
                                      {health.fec_compliance !== null && (
                                        health.fec_compliance
                                          ? <CheckCircle className="w-6 h-6 text-green-500" />
                                          : <XCircle className="w-6 h-6 text-red-500" />
                                      )}
                                    </div>
                                    <div className="flex gap-4 text-sm">
                                      <span className="text-stone-500">Tendencia DEC: <span className="font-medium">{health.dec_trend || "-"}</span></span>
                                      <span className="text-stone-500">FEC: <span className="font-medium">{health.fec_trend || "-"}</span></span>
                                    </div>
                                  </div>
                                </div>

                                {/* DG Stats */}
                                <div className="space-y-3">
                                  <h4 className="font-semibold text-stone-900 flex items-center gap-2">
                                    <Sun className="w-4 h-4" /> Geracao Distribuida
                                  </h4>
                                  <div className="space-y-1.5 text-sm">
                                    <div className="flex justify-between">
                                      <span className="text-stone-500">Instalacoes GD</span>
                                      <span className="font-medium">{formatNumber(health.dg_installations)}</span>
                                    </div>
                                    <div className="flex justify-between">
                                      <span className="text-stone-500">Capacidade GD</span>
                                      <span className="font-medium">{toNumber(health.dg_capacity_mw).toFixed(1)} MW</span>
                                    </div>
                                    <div className="flex justify-between">
                                      <span className="text-stone-500">Penetracao GD</span>
                                      <span className="font-medium">{formatPercent(toNumber(health.dg_penetration_pct))}</span>
                                    </div>
                                    <div className="flex justify-between">
                                      <span className="text-stone-500">Crescimento GD (YoY)</span>
                                      <span className="font-medium">{formatPercent(toNumber(health.dg_growth_rate_yoy))}</span>
                                    </div>
                                    <div className="flex justify-between">
                                      <span className="text-stone-500">Impacto Receita</span>
                                      <span className="font-medium">{formatPercent(toNumber(health.dg_revenue_impact_pct))}</span>
                                    </div>
                                    <div className="flex justify-between">
                                      <span className="text-stone-500">Risco Fluxo Reverso</span>
                                      <span className="font-medium">{health.reverse_flow_risk ?? "-"}</span>
                                    </div>
                                  </div>
                                  {health.next_tariff_review_date && (
                                    <p className="text-xs text-stone-400 mt-2">
                                      Proxima revisao tarifaria: {health.next_tariff_review_date}
                                    </p>
                                  )}
                                </div>
                              </div>
                            ) : (
                              <div className="text-center py-4 text-stone-500">
                                <AlertTriangle className="w-8 h-8 mx-auto mb-2 text-stone-300" />
                                <p>Sem dados de saude para esta concessionaria. Execute compute-concession-intelligence.</p>
                              </div>
                            )}
                          </div>
                        </td>
                      </tr>
                    )}
                  </React.Fragment>
                ))}
              </tbody>
            </table>
          ) : (
            <div className="text-center py-12 text-stone-500">
              <Building2 className="w-12 h-12 mx-auto mb-3 text-stone-300" />
              <p>Sem concessionarias cadastradas. Execute a ingestao primeiro.</p>
            </div>
          )}
        </div>
      </div>

      {/* Consumer breakdown for selected concession */}
      {expandedId !== null && (() => {
        const sel = allRows.find(r => r.id === expandedId);
        if (!sel || !sel.consumers_total) return null;
        const segments = [
          { label: "Residencial", value: sel.consumers_residential || 0, color: "bg-blue-500" },
          { label: "Comercial", value: sel.consumers_commercial || 0, color: "bg-green-500" },
          { label: "Industrial", value: sel.consumers_industrial || 0, color: "bg-orange-500" },
        ];
        const total = sel.consumers_total;
        return (
          <div className="card p-6">
            <h3 className="text-lg font-semibold text-stone-900 mb-4">
              Consumidores — {sel.trading_name || sel.name}
            </h3>
            <div className="space-y-3">
              {segments.map(seg => (
                <div key={seg.label} className="flex items-center gap-3">
                  <span className="text-sm text-stone-600 w-24">{seg.label}</span>
                  <div className="flex-1 bg-stone-100 rounded-full h-5 overflow-hidden">
                    <div
                      className={`${seg.color} h-full rounded-full transition-all`}
                      style={{ width: `${(seg.value / total) * 100}%` }}
                    />
                  </div>
                  <span className="text-sm font-semibold w-24 text-right">
                    {formatNumber(seg.value)} ({((seg.value / total) * 100).toFixed(1)}%)
                  </span>
                </div>
              ))}
            </div>
          </div>
        );
      })()}
    </div>
  );
}
