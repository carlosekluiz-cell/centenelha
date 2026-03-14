"use client";

import React, { useState, useMemo } from "react";
import { useQuery } from "@tanstack/react-query";
import PageHeader from "@/components/PageHeader";
import { StatCard } from "@/components/StatCard";
import { Calculator, Sun, DollarSign, Clock, TrendingUp, Search } from "lucide-react";
import * as api from "@/lib/api";
import { formatCurrency, formatPercent } from "@/lib/format";

const SYSTEM_PRESETS = [
  { label: "Residencial (5 kWp)", value: 5 },
  { label: "Comercial (30 kWp)", value: 30 },
  { label: "Industrial (100 kWp)", value: 100 },
];

export default function PaybackPage() {
  const [municipalityId, setMunicipalityId] = useState<number | null>(null);
  const [searchTerm, setSearchTerm] = useState("");
  const [showDropdown, setShowDropdown] = useState(false);
  const [systemSize, setSystemSize] = useState(5);
  const [consumerClass, setConsumerClass] = useState("residencial");
  const [submitted, setSubmitted] = useState(false);

  const { data: dgMunicipalities } = useQuery({
    queryKey: ["dg-municipalities-search"],
    queryFn: () => api.getDgMunicipalities({ per_page: 200 }),
  });

  const municipalities = dgMunicipalities?.data || [];

  const filtered = useMemo(() => {
    if (!searchTerm || searchTerm.length < 2) return [];
    const term = searchTerm.toLowerCase();
    return municipalities
      .filter(m => (m.municipality_name || "").toLowerCase().includes(term) || (m.state_abbr || "").toLowerCase().includes(term))
      .slice(0, 15);
  }, [searchTerm, municipalities]);

  const selectedMunicipality = municipalities.find(m => m.municipality_id === municipalityId);

  const { data, isLoading, error } = useQuery({
    queryKey: ["payback", municipalityId, systemSize, consumerClass],
    queryFn: () => api.getPayback({ municipality_id: municipalityId!, system_size_kwp: systemSize, consumer_class: consumerClass }),
    enabled: submitted && municipalityId !== null,
  });

  const result = data?.data;

  return (
    <div className="space-y-6">
      <PageHeader
        icon={<Calculator className="w-6 h-6" />}
        title="Calculadora de Payback Solar"
        subtitle="Simule o retorno de investimento em geracao fotovoltaica"
      />

      {/* Input Form */}
      <div className="card p-6">
        <h3 className="text-lg font-semibold text-stone-900 mb-4">Parametros do Sistema</h3>
        <div className="grid grid-cols-1 sm:grid-cols-3 gap-4">
          {/* Municipality search */}
          <div className="relative">
            <label className="block text-xs font-semibold text-stone-500 uppercase tracking-wider mb-1">Municipio</label>
            <div className="relative">
              <Search className="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-stone-400" />
              <input
                type="text"
                value={searchTerm}
                onChange={(e) => {
                  setSearchTerm(e.target.value);
                  setShowDropdown(true);
                  setSubmitted(false);
                }}
                onFocus={() => setShowDropdown(true)}
                placeholder="Buscar municipio..."
                className="w-full pl-9 pr-3 py-2 rounded-lg border border-stone-200 text-sm bg-white focus:ring-2 focus:ring-primary-500/30 focus:border-primary-300"
              />
            </div>
            {showDropdown && filtered.length > 0 && (
              <div className="absolute z-50 mt-1 w-full bg-white border border-stone-200 rounded-lg shadow-lg max-h-60 overflow-y-auto">
                {filtered.map(m => (
                  <button
                    key={m.municipality_id}
                    className="w-full px-3 py-2 text-left text-sm hover:bg-stone-50 flex justify-between items-center"
                    onClick={() => {
                      setMunicipalityId(m.municipality_id);
                      setSearchTerm(`${m.municipality_name} - ${m.state_abbr}`);
                      setShowDropdown(false);
                    }}
                  >
                    <span className="font-medium">{m.municipality_name}</span>
                    <span className="text-stone-400 text-xs">{m.state_abbr}</span>
                  </button>
                ))}
              </div>
            )}
            {selectedMunicipality && (
              <p className="text-xs text-stone-400 mt-1">
                Score: {selectedMunicipality.opportunity_score} | Payback ref: {selectedMunicipality.simple_payback_years ? `${selectedMunicipality.simple_payback_years} anos` : "-"}
              </p>
            )}
          </div>

          {/* System size */}
          <div>
            <label className="block text-xs font-semibold text-stone-500 uppercase tracking-wider mb-1">Potencia (kWp)</label>
            <input
              type="number"
              value={systemSize}
              onChange={(e) => { setSystemSize(Number(e.target.value)); setSubmitted(false); }}
              min={1}
              max={1000}
              className="w-full px-3 py-2 rounded-lg border border-stone-200 text-sm bg-white focus:ring-2 focus:ring-primary-500/30 focus:border-primary-300"
            />
            <div className="flex gap-1.5 mt-2">
              {SYSTEM_PRESETS.map(p => (
                <button
                  key={p.value}
                  onClick={() => { setSystemSize(p.value); setSubmitted(false); }}
                  className={`px-2 py-1 text-xs rounded-md transition-colors ${
                    systemSize === p.value
                      ? "bg-primary-100 text-primary-700 font-semibold"
                      : "bg-stone-100 text-stone-500 hover:bg-stone-200"
                  }`}
                >
                  {p.label}
                </button>
              ))}
            </div>
          </div>

          {/* Consumer class */}
          <div>
            <label className="block text-xs font-semibold text-stone-500 uppercase tracking-wider mb-1">Classe</label>
            <select
              value={consumerClass}
              onChange={(e) => { setConsumerClass(e.target.value); setSubmitted(false); }}
              className="w-full px-3 py-2 rounded-lg border border-stone-200 text-sm bg-white focus:ring-2 focus:ring-primary-500/30 focus:border-primary-300"
            >
              <option value="residencial">Residencial</option>
              <option value="comercial">Comercial</option>
              <option value="industrial">Industrial</option>
              <option value="rural">Rural</option>
            </select>
          </div>
        </div>
        <button
          onClick={() => setSubmitted(true)}
          disabled={isLoading || municipalityId === null}
          className="mt-4 px-6 py-2.5 bg-primary-600 text-white rounded-lg font-semibold hover:bg-primary-700 transition-colors disabled:opacity-50"
        >
          {isLoading ? "Calculando..." : "Calcular Payback"}
        </button>
        {municipalityId === null && submitted && (
          <p className="text-sm text-danger-500 mt-2">Selecione um municipio primeiro.</p>
        )}
      </div>

      {/* Results */}
      {result && (
        <>
          <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4 animate-stagger">
            <StatCard
              label="Payback Simples"
              value={`${result.simple_payback_years.toFixed(1)} anos`}
              icon={<Clock className="w-5 h-5" />}
              accentColor="primary"
            />
            <StatCard
              label="TIR (IRR)"
              value={formatPercent(result.irr * 100)}
              icon={<TrendingUp className="w-5 h-5" />}
              accentColor="success"
            />
            <StatCard
              label="Economia Mensal"
              value={formatCurrency(result.monthly_savings_brl)}
              icon={<DollarSign className="w-5 h-5" />}
              accentColor="warning"
            />
            <StatCard
              label="Economia 25 Anos"
              value={formatCurrency(result.total_25yr_savings)}
              icon={<Sun className="w-5 h-5" />}
              accentColor="danger"
            />
          </div>

          <div className="card p-6">
            <h3 className="text-lg font-semibold text-stone-900 mb-4">Detalhes</h3>
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
              <div className="flex justify-between py-2 border-b border-stone-100">
                <span className="text-stone-600">Custo do Sistema</span>
                <span className="font-semibold">{formatCurrency(result.system_cost_brl)}</span>
              </div>
              <div className="flex justify-between py-2 border-b border-stone-100">
                <span className="text-stone-600">Geracao Anual</span>
                <span className="font-semibold">{result.annual_generation_kwh.toFixed(0)} kWh</span>
              </div>
              <div className="flex justify-between py-2 border-b border-stone-100">
                <span className="text-stone-600">LCOE</span>
                <span className="font-semibold">R$ {result.lcoe.toFixed(4)}/kWh</span>
              </div>
              <div className="flex justify-between py-2 border-b border-stone-100">
                <span className="text-stone-600">TUSD Fio B (anual)</span>
                <span className="font-semibold">{formatCurrency(result.tusd_fio_b_annual_cost)}</span>
              </div>
            </div>
          </div>
        </>
      )}

      {error && (
        <div className="card p-6 border-l-4 border-l-danger-500">
          <p className="text-danger-600 font-medium">Erro ao calcular: {(error as Error).message}</p>
        </div>
      )}
    </div>
  );
}
