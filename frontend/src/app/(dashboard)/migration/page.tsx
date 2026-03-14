"use client";

import React, { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import PageHeader from "@/components/PageHeader";
import { StatCard } from "@/components/StatCard";
import { ArrowRightLeft, DollarSign, TrendingDown, CheckCircle, Clock } from "lucide-react";
import * as api from "@/lib/api";
import { formatCurrency, formatPercent } from "@/lib/format";

const VOLTAGE_LEVELS = [
  { label: "Selecione (opcional)", value: "" },
  { label: "A1 (>= 230 kV)", value: "A1" },
  { label: "A2 (88-138 kV)", value: "A2" },
  { label: "A3 (69 kV)", value: "A3" },
  { label: "A3a (30-44 kV)", value: "A3a" },
  { label: "A4 (2,3-25 kV)", value: "A4" },
  { label: "AS (subterraneo)", value: "AS" },
];

export default function MigrationPage() {
  const [demandKw, setDemandKw] = useState(500);
  const [consumptionKwh, setConsumptionKwh] = useState(100000);
  const [concessionId, setConcessionId] = useState(1);
  const [voltageLevel, setVoltageLevel] = useState("");
  const [submitted, setSubmitted] = useState(false);

  const { data: concessions } = useQuery({
    queryKey: ["concessions-list-mig"],
    queryFn: () => api.getConcessions({ per_page: 100 }),
  });

  const { data, isLoading, error } = useQuery({
    queryKey: ["migration", demandKw, consumptionKwh, concessionId, voltageLevel],
    queryFn: () => api.calculateMigration({
      demand_kw: demandKw,
      consumption_kwh: consumptionKwh,
      concession_id: concessionId,
      voltage_level: voltageLevel || undefined,
    }),
    enabled: submitted,
  });

  const result = data?.data;

  return (
    <div className="space-y-6">
      <PageHeader
        icon={<ArrowRightLeft className="w-6 h-6" />}
        title="Migracao para Mercado Livre (ACL)"
        subtitle="Simule a economia ao migrar do mercado cativo para o livre"
      />

      {/* Input */}
      <div className="card p-6">
        <h3 className="text-lg font-semibold text-stone-900 mb-4">Parametros do Consumidor</h3>
        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
          <div>
            <label className="block text-xs font-semibold text-stone-500 uppercase tracking-wider mb-1">Demanda (kW)</label>
            <input
              type="number"
              value={demandKw}
              onChange={(e) => { setDemandKw(Number(e.target.value)); setSubmitted(false); }}
              min={1}
              className="w-full px-3 py-2 rounded-lg border border-stone-200 text-sm bg-white focus:ring-2 focus:ring-primary-500/30 focus:border-primary-300"
            />
          </div>
          <div>
            <label className="block text-xs font-semibold text-stone-500 uppercase tracking-wider mb-1">Consumo Mensal (kWh)</label>
            <input
              type="number"
              value={consumptionKwh}
              onChange={(e) => { setConsumptionKwh(Number(e.target.value)); setSubmitted(false); }}
              min={1}
              className="w-full px-3 py-2 rounded-lg border border-stone-200 text-sm bg-white focus:ring-2 focus:ring-primary-500/30 focus:border-primary-300"
            />
          </div>
          <div>
            <label className="block text-xs font-semibold text-stone-500 uppercase tracking-wider mb-1">Concessionaria</label>
            <select
              value={concessionId}
              onChange={(e) => { setConcessionId(Number(e.target.value)); setSubmitted(false); }}
              className="w-full px-3 py-2 rounded-lg border border-stone-200 text-sm bg-white focus:ring-2 focus:ring-primary-500/30 focus:border-primary-300"
            >
              {(concessions?.data || []).map((c) => (
                <option key={c.id} value={c.id}>{c.trading_name || c.name}</option>
              ))}
              {(!concessions?.data || concessions.data.length === 0) && (
                <option value={1}>Concessionaria 1</option>
              )}
            </select>
          </div>
          <div>
            <label className="block text-xs font-semibold text-stone-500 uppercase tracking-wider mb-1">Nivel de Tensao</label>
            <select
              value={voltageLevel}
              onChange={(e) => { setVoltageLevel(e.target.value); setSubmitted(false); }}
              className="w-full px-3 py-2 rounded-lg border border-stone-200 text-sm bg-white focus:ring-2 focus:ring-primary-500/30 focus:border-primary-300"
            >
              {VOLTAGE_LEVELS.map(v => (
                <option key={v.value} value={v.value}>{v.label}</option>
              ))}
            </select>
          </div>
        </div>
        <button
          onClick={() => setSubmitted(true)}
          disabled={isLoading}
          className="mt-4 px-6 py-2.5 bg-primary-600 text-white rounded-lg font-semibold hover:bg-primary-700 transition-colors disabled:opacity-50"
        >
          {isLoading ? "Calculando..." : "Simular Migracao"}
        </button>
      </div>

      {/* Results */}
      {result && (
        <>
          <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4 animate-stagger">
            <StatCard
              label="Economia Anual"
              value={formatCurrency(result.annual_savings_brl)}
              sub={formatPercent(result.savings_pct) + " de reducao"}
              trend="up"
              icon={<TrendingDown className="w-5 h-5" />}
              accentColor="success"
            />
            <StatCard
              label="Custo Cativo (Anual)"
              value={formatCurrency(result.current_annual_cost_brl)}
              icon={<DollarSign className="w-5 h-5" />}
              accentColor="danger"
            />
            <StatCard
              label="Custo ACL (Anual)"
              value={formatCurrency(result.free_market_annual_cost_brl)}
              icon={<DollarSign className="w-5 h-5" />}
              accentColor="primary"
            />
            <StatCard
              label="Payback Migracao"
              value={`${result.migration_payback_months} meses`}
              icon={<Clock className="w-5 h-5" />}
              accentColor="warning"
            />
          </div>

          {result.recommended && (
            <div className="card p-4 border-l-4 border-l-success-500 flex items-center gap-3">
              <CheckCircle className="w-6 h-6 text-success-500 shrink-0" />
              <div>
                <p className="font-semibold text-stone-900">Migracao Recomendada</p>
                <p className="text-sm text-stone-600">
                  Com demanda de {result.demand_kw} kW e consumo de {result.consumption_kwh.toLocaleString("pt-BR")} kWh/mes,
                  a migracao para o mercado livre e economicamente viavel.
                </p>
              </div>
            </div>
          )}
        </>
      )}

      {error && (
        <div className="card p-6 border-l-4 border-l-danger-500">
          <p className="text-danger-600 font-medium">Erro: {(error as Error).message}</p>
        </div>
      )}
    </div>
  );
}
