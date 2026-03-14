"use client";

import React from "react";
import Link from "next/link";
import { useQuery } from "@tanstack/react-query";
import { StatCard } from "@/components/StatCard";
import { SkeletonStatCard } from "@/components/ui/Skeleton";
import { Zap, Sun, Building2, DollarSign, TrendingUp, BarChart3, Calculator, ArrowRightLeft, Flame, MapPin, Activity } from "lucide-react";
import * as api from "@/lib/api";
import { formatNumber, formatCurrency, formatPercent, scoreBgColor, classNames } from "@/lib/format";
import { PieChart, Pie, Cell, ResponsiveContainer, Tooltip } from "recharts";

const PIE_COLORS = ["#0ea5e9", "#ef4444", "#22c55e", "#eab308", "#8b5cf6"];

export default function DashboardPage() {
  const { data: plants, isLoading: plantsLoading } = useQuery({
    queryKey: ["plants-summary"],
    queryFn: () => api.getPlants({ per_page: 1 }),
  });

  const { data: concessions, isLoading: concessionsLoading } = useQuery({
    queryKey: ["concessions-summary"],
    queryFn: () => api.getConcessions({ per_page: 1 }),
  });

  const { data: dgData, isLoading: dgLoading } = useQuery({
    queryKey: ["dg-summary"],
    queryFn: () => api.getDgMunicipalities({ per_page: 1 }),
  });

  const { data: dgTop } = useQuery({
    queryKey: ["dg-top5"],
    queryFn: () => api.getDgOpportunities({ per_page: 5 }),
  });

  const { data: pldData, isLoading: pldLoading } = useQuery({
    queryKey: ["pld-summary-dash"],
    queryFn: () => api.getPldPrices({ subsystem: "SE", per_page: 1 }),
  });

  const { data: pldSummary } = useQuery({
    queryKey: ["pld-summary-stats"],
    queryFn: () => api.getPldSummary({ subsystem: "SE" }),
  });

  const { data: latestGen } = useQuery({
    queryKey: ["gen-latest-dash"],
    queryFn: () => api.getGeneration({ per_page: 1 }),
  });

  const isLoading = plantsLoading || concessionsLoading || dgLoading || pldLoading;

  const gen = latestGen?.data?.[0];
  const genMix = gen ? [
    { name: "Hidrica", value: gen.hydro_mw || 0 },
    { name: "Termica", value: gen.thermal_mw || 0 },
    { name: "Eolica", value: gen.wind_mw || 0 },
    { name: "Solar", value: gen.solar_mw || 0 },
    { name: "Nuclear", value: gen.nuclear_mw || 0 },
  ].filter(d => d.value > 0) : [];
  const genTotal = genMix.reduce((s, d) => s + d.value, 0);

  const summary = pldSummary?.data;
  const topRows = dgTop?.data || [];

  return (
    <div className="space-y-6">
      {/* Welcome */}
      <div>
        <h1 className="text-2xl font-bold text-stone-900">
          Bem-vindo ao CENTELHA
        </h1>
        <p className="text-stone-600 mt-1">
          Plataforma de Inteligencia em Distribuicao de Energia do Brasil.
        </p>
      </div>

      {/* Hero banner */}
      <div className="bg-gradient-to-r from-primary-600 to-primary-700 rounded-2xl p-6 text-white relative overflow-hidden">
        <div className="absolute top-0 right-0 w-64 h-64 bg-white/5 rounded-full -translate-y-1/2 translate-x-1/3" />
        <div className="relative flex items-start justify-between">
          <div>
            <h3 className="text-lg font-semibold mb-2">Inteligencia Energetica em Tempo Real</h3>
            <p className="text-primary-100 mb-4 max-w-lg">
              Acompanhe geracao, precos PLD, oportunidades de geracao distribuida, tarifas e muito mais — tudo em um unico lugar.
            </p>
          </div>
          <Flame className="w-16 h-16 text-primary-300 hidden sm:block" />
        </div>
      </div>

      {/* Stats Grid */}
      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-6 gap-4 animate-stagger">
        {isLoading ? (
          <>
            <SkeletonStatCard />
            <SkeletonStatCard />
            <SkeletonStatCard />
            <SkeletonStatCard />
            <SkeletonStatCard />
            <SkeletonStatCard />
          </>
        ) : (
          <>
            <StatCard
              label="Usinas"
              value={formatNumber(plants?.total || 0)}
              icon={<Zap className="w-5 h-5" />}
              accentColor="primary"
            />
            <StatCard
              label="Concessionarias"
              value={formatNumber(concessions?.total || 0)}
              icon={<Building2 className="w-5 h-5" />}
              accentColor="warning"
            />
            <StatCard
              label="Municipios GD"
              value={formatNumber(dgData?.total || 0)}
              icon={<MapPin className="w-5 h-5" />}
              accentColor="success"
            />
            <StatCard
              label="Oportunidades GD"
              value={formatNumber(dgTop?.total || 0)}
              sub="score >= 60"
              icon={<Sun className="w-5 h-5" />}
              accentColor="success"
            />
            <StatCard
              label="Ultimo PLD (SE)"
              value={pldData?.data?.[0] ? formatCurrency(pldData.data[0].pld_brl_mwh) + "/MWh" : "-"}
              icon={<DollarSign className="w-5 h-5" />}
              accentColor="danger"
            />
            <StatCard
              label="Volatilidade PLD"
              value={summary ? formatPercent(summary.volatility_daily * 100) : "-"}
              icon={<Activity className="w-5 h-5" />}
              accentColor="warning"
            />
          </>
        )}
      </div>

      {/* PLD Summary + Generation Mix */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
        {/* PLD Resumo */}
        {summary && (
          <div className="card p-6">
            <h3 className="text-lg font-semibold text-stone-900 mb-4">PLD Resumo (SE)</h3>
            <div className="grid grid-cols-2 gap-3">
              <div className="flex justify-between py-2 border-b border-stone-100">
                <span className="text-stone-500 text-sm">Media</span>
                <span className="font-semibold">{formatCurrency(summary.mean)}</span>
              </div>
              <div className="flex justify-between py-2 border-b border-stone-100">
                <span className="text-stone-500 text-sm">Mediana</span>
                <span className="font-semibold">{formatCurrency(summary.median)}</span>
              </div>
              <div className="flex justify-between py-2 border-b border-stone-100">
                <span className="text-stone-500 text-sm">P10</span>
                <span className="font-semibold">{formatCurrency(summary.p10)}</span>
              </div>
              <div className="flex justify-between py-2 border-b border-stone-100">
                <span className="text-stone-500 text-sm">P90</span>
                <span className="font-semibold">{formatCurrency(summary.p90)}</span>
              </div>
              <div className="flex justify-between py-2 border-b border-stone-100">
                <span className="text-stone-500 text-sm">Desvio Padrao</span>
                <span className="font-semibold">{formatCurrency(summary.std_dev)}</span>
              </div>
              <div className="flex justify-between py-2 border-b border-stone-100">
                <span className="text-stone-500 text-sm">Registros</span>
                <span className="font-semibold">{formatNumber(summary.count)}</span>
              </div>
            </div>
          </div>
        )}

        {/* Generation Mix Donut */}
        {genMix.length > 0 && (
          <div className="card p-6">
            <h3 className="text-lg font-semibold text-stone-900 mb-4">Mix de Geracao Atual</h3>
            <div className="flex items-center gap-6">
              <ResponsiveContainer width={160} height={160}>
                <PieChart>
                  <Pie data={genMix} dataKey="value" innerRadius={40} outerRadius={70} paddingAngle={2}>
                    {genMix.map((_, i) => (
                      <Cell key={i} fill={PIE_COLORS[i % PIE_COLORS.length]} />
                    ))}
                  </Pie>
                  <Tooltip formatter={(v: number) => `${((v / genTotal) * 100).toFixed(1)}%`} />
                </PieChart>
              </ResponsiveContainer>
              <div className="flex-1 space-y-2">
                {genMix.map((d, i) => (
                  <div key={d.name} className="flex items-center justify-between text-sm">
                    <div className="flex items-center gap-2">
                      <span className="w-3 h-3 rounded-full" style={{ backgroundColor: PIE_COLORS[i] }} />
                      <span className="text-stone-600">{d.name}</span>
                    </div>
                    <span className="font-semibold">{((d.value / genTotal) * 100).toFixed(1)}%</span>
                  </div>
                ))}
              </div>
            </div>
          </div>
        )}
      </div>

      {/* Top 5 DG Opportunities */}
      {topRows.length > 0 && (
        <div className="card overflow-hidden">
          <div className="px-6 py-4 border-b border-stone-200">
            <h3 className="text-lg font-semibold text-stone-900">Top 5 Oportunidades GD</h3>
          </div>
          <table className="table-default">
            <thead>
              <tr>
                <th>Municipio</th>
                <th>UF</th>
                <th>Instalacoes</th>
                <th>Penetracao</th>
                <th>Payback</th>
                <th>Score</th>
              </tr>
            </thead>
            <tbody>
              {topRows.map((row, i) => (
                <tr key={i}>
                  <td className="font-medium">{row.municipality_name || "-"}</td>
                  <td>{row.state_abbr || "-"}</td>
                  <td>{formatNumber(row.installations_total)}</td>
                  <td>{formatPercent(row.penetration_pct)}</td>
                  <td>{row.simple_payback_years ? `${row.simple_payback_years} a` : "-"}</td>
                  <td>
                    <span className={classNames("px-2.5 py-1 rounded-full text-xs font-bold", scoreBgColor(row.opportunity_score || 0))}>
                      {row.opportunity_score || 0}
                    </span>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      {/* Quick Actions */}
      <div className="bg-white rounded-xl border border-stone-200 p-6">
        <h2 className="text-lg font-semibold text-stone-900 mb-4">Modulos</h2>
        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
          <QuickActionCard title="Geracao de Energia" description="Mix de geracao por subsistema: hidrica, termica, eolica, solar" icon={<Zap className="w-6 h-6" />} href="/generation" color="amber" />
          <QuickActionCard title="Precos PLD" description="Acompanhe precos de liquidacao das diferencas por subsistema" icon={<DollarSign className="w-6 h-6" />} href="/prices" color="red" />
          <QuickActionCard title="Geracao Distribuida" description="Inteligencia de mercado GD por municipio com opportunity score" icon={<Sun className="w-6 h-6" />} href="/dg" color="yellow" />
          <QuickActionCard title="Concessionarias" description="Saude e performance das distribuidoras de energia" icon={<Building2 className="w-6 h-6" />} href="/concessions" color="blue" />
          <QuickActionCard title="Comparacao Tarifas" description="Compare tarifas entre concessionarias e classes de consumo" icon={<BarChart3 className="w-6 h-6" />} href="/tariffs" color="purple" />
          <QuickActionCard title="Reservatorios" description="Niveis de armazenamento dos reservatorios hidreletricos" icon={<TrendingUp className="w-6 h-6" />} href="/reservoirs" color="cyan" />
        </div>
      </div>

      {/* Calculators */}
      <div className="bg-white rounded-xl border border-stone-200 p-6">
        <h2 className="text-lg font-semibold text-stone-900 mb-4">Calculadoras</h2>
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
          <QuickActionCard title="Payback Solar" description="Calcule o retorno do investimento em sistema fotovoltaico" icon={<Calculator className="w-6 h-6" />} href="/payback" color="orange" />
          <QuickActionCard title="Migracao para ACL" description="Simule a economia ao migrar para o mercado livre de energia" icon={<ArrowRightLeft className="w-6 h-6" />} href="/migration" color="green" />
        </div>
      </div>
    </div>
  );
}

// ============================================
// SUB-COMPONENTS
// ============================================

const colorClasses: Record<string, string> = {
  amber: "bg-amber-50 text-amber-700 hover:bg-amber-100",
  red: "bg-red-50 text-red-700 hover:bg-red-100",
  yellow: "bg-yellow-50 text-yellow-700 hover:bg-yellow-100",
  blue: "bg-blue-50 text-blue-700 hover:bg-blue-100",
  purple: "bg-purple-50 text-purple-700 hover:bg-purple-100",
  cyan: "bg-cyan-50 text-cyan-700 hover:bg-cyan-100",
  orange: "bg-orange-50 text-orange-700 hover:bg-orange-100",
  green: "bg-green-50 text-green-700 hover:bg-green-100",
};

function QuickActionCard({ title, description, icon, href, color }: {
  title: string;
  description: string;
  icon: React.ReactNode;
  href: string;
  color: string;
}) {
  return (
    <Link href={href} className={`p-4 rounded-xl transition-colors cursor-pointer ${colorClasses[color] || colorClasses.amber}`}>
      <div className="flex items-start gap-3">
        <div className="flex-shrink-0 mt-0.5">{icon}</div>
        <div>
          <h3 className="font-semibold mb-1">{title}</h3>
          <p className="text-sm opacity-75">{description}</p>
        </div>
      </div>
    </Link>
  );
}
