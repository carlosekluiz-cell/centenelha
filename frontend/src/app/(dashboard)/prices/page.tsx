"use client";

import React, { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import PageHeader from "@/components/PageHeader";
import { StatCard } from "@/components/StatCard";
import { SkeletonStatCard, SkeletonTable } from "@/components/ui/Skeleton";
import { DollarSign, TrendingUp, TrendingDown, Activity, BarChart3 } from "lucide-react";
import SubsystemTabs from "@/components/SubsystemTabs";
import * as api from "@/lib/api";
import { formatCurrency, formatNumber, formatPercent, toNumber } from "@/lib/format";
import { LineChart, Line, XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer, Legend } from "recharts";

type ViewMode = "daily" | "weekly";

export default function PricesPage() {
  const [subsystem, setSubsystem] = useState("SE");
  const [viewMode, setViewMode] = useState<ViewMode>("daily");
  const [dateFrom, setDateFrom] = useState("");
  const [dateTo, setDateTo] = useState("");

  const dateParams = {
    subsystem,
    date_from: dateFrom || undefined,
    date_to: dateTo || undefined,
  };

  const { data: dailyData, isLoading: dailyLoading } = useQuery({
    queryKey: ["pld-daily", subsystem, dateFrom, dateTo],
    queryFn: () => api.getPldDaily(dateParams),
    enabled: viewMode === "daily",
  });

  const { data: weeklyData, isLoading: weeklyLoading } = useQuery({
    queryKey: ["pld-weekly", subsystem, dateFrom, dateTo],
    queryFn: () => api.getPldWeekly(dateParams),
    enabled: viewMode === "weekly",
  });

  const { data: latestPld } = useQuery({
    queryKey: ["pld-latest", subsystem],
    queryFn: () => api.getPldPrices({ subsystem, per_page: 5 }),
  });

  const { data: summaryData } = useQuery({
    queryKey: ["pld-summary", subsystem, dateFrom, dateTo],
    queryFn: () => api.getPldSummary(dateParams),
  });

  const isLoading = viewMode === "daily" ? dailyLoading : weeklyLoading;

  const chartData = viewMode === "daily"
    ? (dailyData?.data || []).map((d) => ({
        time: d.day?.slice(0, 10),
        "PLD Medio": Number(d.avg_pld?.toFixed(2)) || 0,
        "PLD Max": Number(d.max_pld?.toFixed(2)) || 0,
        "PLD Min": Number(d.min_pld?.toFixed(2)) || 0,
      }))
    : (weeklyData?.data || []).map((d) => ({
        time: d.week?.slice(0, 10),
        "PLD Medio": toNumber(d.avg_pld),
        "PLD Max": toNumber(d.max_pld),
        "PLD Min": toNumber(d.min_pld),
      }));

  const latest = latestPld?.data?.[0];
  const summary = summaryData?.data;

  const prices = dailyData?.data || [];
  const avgPld = prices.length > 0 ? prices.reduce((s, p) => s + (p.avg_pld || 0), 0) / prices.length : 0;
  const maxPld = prices.length > 0 ? Math.max(...prices.map((p) => p.max_pld || 0)) : 0;
  const minPld = prices.length > 0 ? Math.min(...prices.filter((p) => p.min_pld > 0).map((p) => p.min_pld || 999)) : 0;

  return (
    <div className="space-y-6">
      <PageHeader
        icon={<DollarSign className="w-6 h-6" />}
        title="Precos PLD"
        subtitle="Preco de Liquidacao das Diferencas por subsistema"
        badges={[
          { label: "Subsistema", value: subsystem },
          { label: "Modo", value: viewMode === "daily" ? "Diario" : "Semanal" },
        ]}
      />

      {/* Subsystem tabs */}
      <SubsystemTabs value={subsystem} onChange={setSubsystem} />

      {/* Stats */}
      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
        <StatCard label="PLD Atual" value={latest ? formatCurrency(latest.pld_brl_mwh) : "-"} sub="R$/MWh" icon={<DollarSign className="w-5 h-5" />} accentColor="primary" />
        <StatCard label="Media do Periodo" value={formatCurrency(avgPld)} sub="R$/MWh" icon={<Activity className="w-5 h-5" />} accentColor="warning" />
        <StatCard label="Maximo" value={formatCurrency(maxPld)} icon={<TrendingUp className="w-5 h-5" />} accentColor="danger" />
        <StatCard label="Minimo" value={minPld < 999 ? formatCurrency(minPld) : "-"} icon={<TrendingDown className="w-5 h-5" />} accentColor="success" />
      </div>

      {/* PLD Summary Panel */}
      {summary && (
        <div className="card p-6">
          <h3 className="text-lg font-semibold text-stone-900 mb-4 flex items-center gap-2">
            <BarChart3 className="w-5 h-5" /> Resumo Estatistico PLD
          </h3>
          <div className="grid grid-cols-2 sm:grid-cols-4 lg:grid-cols-7 gap-4">
            <div className="text-center">
              <p className="text-xs text-stone-500 uppercase font-semibold">Mediana</p>
              <p className="text-lg font-bold">{formatCurrency(summary.median)}</p>
            </div>
            <div className="text-center">
              <p className="text-xs text-stone-500 uppercase font-semibold">Desvio Padrao</p>
              <p className="text-lg font-bold">{formatCurrency(summary.std_dev)}</p>
            </div>
            <div className="text-center">
              <p className="text-xs text-stone-500 uppercase font-semibold">P10</p>
              <p className="text-lg font-bold">{formatCurrency(summary.p10)}</p>
            </div>
            <div className="text-center">
              <p className="text-xs text-stone-500 uppercase font-semibold">P25</p>
              <p className="text-lg font-bold">{formatCurrency(summary.p25)}</p>
            </div>
            <div className="text-center">
              <p className="text-xs text-stone-500 uppercase font-semibold">P75</p>
              <p className="text-lg font-bold">{formatCurrency(summary.p75)}</p>
            </div>
            <div className="text-center">
              <p className="text-xs text-stone-500 uppercase font-semibold">P90</p>
              <p className="text-lg font-bold">{formatCurrency(summary.p90)}</p>
            </div>
            <div className="text-center">
              <p className="text-xs text-stone-500 uppercase font-semibold">Volatilidade</p>
              <p className="text-lg font-bold">{formatPercent(summary.volatility_daily * 100)}</p>
            </div>
          </div>
        </div>
      )}

      {/* View mode + date range */}
      <div className="flex flex-wrap items-center gap-4">
        <div className="flex gap-2">
          <button
            onClick={() => setViewMode("daily")}
            className={`px-4 py-2 rounded-lg text-sm font-medium transition-colors ${
              viewMode === "daily"
                ? "bg-primary-600 text-white"
                : "bg-white text-stone-600 hover:bg-stone-100 border border-stone-200"
            }`}
          >
            Diario
          </button>
          <button
            onClick={() => setViewMode("weekly")}
            className={`px-4 py-2 rounded-lg text-sm font-medium transition-colors ${
              viewMode === "weekly"
                ? "bg-primary-600 text-white"
                : "bg-white text-stone-600 hover:bg-stone-100 border border-stone-200"
            }`}
          >
            Semanal
          </button>
        </div>
        <div className="flex items-center gap-2 ml-auto">
          <label className="text-sm text-stone-600">De:</label>
          <input
            type="date"
            value={dateFrom}
            onChange={(e) => setDateFrom(e.target.value)}
            className="px-3 py-2 rounded-lg border border-stone-200 text-sm bg-white focus:ring-2 focus:ring-primary-500/30 focus:border-primary-300"
          />
          <label className="text-sm text-stone-600">Ate:</label>
          <input
            type="date"
            value={dateTo}
            onChange={(e) => setDateTo(e.target.value)}
            className="px-3 py-2 rounded-lg border border-stone-200 text-sm bg-white focus:ring-2 focus:ring-primary-500/30 focus:border-primary-300"
          />
        </div>
      </div>

      {/* Chart */}
      <div className="card p-6">
        <h3 className="text-lg font-semibold text-stone-900 mb-4">
          Evolucao do PLD {viewMode === "daily" ? "Diario" : "Semanal"}
        </h3>
        {isLoading ? (
          <SkeletonTable rows={3} />
        ) : chartData.length > 0 ? (
          <ResponsiveContainer width="100%" height={400}>
            <LineChart data={chartData}>
              <CartesianGrid strokeDasharray="3 3" stroke="#e7e5e4" />
              <XAxis dataKey="time" tick={{ fontSize: 11 }} />
              <YAxis tick={{ fontSize: 11 }} />
              <Tooltip />
              <Legend />
              <Line type="monotone" dataKey="PLD Medio" stroke="#ea580c" strokeWidth={2} dot={false} />
              <Line type="monotone" dataKey="PLD Max" stroke="#ef4444" strokeWidth={1} dot={false} strokeDasharray="4 4" />
              <Line type="monotone" dataKey="PLD Min" stroke="#22c55e" strokeWidth={1} dot={false} strokeDasharray="4 4" />
            </LineChart>
          </ResponsiveContainer>
        ) : (
          <div className="text-center py-12 text-stone-500">
            <DollarSign className="w-12 h-12 mx-auto mb-3 text-stone-300" />
            <p>Sem dados de PLD. Execute a ingestao CCEE primeiro.</p>
          </div>
        )}
      </div>
    </div>
  );
}
