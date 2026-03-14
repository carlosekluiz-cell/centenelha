const API_BASE = process.env.NEXT_PUBLIC_API_URL || "http://localhost:8081";

interface RequestOptions {
  method?: string;
  body?: unknown;
  params?: Record<string, string | number | undefined>;
}

async function request<T>(path: string, options: RequestOptions = {}): Promise<T> {
  const { method = "GET", body, params } = options;

  let url = `${API_BASE}${path}`;
  if (params) {
    const searchParams = new URLSearchParams();
    Object.entries(params).forEach(([key, value]) => {
      if (value !== undefined && value !== null && value !== "") {
        searchParams.set(key, String(value));
      }
    });
    const qs = searchParams.toString();
    if (qs) url += `?${qs}`;
  }

  const headers: Record<string, string> = { "Content-Type": "application/json" };

  const res = await fetch(url, {
    method,
    headers,
    body: body ? JSON.stringify(body) : undefined,
  });

  if (!res.ok) {
    const text = await res.text().catch(() => "Unknown error");
    throw new Error(`API ${res.status}: ${text}`);
  }

  return res.json();
}

// ============================================
// TYPES
// ============================================

export interface PaginatedResponse<T> {
  data: T[];
  total: number;
  page: number;
  per_page: number;
}

export interface ApiResponse<T> {
  data: T;
}

export interface PowerPlant {
  id: number;
  aneel_code: string;
  name: string | null;
  owner: string | null;
  fuel_type: string | null;
  capacity_kw: number | null;
  capacity_granted_kw: number | null;
  status: string | null;
  connection_type: string | null;
  municipality_id: number | null;
  commissioning_date: string | null;
  source: string | null;
}

export interface DistributionConcession {
  id: number;
  name: string;
  trading_name: string | null;
  cnpj: string | null;
  concession_area: string | null;
  states: string[] | null;
  consumers_total: number | null;
  consumers_residential: number | null;
  consumers_commercial: number | null;
  consumers_industrial: number | null;
  network_km: number | null;
  source: string | null;
}

export interface DgMarketIntelligence {
  id: number;
  municipality_id: number;
  concession_id: number | null;
  computed_date: string;
  municipality_name: string | null;
  state_abbr: string | null;
  installations_total: number | null;
  capacity_total_kw: number | null;
  penetration_pct: number | null;
  growth_rate_mom: number | null;
  growth_rate_yoy: number | null;
  installations_last_30d: number | null;
  installations_last_90d: number | null;
  avg_system_size_kw: number | null;
  residential_pct: number | null;
  commercial_pct: number | null;
  industrial_pct: number | null;
  rural_pct: number | null;
  local_tariff_avg: number | null;
  simple_payback_years: number | null;
  lcoe_brl_kwh: number | null;
  market_potential_households: number | null;
  market_saturation_pct: number | null;
  opportunity_score: number | null;
  competition_density: number | null;
}

export interface TariffStructure {
  id: number;
  concession_id: number;
  effective_date: string | null;
  consumer_class: string | null;
  subgroup: string | null;
  tariff_energy: number | null;
  tariff_tusd: number | null;
  tariff_demand: number | null;
  tariff_peak: number | null;
  tariff_offpeak: number | null;
  tusd_fio_b: number | null;
  source: string | null;
}

export interface EnergyPrice {
  id: number | null;
  ts: string;
  subsystem: string;
  pld_brl_mwh: number;
  cmo_brl_mwh: number | null;
}

export interface OnsGeneration {
  ts: string;
  subsystem: string;
  hydro_mw: number | null;
  thermal_mw: number | null;
  wind_mw: number | null;
  solar_mw: number | null;
  nuclear_mw: number | null;
  total_mw: number | null;
}

export interface Reservoir {
  id: number;
  ons_code: string | null;
  name: string | null;
  basin: string | null;
  subsystem: string | null;
  useful_volume_hm3: number | null;
  max_storage_mwmonth: number | null;
  source: string | null;
}

export interface ReservoirLevel {
  ts: string;
  reservoir_id: number;
  reservoir_name: string | null;
  stored_energy_pct: number | null;
  stored_volume_hm3: number | null;
  inflow_m3s: number | null;
}

export interface GenDaily {
  day: string;
  subsystem: string;
  avg_hydro_mw: number | null;
  avg_thermal_mw: number | null;
  avg_wind_mw: number | null;
  avg_solar_mw: number | null;
  avg_nuclear_mw: number | null;
  avg_total_mw: number | null;
  peak_total_mw: number | null;
  min_total_mw: number | null;
}

export interface PldDaily {
  day: string;
  subsystem: string;
  avg_pld: number;
  max_pld: number;
  min_pld: number;
}

export interface PldWeekly {
  week: string;
  subsystem: string;
  avg_pld: number | null;
  max_pld: number | null;
  min_pld: number | null;
}

export interface PldSummary {
  subsystem: string;
  date_from: string;
  date_to: string;
  count: number;
  mean: number;
  median: number;
  std_dev: number;
  min: number;
  max: number;
  p10: number;
  p25: number;
  p75: number;
  p90: number;
  volatility_daily: number;
}

