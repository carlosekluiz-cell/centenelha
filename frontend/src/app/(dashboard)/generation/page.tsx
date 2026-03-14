"use client";

import React, { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import PageHeader from "@/components/PageHeader";
import { StatCard } from "@/components/StatCard";
import { SkeletonStatCard, SkeletonTable } from "@/components/ui/Skeleton";
import { Zap, Droplets, Flame, Wind, Sun as SunIcon, Atom } from "lucide-react";
import SubsystemTabs from "@/components/SubsystemTabs";
import * as api from "@/lib/api";
import { formatNumber, formatMW, formatPercent } from "@/lib/format";
import { AreaChart, Area, XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer, Legend } from "recharts";

export default function GenerationPage() {
  const [subsystem, setSubsystem] = useState("SE");
  const [showPct, setShowPct] = useState(false);

  const { data: genData, isLoading } = useQuery({
    queryKey: ["generation", subsystem],
    queryFn: () => api.getGenerationDaily({ subsystem }),
  });

  const { data: latestGen } = useQuery({
    queryKey: ["generation-latest"],
    queryFn: () => api.getGeneration({ per_page: 4 }),
  });

  const rawData = genData?.data || [];

  const chartData = rawData.map((d) => {
    const total = (d.avg_hydro_mw || 0) + (d.avg_thermal_mw || 0) + (d.avg_wind_mw || 0) + (d.avg_solar_mw || 0) + (d.avg_nuclear_mw || 0);
    if (showPct && total > 0) {
      return {
        day: d.day?.slice(0, 10),
        Hidrica: ((d.avg_hydro_mw || 0) / total * 100),
        Termica: ((d.avg_thermal_mw || 0) / total * 100),
        Eolica: ((d.avg_wind_mw || 0) / total * 100),
        Solar: ((d.avg_solar_mw || 0) / total * 100),
        Nuclear: ((d.avg_nuclear_mw || 0) / total * 100),
      };
    }
    return {
      day: d.day?.slice(0, 10),
      Hidrica: d.avg_hydro_mw || 0,
      Termica: d.avg_thermal_mw || 0,
      Eolica: d.avg_wind_mw || 0,
      Solar: d.avg_solar_mw || 0,
      Nuclear: d.avg_nuclear_mw || 0,
    };
  });

  const latest = latestGen?.data?.[0];
  const totalMw = latest ? (latest.hydro_mw || 0) + (latest.thermal_mw || 0) + (latest.wind_mw || 0) + (latest.solar_mw || 0) + (latest.nuclear_mw || 0) : 0;

  return (
    <div className="space-y-6">
      <PageHeader
        icon={<Zap className="w-6 h-6" />}
        title="Geracao de Energia"
        subtitle="Mix de geracao por subsistema do SIN"
        badges={[
          { label: "Subsistema", value: subsystem },
          { label: "Registros", value: formatNumber(rawData.length) },
        ]}
      />

      {/* Subsystem tabs */}
      <SubsystemTabs value={subsystem} onChange={setSubsystem} />

      {/* Stats */}
      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-5 gap-4">
        {!latest ? (
          <><SkeletonStatCard /><SkeletonStatCard /><SkeletonStatCard /><SkeletonStatCard /><SkeletonStatCard /></>
        ) : (
          <>
            <StatCard label="Hidrica" value={formatMW(latest.hydro_mw)} sub={totalMw > 0 ? formatPercent((latest.hydro_mw || 0) / totalMw * 100) : ""} icon={<Droplets className="w-5 h-5" />} accentColor="primary" />
            <StatCard label="Termica" value={formatMW(latest.thermal_mw)} sub={totalMw > 0 ? formatPercent((latest.thermal_mw || 0) / totalMw * 100) : ""} icon={<Flame className="w-5 h-5" />} accentColor="danger" />
            <StatCard label="Eolica" value={formatMW(latest.wind_mw)} sub={totalMw > 0 ? formatPercent((latest.wind_mw || 0) / totalMw * 100) : ""} icon={<Wind className="w-5 h-5" />} accentColor="success" />
            <StatCard label="Solar" value={formatMW(latest.solar_mw)} sub={totalMw > 0 ? formatPercent((latest.solar_mw || 0) / totalMw * 100) : ""} icon={<SunIcon className="w-5 h-5" />} accentColor="warning" />
            <StatCard label="Nuclear" value={formatMW(latest.nuclear_mw)} sub={totalMw > 0 ? formatPercent((latest.nuclear_mw || 0) / totalMw * 100) : ""} icon={<Atom className="w-5 h-5" />} accentColor="primary" />
          </>
        )}
      </div>

      {/* Chart */}
      <div className="card p-6">
        <div className="flex items-center justify-between mb-4">
          <h3 className="text-lg font-semibold text-stone-900">Mix de Geracao Diario</h3>
          <button
            onClick={() => setShowPct(!showPct)}
            className={`px-3 py-1.5 rounded-lg text-xs font-medium transition-colors ${
              showPct
                ? "bg-primary-600 text-white"
                : "bg-stone-100 text-stone-600 hover:bg-stone-200"
            }`}
          >
            {showPct ? "Mostrando %" : "Mostrar %"}
          </button>
        </div>
        {isLoading ? (
          <SkeletonTable rows={3} />
        ) : chartData.length > 0 ? (
          <ResponsiveContainer width="100%" height={400}>
            <AreaChart data={chartData}>
              <CartesianGrid strokeDasharray="3 3" stroke="#e7e5e4" />
              <XAxis dataKey="day" tick={{ fontSize: 11 }} />
              <YAxis tick={{ fontSize: 11 }} domain={showPct ? [0, 100] : undefined} />
              <Tooltip />
              <Legend />
              <Area type="monotone" dataKey="Hidrica" stackId="1" stroke="#0ea5e9" fill="#0ea5e9" fillOpacity={0.6} />
              <Area type="monotone" dataKey="Termica" stackId="1" stroke="#ef4444" fill="#ef4444" fillOpacity={0.6} />
              <Area type="monotone" dataKey="Eolica" stackId="1" stroke="#22c55e" fill="#22c55e" fillOpacity={0.6} />
              <Area type="monotone" dataKey="Solar" stackId="1" stroke="#eab308" fill="#eab308" fillOpacity={0.6} />
              <Area type="monotone" dataKey="Nuclear" stackId="1" stroke="#8b5cf6" fill="#8b5cf6" fillOpacity={0.6} />
            </AreaChart>
          </ResponsiveContainer>
        ) : (
          <div className="text-center py-12 text-stone-500">
            <Zap className="w-12 h-12 mx-auto mb-3 text-stone-300" />
            <p>Sem dados de geracao. Execute a ingestao de dados ONS primeiro.</p>
          </div>
        )}
      </div>
    </div>
  );
}
