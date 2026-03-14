"use client";

import React, { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import PageHeader from "@/components/PageHeader";
import { SkeletonTable } from "@/components/ui/Skeleton";
import { BarChart3, Search, Scale } from "lucide-react";
import * as api from "@/lib/api";
import { formatCurrency, toNumber } from "@/lib/format";
import { BarChart, Bar, XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer, Legend } from "recharts";

export default function TariffsPage() {
  const [concessionId, setConcessionId] = useState(1);
  const [consumerClass, setConsumerClass] = useState("residencial");
  const [compareIds, setCompareIds] = useState<number[]>([]);
  const [compareClass, setCompareClass] = useState("residencial");

  const { data: tariffData, isLoading } = useQuery({
    queryKey: ["tariffs", concessionId, consumerClass],
    queryFn: () => api.getTariffs(concessionId, { consumer_class: consumerClass }),
  });

  const { data: concessions } = useQuery({
    queryKey: ["concessions-list"],
    queryFn: () => api.getConcessions({ per_page: 100 }),
  });

  const { data: compareData } = useQuery({
    queryKey: ["tariff-compare", compareIds, compareClass],
    queryFn: () => api.compareTariffs(compareIds, compareClass),
    enabled: compareIds.length >= 2,
  });

  const tariffs = tariffData?.data || [];
  const concessionsList = concessions?.data || [];
  const comparisons = compareData?.data || [];

  const chartData = tariffs.slice(0, 10).map((t) => ({
    date: t.effective_date?.slice(0, 10) || "N/A",
    TUSD: toNumber(t.tariff_tusd),
    TE: toNumber(t.tariff_energy),
    Total: toNumber(t.tariff_tusd) + toNumber(t.tariff_energy),
  }));

  const compareChartData = comparisons.map(c => ({
    name: c.concession_name.length > 20 ? c.concession_name.slice(0, 20) + "..." : c.concession_name,
    TUSD: toNumber(c.tariff_tusd),
    TE: toNumber(c.tariff_energy),
    Total: toNumber(c.total_tariff),
  }));

  // Find cheapest/most expensive
  const sortedCompare = [...comparisons].sort((a, b) => toNumber(a.total_tariff) - toNumber(b.total_tariff));
  const cheapest = sortedCompare[0];
  const mostExpensive = sortedCompare[sortedCompare.length - 1];

  function toggleCompareId(id: number) {
    setCompareIds(prev =>
      prev.includes(id) ? prev.filter(x => x !== id) : prev.length < 5 ? [...prev, id] : prev
    );
  }

  return (
    <div className="space-y-6">
      <PageHeader
        icon={<BarChart3 className="w-6 h-6" />}
        title="Tarifas de Energia"
        subtitle="Consulte e compare tarifas por concessionaria e classe"
      />

      {/* Single Concession Filters */}
      <div className="card p-4 flex flex-wrap gap-4 items-end">
        <div>
          <label className="block text-xs font-semibold text-stone-500 uppercase tracking-wider mb-1">Concessionaria</label>
          <select
            value={concessionId}
            onChange={(e) => setConcessionId(Number(e.target.value))}
            className="px-3 py-2 rounded-lg border border-stone-200 text-sm bg-white focus:ring-2 focus:ring-primary-500/30 focus:border-primary-300"
          >
            {concessionsList.map((c) => (
              <option key={c.id} value={c.id}>{c.trading_name || c.name}</option>
            ))}
            {concessionsList.length === 0 && (
              <option value={1}>Concessionaria 1</option>
            )}
          </select>
        </div>
        <div>
          <label className="block text-xs font-semibold text-stone-500 uppercase tracking-wider mb-1">Classe</label>
          <select
            value={consumerClass}
            onChange={(e) => setConsumerClass(e.target.value)}
            className="px-3 py-2 rounded-lg border border-stone-200 text-sm bg-white focus:ring-2 focus:ring-primary-500/30 focus:border-primary-300"
          >
            <option value="residencial">Residencial</option>
            <option value="comercial">Comercial</option>
            <option value="industrial">Industrial</option>
            <option value="rural">Rural</option>
          </select>
        </div>
      </div>

      {/* Chart */}
      {chartData.length > 0 && (
        <div className="card p-6">
          <h3 className="text-lg font-semibold text-stone-900 mb-4">Historico Tarifario</h3>
          <ResponsiveContainer width="100%" height={350}>
            <BarChart data={chartData}>
              <CartesianGrid strokeDasharray="3 3" stroke="#e7e5e4" />
              <XAxis dataKey="date" tick={{ fontSize: 11 }} />
              <YAxis tick={{ fontSize: 11 }} />
              <Tooltip />
              <Legend />
              <Bar dataKey="TUSD" fill="#ea580c" radius={[4, 4, 0, 0]} />
              <Bar dataKey="TE" fill="#fb923c" radius={[4, 4, 0, 0]} />
            </BarChart>
          </ResponsiveContainer>
        </div>
      )}

      {/* Table */}
      <div className="card overflow-hidden">
        <div className="overflow-x-auto">
          {isLoading ? (
            <div className="p-6"><SkeletonTable rows={5} /></div>
          ) : tariffs.length > 0 ? (
            <table className="table-default">
              <thead>
                <tr>
                  <th>Classe</th>
                  <th>Subgrupo</th>
                  <th>TUSD (R$/kWh)</th>
                  <th>TE (R$/kWh)</th>
                  <th>Total (R$/kWh)</th>
                  <th>TUSD Fio B</th>
                  <th>Vigencia</th>
                </tr>
              </thead>
              <tbody>
                {tariffs.map((t, i) => (
                  <tr key={i}>
                    <td className="font-medium">{t.consumer_class}</td>
                    <td>{t.subgroup || "-"}</td>
                    <td>{t.tariff_tusd ? `R$ ${toNumber(t.tariff_tusd).toFixed(5)}` : "-"}</td>
                    <td>{t.tariff_energy ? `R$ ${toNumber(t.tariff_energy).toFixed(5)}` : "-"}</td>
                    <td className="font-bold">
                      {(t.tariff_tusd || t.tariff_energy)
                        ? `R$ ${(toNumber(t.tariff_tusd) + toNumber(t.tariff_energy)).toFixed(5)}`
                        : "-"
                      }
                    </td>
                    <td>{t.tusd_fio_b ? `R$ ${toNumber(t.tusd_fio_b).toFixed(5)}` : "-"}</td>
                    <td>{t.effective_date?.slice(0, 10) || "-"}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          ) : (
            <div className="text-center py-12 text-stone-500">
              <Search className="w-12 h-12 mx-auto mb-3 text-stone-300" />
              <p>Sem tarifas encontradas. Selecione outra concessionaria ou execute a ingestao.</p>
            </div>
          )}
        </div>
      </div>

      {/* Tariff Comparison Section */}
      <div className="card p-6">
        <h3 className="text-lg font-semibold text-stone-900 mb-4 flex items-center gap-2">
          <Scale className="w-5 h-5" /> Comparar Tarifas
        </h3>
        <p className="text-sm text-stone-500 mb-4">Selecione 2 a 5 concessionarias para comparar tarifas.</p>

        <div className="flex flex-wrap gap-4 items-end mb-4">
          <div>
            <label className="block text-xs font-semibold text-stone-500 uppercase tracking-wider mb-1">Classe para comparacao</label>
            <select
              value={compareClass}
              onChange={(e) => setCompareClass(e.target.value)}
              className="px-3 py-2 rounded-lg border border-stone-200 text-sm bg-white focus:ring-2 focus:ring-primary-500/30 focus:border-primary-300"
            >
              <option value="residencial">Residencial</option>
              <option value="comercial">Comercial</option>
              <option value="industrial">Industrial</option>
              <option value="rural">Rural</option>
            </select>
          </div>
        </div>

        <div className="flex flex-wrap gap-2 mb-6">
          {concessionsList.map(c => (
            <button
              key={c.id}
              onClick={() => toggleCompareId(c.id)}
              className={`px-3 py-1.5 rounded-lg text-xs font-medium transition-colors ${
                compareIds.includes(c.id)
                  ? "bg-primary-600 text-white"
                  : "bg-stone-100 text-stone-600 hover:bg-stone-200"
              }`}
            >
              {c.trading_name || c.name}
            </button>
          ))}
        </div>

        {compareIds.length >= 2 && compareChartData.length > 0 && (
          <>
            <ResponsiveContainer width="100%" height={350}>
              <BarChart data={compareChartData}>
                <CartesianGrid strokeDasharray="3 3" stroke="#e7e5e4" />
                <XAxis dataKey="name" tick={{ fontSize: 10 }} />
                <YAxis tick={{ fontSize: 11 }} />
                <Tooltip />
                <Legend />
                <Bar dataKey="TUSD" fill="#ea580c" radius={[4, 4, 0, 0]} />
                <Bar dataKey="TE" fill="#fb923c" radius={[4, 4, 0, 0]} />
              </BarChart>
            </ResponsiveContainer>

            {cheapest && mostExpensive && comparisons.length > 1 && (
              <div className="flex flex-wrap gap-4 mt-4">
                <div className="flex-1 p-3 bg-green-50 rounded-lg border border-green-200">
                  <p className="text-xs font-semibold text-green-600 uppercase">Mais barata</p>
                  <p className="font-bold text-green-800">{cheapest.concession_name}</p>
                  <p className="text-sm text-green-600">R$ {toNumber(cheapest.total_tariff).toFixed(5)}/kWh</p>
                </div>
                <div className="flex-1 p-3 bg-red-50 rounded-lg border border-red-200">
                  <p className="text-xs font-semibold text-red-600 uppercase">Mais cara</p>
                  <p className="font-bold text-red-800">{mostExpensive.concession_name}</p>
                  <p className="text-sm text-red-600">R$ {toNumber(mostExpensive.total_tariff).toFixed(5)}/kWh</p>
                </div>
              </div>
            )}
          </>
        )}

        {compareIds.length > 0 && compareIds.length < 2 && (
          <p className="text-sm text-stone-400 text-center py-4">Selecione pelo menos 2 concessionarias para comparar.</p>
        )}
      </div>
    </div>
  );
}