export interface PaybackResult {
  simple_payback_years: number;
  irr: number;
  monthly_savings_brl: number;
  lcoe: number;
  total_25yr_savings: number;
  system_cost_brl: number;
  annual_generation_kwh: number;
  tusd_fio_b_annual_cost: number;
}

export interface MigrationResult {
  current_annual_cost_brl: number;
  free_market_annual_cost_brl: number;
  annual_savings_brl: number;
  savings_pct: number;
  migration_payback_months: number;
  recommended: boolean;
  demand_kw: number;
  consumption_kwh: number;
}

export interface TariffComparison {
  concession_id: number;
  concession_name: string;
  consumer_class: string;
  tariff_tusd: number | null;
  tariff_energy: number | null;
  total_tariff: number | null;
}

export interface ConcessionIntelligence {
  id: number;
  concession_id: number | null;
  computed_date: string;
  dec_actual: number | null;
  fec_actual: number | null;
  dec_target: number | null;
  fec_target: number | null;
  dec_compliance: boolean | null;
  fec_compliance: boolean | null;
  dec_trend: string | null;
  fec_trend: string | null;
  dg_installations: number | null;
  dg_capacity_mw: number | null;
  dg_penetration_pct: number | null;
  dg_growth_rate_yoy: number | null;
  dg_revenue_impact_pct: number | null;
  reverse_flow_risk: number | null;
  tariff_adequacy_score: number | null;
  operational_efficiency_score: number | null;
  investment_adequacy_score: number | null;
  overall_health_score: number | null;
  risk_score: number | null;
  next_tariff_review_date: string | null;
}

// ============================================
// API FUNCTIONS
// ============================================

export async function getPlants(params?: { per_page?: number; page?: number; fuel_type?: string }) {
  return request<PaginatedResponse<PowerPlant>>("/api/v1/plants", { params });
}

export async function getConcessions(params?: { per_page?: number; page?: number }) {
  return request<PaginatedResponse<DistributionConcession>>("/api/v1/concessions", { params });
}

export async function getConcessionHealth(id: number) {
  return request<ApiResponse<ConcessionIntelligence>>(`/api/v1/concessions/${id}/health`);
}

export async function getDgMunicipalities(params?: { per_page?: number; page?: number; min_score?: number; state?: string }) {
  return request<PaginatedResponse<DgMarketIntelligence>>("/api/v1/dg/municipalities", { params });
}

export async function getDgOpportunities(params?: { per_page?: number; page?: number }) {
  return request<PaginatedResponse<DgMarketIntelligence>>("/api/v1/dg/opportunities", { params });
}

export async function getPayback(params: { municipality_id: number; system_size_kwp: number; consumer_class?: string }) {
  return request<ApiResponse<PaybackResult>>("/api/v1/dg/payback", { params });
}

export async function getTariffs(concessionId: number, params?: { consumer_class?: string }) {
  return request<ApiResponse<TariffStructure[]>>(`/api/v1/tariffs/${concessionId}`, { params });
}

export async function compareTariffs(concessionIds: number[], consumerClass?: string) {
  return request<ApiResponse<TariffComparison[]>>("/api/v1/tariffs/compare", {
    params: { concession_ids: concessionIds.join(","), consumer_class: consumerClass },
  });
}

export async function getPldPrices(params?: { subsystem?: string; per_page?: number; page?: number }) {
  return request<PaginatedResponse<EnergyPrice>>("/api/v1/prices/pld", { params });
}

export async function getPldDaily(params?: { subsystem?: string; date_from?: string; date_to?: string }) {
  return request<{ data: PldDaily[] }>("/api/v1/prices/pld/daily", { params });
}

export async function getPldWeekly(params?: { subsystem?: string; date_from?: string; date_to?: string }) {
  return request<{ data: PldWeekly[] }>("/api/v1/prices/pld/weekly", { params });
}

export async function getPldSummary(params?: { subsystem?: string; date_from?: string; date_to?: string }) {
  return request<ApiResponse<PldSummary>>("/api/v1/prices/pld/summary", { params });
}

export async function getGeneration(params?: { per_page?: number; page?: number }) {
  return request<PaginatedResponse<OnsGeneration>>("/api/v1/generation", { params });
}

export async function getGenerationDaily(params?: { subsystem?: string }) {
  return request<{ data: GenDaily[] }>("/api/v1/generation/daily", { params });
}

export async function getReservoirs(params?: { per_page?: number; page?: number }) {
  return request<PaginatedResponse<Reservoir>>("/api/v1/reservoirs", { params });
}

export async function getReservoirLevels(params?: { reservoir_id?: number; subsystem?: string; per_page?: number }) {
  return request<ApiResponse<ReservoirLevel[]>>("/api/v1/reservoirs/levels", { params });
}

export async function calculateMigration(params: { demand_kw: number; consumption_kwh: number; concession_id: number; voltage_level?: string }) {
  return request<ApiResponse<MigrationResult>>("/api/v1/migration/calculate", { params });
}
