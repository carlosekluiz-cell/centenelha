#!/usr/bin/env python3
"""
CENTELHA Full Brazil Data Seeder
=================================
Fetches real municipality data from IBGE + GitHub coordinates,
generates proportional DG intelligence, solar potential, power plants,
and pipes SQL to stdout for execution via psql.

Usage:
    python3 scripts/seed_full_brazil.py > /tmp/full_brazil.sql
    cat /tmp/full_brazil.sql | sudo docker exec -i centelha-postgres psql -U centelha -d centelha
"""

import json
import csv
import gzip
import io
import sys
import random
import urllib.request
from datetime import date, timedelta
from collections import defaultdict

random.seed(42)  # Reproducible

# ---------------------------------------------------------------------------
# Data source URLs
# ---------------------------------------------------------------------------
IBGE_MUNICIPIOS_URL = (
    "https://servicodados.ibge.gov.br/api/v1/localidades/municipios?view=nivelado"
)
COORDS_CSV_URL = (
    "https://raw.githubusercontent.com/kelvins/Municipios-Brasileiros/main/csv/municipios.csv"
)
IBGE_POPULATION_URL = (
    "https://servicodados.ibge.gov.br/api/v3/agregados/6579/periodos/2021"
    "/variaveis/9324?localidades=N6[all]"
)

# ---------------------------------------------------------------------------
# State solar reference values (from crates/centelha-ingest/src/inmet_solar.rs:28-57)
# (GHI, DNI, DHI, optimal_tilt, annual_yield_kwh_kwp)
# ---------------------------------------------------------------------------
STATE_SOLAR = {
    "AC": (4.5, 3.8, 2.2, 10.0, 1350.0),
    "AL": (5.4, 4.8, 2.4, 9.5, 1620.0),
    "AM": (4.3, 3.5, 2.3, 3.0, 1290.0),
    "AP": (4.6, 3.9, 2.3, 2.0, 1380.0),
    "BA": (5.5, 5.2, 2.3, 13.0, 1650.0),
    "CE": (5.6, 5.0, 2.5, 5.0, 1680.0),
    "DF": (5.2, 4.8, 2.2, 15.5, 1560.0),
    "ES": (4.9, 4.2, 2.3, 20.0, 1470.0),
    "GO": (5.3, 4.9, 2.2, 16.0, 1590.0),
    "MA": (5.2, 4.5, 2.5, 5.0, 1560.0),
    "MG": (5.3, 4.9, 2.3, 19.0, 1590.0),
    "MS": (5.1, 4.6, 2.2, 22.0, 1530.0),
    "MT": (5.0, 4.4, 2.3, 15.0, 1500.0),
    "PA": (4.5, 3.7, 2.4, 3.0, 1350.0),
    "PB": (5.6, 5.1, 2.4, 7.0, 1680.0),
    "PE": (5.4, 4.9, 2.4, 8.0, 1620.0),
    "PI": (5.5, 5.0, 2.4, 7.0, 1650.0),
    "PR": (4.8, 4.2, 2.1, 25.0, 1440.0),
    "RJ": (4.8, 4.0, 2.3, 23.0, 1440.0),
    "RN": (5.7, 5.2, 2.4, 6.0, 1710.0),
    "RO": (4.6, 3.9, 2.3, 10.0, 1380.0),
    "RR": (4.7, 4.0, 2.3, 3.0, 1410.0),
    "RS": (4.6, 4.0, 2.0, 29.0, 1380.0),
    "SC": (4.5, 3.8, 2.0, 27.0, 1350.0),
    "SE": (5.3, 4.7, 2.4, 11.0, 1590.0),
    "SP": (4.9, 4.3, 2.2, 23.5, 1470.0),
    "TO": (5.1, 4.5, 2.4, 10.0, 1530.0),
}

# ---------------------------------------------------------------------------
# State → primary concession name (matches existing DB names)
# ---------------------------------------------------------------------------
STATE_CONCESSION = {
    "AC": "Energisa Acre",
    "AL": "Equatorial Alagoas",
    "AM": "Amazonas Energia",
    "AP": "CEA Equatorial",
    "BA": "Neoenergia Coelba",
    "CE": "Enel Distribuicao Ceara",
    "DF": "CEB Distribuicao",
    "ES": "EDP Espirito Santo",
    "GO": "Enel Distribuicao Goias",
    "MA": "Equatorial Maranhao",
    "MG": "CEMIG Distribuicao",       # id=3 uses different name; we'll resolve by state
    "MS": "Energisa Mato Grosso do Sul",
    "MT": "Energisa Mato Grosso",
    "PA": "Equatorial Para",
    "PB": "Energisa Paraiba",
    "PE": "Neoenergia Celpe",
    "PI": "Equatorial Piaui",
    "PR": "Copel Distribuicao",
    "RJ": "Enel Distribuicao Rio",
    "RN": "Neoenergia Cosern",
    "RO": "Energisa Rondonia",
    "RR": "Boa Vista Energia",
    "RS": "RGE Sul",
    "SC": "Celesc Distribuicao",
    "SE": "Energisa Sergipe",
    "SP": "Enel Distribuicao Sao Paulo",
    "TO": "Energisa Tocantins",
}

# State full names (IBGE uses these)
STATE_ABBR_MAP = {
    "Rondônia": "RO", "Rondonia": "RO",
    "Acre": "AC",
    "Amazonas": "AM",
    "Roraima": "RR",
    "Pará": "PA", "Para": "PA",
    "Amapá": "AP", "Amapa": "AP",
    "Tocantins": "TO",
    "Maranhão": "MA", "Maranhao": "MA",
    "Piauí": "PI", "Piaui": "PI",
    "Ceará": "CE", "Ceara": "CE",
    "Rio Grande do Norte": "RN",
    "Paraíba": "PB", "Paraiba": "PB",
    "Pernambuco": "PE",
    "Alagoas": "AL",
    "Sergipe": "SE",
    "Bahia": "BA",
    "Minas Gerais": "MG",
    "Espírito Santo": "ES", "Espirito Santo": "ES",
    "Rio de Janeiro": "RJ",
    "São Paulo": "SP", "Sao Paulo": "SP",
    "Paraná": "PR", "Parana": "PR",
    "Santa Catarina": "SC",
    "Rio Grande do Sul": "RS",
    "Mato Grosso do Sul": "MS",
    "Mato Grosso": "MT",
    "Goiás": "GO", "Goias": "GO",
    "Distrito Federal": "DF",
}

# State names without accents (for SQL)
STATE_FULL_NAMES = {
    "AC": "Acre", "AL": "Alagoas", "AM": "Amazonas", "AP": "Amapa",
    "BA": "Bahia", "CE": "Ceara", "DF": "Distrito Federal",
    "ES": "Espirito Santo", "GO": "Goias", "MA": "Maranhao",
    "MG": "Minas Gerais", "MS": "Mato Grosso do Sul", "MT": "Mato Grosso",
    "PA": "Para", "PB": "Paraiba", "PE": "Pernambuco", "PI": "Piaui",
    "PR": "Parana", "RJ": "Rio de Janeiro", "RN": "Rio Grande do Norte",
    "RO": "Rondonia", "RR": "Roraima", "RS": "Rio Grande do Sul",
    "SC": "Santa Catarina", "SE": "Sergipe", "SP": "Sao Paulo",
    "TO": "Tocantins",
}

# Tariff reference by state (R$/kWh residential average)
STATE_TARIFF = {
    "AC": 0.72, "AL": 0.68, "AM": 0.74, "AP": 0.65, "BA": 0.62,
    "CE": 0.59, "DF": 0.61, "ES": 0.63, "GO": 0.65, "MA": 0.67,
    "MG": 0.70, "MS": 0.66, "MT": 0.68, "PA": 0.71, "PB": 0.64,
    "PE": 0.63, "PI": 0.66, "PR": 0.58, "RJ": 0.75, "RN": 0.62,
    "RO": 0.69, "RR": 0.70, "RS": 0.64, "SC": 0.56, "SE": 0.65,
    "SP": 0.60, "TO": 0.63,
}


def sql_str(s):
    """Escape a string for SQL single quotes."""
    if s is None:
        return "NULL"
    return "'" + str(s).replace("'", "''") + "'"


def _read_response(resp):
    """Read response, decompressing gzip if needed."""
    raw = resp.read()
    if raw[:2] == b'\x1f\x8b':
        raw = gzip.decompress(raw)
    return raw


def fetch_json(url, label="data"):
    """Fetch JSON from URL with progress to stderr."""
    print(f"-- Fetching {label}...", file=sys.stderr)
    req = urllib.request.Request(url, headers={
        "User-Agent": "centelha-seeder/1.0",
        "Accept-Encoding": "gzip",
    })
    with urllib.request.urlopen(req, timeout=120) as resp:
        data = json.loads(_read_response(resp).decode("utf-8"))
    print(f"-- Got {len(data) if isinstance(data, list) else 'object'} records for {label}", file=sys.stderr)
    return data


def fetch_csv(url, label="CSV"):
    """Fetch CSV from URL, return list of dicts."""
    print(f"-- Fetching {label}...", file=sys.stderr)
    req = urllib.request.Request(url, headers={
        "User-Agent": "centelha-seeder/1.0",
        "Accept-Encoding": "gzip",
    })
    with urllib.request.urlopen(req, timeout=120) as resp:
        text = _read_response(resp).decode("utf-8")
    reader = csv.DictReader(io.StringIO(text))
    rows = list(reader)
    print(f"-- Got {len(rows)} rows for {label}", file=sys.stderr)
    return rows


# ============================================================================
# MAIN
# ============================================================================
def main():
    # ------------------------------------------------------------------
    # Fetch data sources
    # ------------------------------------------------------------------
    ibge_munis = fetch_json(IBGE_MUNICIPIOS_URL, "IBGE municipalities")
    coords_rows = fetch_csv(COORDS_CSV_URL, "GitHub coordinates")
    pop_data = fetch_json(IBGE_POPULATION_URL, "IBGE population")

    # ------------------------------------------------------------------
    # Build coords lookup: ibge_code -> (lat, lon)
    # ------------------------------------------------------------------
    coords = {}
    for row in coords_rows:
        code = row.get("codigo_ibge", "").strip()
        try:
            lat = float(row.get("latitude", 0))
            lon = float(row.get("longitude", 0))
            coords[code] = (lat, lon)
        except (ValueError, TypeError):
            pass

    # ------------------------------------------------------------------
    # Build population lookup: ibge_code -> pop
    # ------------------------------------------------------------------
    population = {}
    if isinstance(pop_data, list) and len(pop_data) > 0:
        var_data = pop_data[0]
        results = var_data.get("resultados", [])
        for result in results:
            series_list = result.get("series", [])
            for series in series_list:
                loc = series.get("localidade", {})
                loc_id = loc.get("id", "")
                vals = series.get("serie", {})
                # Get 2021 value (or latest available)
                pop_val = None
                for year in ["2021", "2020", "2019"]:
                    v = vals.get(year)
                    if v and v not in ("...", "-", "X"):
                        try:
                            pop_val = int(v)
                            break
                        except (ValueError, TypeError):
                            pass
                if pop_val and loc_id:
                    population[loc_id] = pop_val

    print(f"-- Coordinates: {len(coords)}, Population: {len(population)}", file=sys.stderr)

    # ------------------------------------------------------------------
    # Parse IBGE municipalities into clean records
    # ------------------------------------------------------------------
    municipalities = []
    seen_codes = set()

    for m in ibge_munis:
        code = str(m.get("municipio-id", ""))
        if not code or code in seen_codes:
            continue
        seen_codes.add(code)

        name = m.get("municipio-nome", "")
        state_name = m.get("UF-nome", "")
        state_abbr = m.get("UF-sigla", "")
        mesoregion = m.get("mesorregiao-nome", "")
        microregion = m.get("microrregiao-nome", "")

        if not state_abbr:
            state_abbr = STATE_ABBR_MAP.get(state_name, "")

        # Use ASCII state name
        state_full = STATE_FULL_NAMES.get(state_abbr, state_name)

        pop = population.get(code)
        lat, lon = coords.get(code, (None, None))
        households = int(pop / 3.3) if pop else None

        municipalities.append({
            "ibge_code": code,
            "name": name,
            "state": state_full,
            "state_abbr": state_abbr,
            "mesoregion": mesoregion,
            "microregion": microregion,
            "population": pop,
            "households": households,
            "latitude": lat,
            "longitude": lon,
        })

    print(f"-- Parsed {len(municipalities)} municipalities", file=sys.stderr)

    # Group by state for later use
    by_state = defaultdict(list)
    for m in municipalities:
        by_state[m["state_abbr"]].append(m)

    # ==================================================================
    # SQL OUTPUT
    # ==================================================================
    print("-- =============================================================")
    print("-- CENTELHA FULL BRAZIL SEED")
    print(f"-- Generated: {date.today()}")
    print(f"-- Municipalities: {len(municipalities)}")
    print("-- =============================================================")
    print()
    print("BEGIN;")
    print()

    # ==================================================================
    # PHASE 1: Municipalities
    # ==================================================================
    print("-- =============================================================")
    print("-- PHASE 1: All municipalities")
    print("-- =============================================================")
    print()

    BATCH = 500
    for i in range(0, len(municipalities), BATCH):
        batch = municipalities[i:i + BATCH]
        print("INSERT INTO shared.municipalities")
        print("  (ibge_code, name, state, state_abbr, mesoregion, microregion,")
        print("   population, households, latitude, longitude)")
        print("VALUES")
        lines = []
        for m in batch:
            lat_s = f"{m['latitude']:.7f}" if m["latitude"] is not None else "NULL"
            lon_s = f"{m['longitude']:.7f}" if m["longitude"] is not None else "NULL"
            pop_s = str(m["population"]) if m["population"] else "NULL"
            hh_s = str(m["households"]) if m["households"] else "NULL"

            line = (
                f"({sql_str(m['ibge_code'])}, {sql_str(m['name'])}, "
                f"{sql_str(m['state'])}, {sql_str(m['state_abbr'])}, "
                f"{sql_str(m['mesoregion'])}, {sql_str(m['microregion'])}, "
                f"{pop_s}, {hh_s}, {lat_s}, {lon_s})"
            )
            lines.append(line)
        print(",\n".join(lines))
        print("ON CONFLICT (ibge_code) DO UPDATE SET")
        print("  population = COALESCE(EXCLUDED.population, shared.municipalities.population),")
        print("  households = COALESCE(EXCLUDED.households, shared.municipalities.households),")
        print("  mesoregion = COALESCE(EXCLUDED.mesoregion, shared.municipalities.mesoregion),")
        print("  microregion = COALESCE(EXCLUDED.microregion, shared.municipalities.microregion),")
        print("  latitude = COALESCE(shared.municipalities.latitude, EXCLUDED.latitude),")
        print("  longitude = COALESCE(shared.municipalities.longitude, EXCLUDED.longitude);")
        print()

    # ==================================================================
    # PHASE 2: Missing concessions (if any)
    # ==================================================================
    print("-- =============================================================")
    print("-- PHASE 2: Missing distribution concessions")
    print("-- =============================================================")
    print()

    # Check for any state concession not in DB
    missing_concessions = [
        # (name, trading_name, states[], consumers_total)
        ("CEMIG Distribuicao", "CEMIG D", ["MG"], 8500000),
    ]

    for name, trading, states, consumers in missing_concessions:
        states_sql = "ARRAY[" + ",".join(f"'{s}'" for s in states) + "]"
        print(f"INSERT INTO centelha.distribution_concessions (name, trading_name, states, consumers_total)")
        print(f"SELECT {sql_str(name)}, {sql_str(trading)}, {states_sql}, {consumers}")
        print(f"WHERE NOT EXISTS (SELECT 1 FROM centelha.distribution_concessions WHERE name = {sql_str(name)});")
        print()

    # ==================================================================
    # PHASE 3: Solar potential for all municipalities
    # ==================================================================
    print("-- =============================================================")
    print("-- PHASE 3: Solar potential for all municipalities")
    print("-- =============================================================")
    print()

    # Build state-based solar insert using INSERT ... SELECT
    print("INSERT INTO centelha.solar_potential")
    print("  (municipality_id, avg_ghi_kwh_m2_day, avg_dni_kwh_m2_day, avg_dhi_kwh_m2_day,")
    print("   optimal_tilt_degrees, annual_yield_kwh_kwp, performance_ratio, source)")
    print("SELECT")
    print("  m.id,")
    print("  CASE m.state_abbr")
    for abbr in sorted(STATE_SOLAR.keys()):
        ghi, dni, dhi, tilt, ayield = STATE_SOLAR[abbr]
        print(f"    WHEN '{abbr}' THEN {ghi} + (random()-0.5)*0.3")
    print(f"    ELSE 4.8 + (random()-0.5)*0.3")
    print("  END,")
    print("  CASE m.state_abbr")
    for abbr in sorted(STATE_SOLAR.keys()):
        ghi, dni, dhi, tilt, ayield = STATE_SOLAR[abbr]
        print(f"    WHEN '{abbr}' THEN {dni} + (random()-0.5)*0.3")
    print(f"    ELSE 4.0 + (random()-0.5)*0.3")
    print("  END,")
    print("  CASE m.state_abbr")
    for abbr in sorted(STATE_SOLAR.keys()):
        ghi, dni, dhi, tilt, ayield = STATE_SOLAR[abbr]
        print(f"    WHEN '{abbr}' THEN {dhi} + (random()-0.5)*0.15")
    print(f"    ELSE 2.2 + (random()-0.5)*0.15")
    print("  END,")
    print("  CASE m.state_abbr")
    for abbr in sorted(STATE_SOLAR.keys()):
        ghi, dni, dhi, tilt, ayield = STATE_SOLAR[abbr]
        print(f"    WHEN '{abbr}' THEN {tilt}")
    print(f"    ELSE 15.0")
    print("  END,")
    print("  CASE m.state_abbr")
    for abbr in sorted(STATE_SOLAR.keys()):
        ghi, dni, dhi, tilt, ayield = STATE_SOLAR[abbr]
        print(f"    WHEN '{abbr}' THEN {ayield} + (random()-0.5)*60")
    print(f"    ELSE 1440.0 + (random()-0.5)*60")
    print("  END,")
    print("  0.80,")
    print("  'inpe'")
    print("FROM shared.municipalities m")
    print("ON CONFLICT (municipality_id) DO NOTHING;")
    print()

    # ==================================================================
    # PHASE 4: Distributed generation installations
    # ==================================================================
    print("-- =============================================================")
    print("-- PHASE 4: Distributed generation installations")
    print("-- =============================================================")
    print()

    # We generate DG records in Python and emit INSERT statements
    dg_records = []
    dg_seq = defaultdict(int)  # per-state sequence counter

    for m in municipalities:
        pop = m["population"] or 0
        state = m["state_abbr"]

        # Population-weighted installation count
        if pop > 500000:
            n = random.randint(15, 25)
        elif pop > 100000:
            n = random.randint(8, 15)
        elif pop > 50000:
            n = random.randint(3, 8)
        elif pop > 20000:
            n = random.randint(1, 4)
        else:
            n = random.randint(0, 2)

        concession_name = STATE_CONCESSION.get(state, "Enel Distribuicao Sao Paulo")

        for _ in range(n):
            dg_seq[state] += 1

            # Technology
            r = random.random()
            if r < 0.95:
                tech = "Fotovoltaica"
            elif r < 0.98:
                tech = "Eolica"
            else:
                tech = "Biomassa"

            # Consumer class
            r = random.random()
            if r < 0.65:
                cls = "residential"
                cap = round(random.uniform(3, 10), 2)
            elif r < 0.80:
                cls = "commercial"
                cap = round(random.uniform(20, 180), 2)
            elif r < 0.90:
                cls = "industrial"
                cap = round(random.uniform(100, 500), 2)
            else:
                cls = "rural"
                cap = round(random.uniform(10, 75), 2)

            # Connection date (weighted toward recent)
            days_ago = int(random.expovariate(1.5 / 365) * 30)  # weighted recent
            days_ago = min(days_ago, 365 * 6)  # max 6 years back
            conn_date = date(2026, 3, 1) - timedelta(days=days_ago)
            if conn_date < date(2020, 1, 1):
                conn_date = date(2020, 1, 1) + timedelta(days=random.randint(0, 365))

            aneel_code = f"DG-{state}-{dg_seq[state]:06d}"

            dg_records.append({
                "ibge_code": m["ibge_code"],
                "concession_name": concession_name,
                "aneel_code": aneel_code,
                "technology": tech,
                "capacity_kw": cap,
                "consumer_class": cls,
                "connection_date": conn_date.isoformat(),
                "num_consumer_units": random.randint(1, 3) if cls == "residential" else random.randint(1, 10),
            })

    print(f"-- Generated {len(dg_records)} DG records", file=sys.stderr)

    # Emit DG inserts in batches
    # First, create a temp table to resolve municipality_id and concession_id
    print("-- Create temp lookup for concession resolution")
    print("CREATE TEMP TABLE _concession_lookup (state_abbr VARCHAR(2), concession_name VARCHAR(255));")
    for abbr, cname in STATE_CONCESSION.items():
        print(f"INSERT INTO _concession_lookup VALUES ('{abbr}', {sql_str(cname)});")
    print()

    BATCH_DG = 500
    for i in range(0, len(dg_records), BATCH_DG):
        batch = dg_records[i:i + BATCH_DG]
        print("INSERT INTO centelha.distributed_generation")
        print("  (aneel_code, municipality_id, concession_id, technology,")
        print("   capacity_kw, consumer_class, connection_date, num_consumer_units, source)")
        print("SELECT")
        print("  v.aneel_code, m.id, c.id, v.technology,")
        print("  v.capacity_kw, v.consumer_class, v.connection_date::date, v.num_consumer_units, 'seed'")
        print("FROM (VALUES")

        lines = []
        for rec in batch:
            line = (
                f"  ({sql_str(rec['aneel_code'])}, {sql_str(rec['ibge_code'])}, "
                f"{sql_str(rec['concession_name'])}, {sql_str(rec['technology'])}, "
                f"{rec['capacity_kw']}, {sql_str(rec['consumer_class'])}, "
                f"{sql_str(rec['connection_date'])}, {rec['num_consumer_units']})"
            )
            lines.append(line)
        print(",\n".join(lines))
        print(") AS v(aneel_code, ibge_code, concession_name, technology, capacity_kw, consumer_class, connection_date, num_consumer_units)")
        print("JOIN shared.municipalities m ON m.ibge_code = v.ibge_code")
        print("LEFT JOIN centelha.distribution_concessions c ON c.name = v.concession_name;")
        print()

    # ==================================================================
    # PHASE 5: DG Market Intelligence for all municipalities
    # ==================================================================
    print("-- =============================================================")
    print("-- PHASE 5: DG market intelligence for all municipalities")
    print("-- =============================================================")
    print()

    computed_date = "2026-03-10"
    print(f"""
INSERT INTO centelha.dg_market_intelligence
  (municipality_id, concession_id, computed_date,
   installations_total, capacity_total_kw, installations_per_1000_hh,
   penetration_pct, growth_rate_yoy, installations_last_30d, installations_last_90d,
   avg_system_size_kw, residential_pct, commercial_pct, industrial_pct, rural_pct,
   local_tariff_avg, simple_payback_years, lcoe_brl_kwh,
   market_potential_households, market_saturation_pct,
   opportunity_score, competition_density)
SELECT
  m.id,
  cl.concession_id,
  '{computed_date}'::date,
  COALESCE(dg.inst_total, 0),
  COALESCE(dg.cap_total, 0),
  CASE WHEN m.households > 0
    THEN ROUND(COALESCE(dg.inst_total, 0)::numeric / m.households * 1000, 2)
    ELSE 0 END,
  -- penetration_pct
  CASE WHEN m.households > 0
    THEN LEAST(ROUND(COALESCE(dg.inst_total, 0)::numeric / m.households * 100, 2), 100)
    ELSE 0 END,
  -- growth_rate_yoy (synthetic: 15-60% based on state solar potential)
  ROUND((
    CASE m.state_abbr
""")
    for abbr in sorted(STATE_SOLAR.keys()):
        ghi = STATE_SOLAR[abbr][0]
        growth = round(15 + (ghi - 4.0) * 20 + random.uniform(-5, 5), 1)
        print(f"      WHEN '{abbr}' THEN {growth}")
    print("""      ELSE 25.0
    END
  )::numeric, 1),
  -- installations_last_30d
  GREATEST(ROUND(COALESCE(dg.inst_total, 0) * 0.08), 0)::int,
  -- installations_last_90d
  GREATEST(ROUND(COALESCE(dg.inst_total, 0) * 0.22), 0)::int,
  -- avg_system_size_kw
  CASE WHEN COALESCE(dg.inst_total, 0) > 0
    THEN ROUND(COALESCE(dg.cap_total, 0) / GREATEST(dg.inst_total, 1), 2)
    ELSE 7.5 END,
  -- pcts
  COALESCE(dg.res_pct, 65), COALESCE(dg.com_pct, 15),
  COALESCE(dg.ind_pct, 10), COALESCE(dg.rur_pct, 10),
  -- local_tariff_avg
  CASE m.state_abbr""")
    for abbr in sorted(STATE_TARIFF.keys()):
        print(f"    WHEN '{abbr}' THEN {STATE_TARIFF[abbr]}")
    print("""    ELSE 0.65
  END,
  -- simple_payback_years (function of tariff and GHI)
  ROUND((4.5 + (1.0 / GREATEST(
    CASE m.state_abbr""")
    for abbr in sorted(STATE_SOLAR.keys()):
        ghi = STATE_SOLAR[abbr][0]
        print(f"      WHEN '{abbr}' THEN {ghi}")
    print("""      ELSE 4.8
    END, 0.1)
  ) * 2.0)::numeric, 1),
  -- lcoe_brl_kwh
  ROUND((0.25 / GREATEST(
    CASE m.state_abbr""")
    for abbr in sorted(STATE_SOLAR.keys()):
        ghi = STATE_SOLAR[abbr][0]
        print(f"      WHEN '{abbr}' THEN {ghi}")
    print("""      ELSE 4.8
    END, 0.1) * 5.0
  )::numeric, 5),
  -- market_potential_households
  GREATEST(m.households - COALESCE(dg.inst_total, 0), 0),
  -- market_saturation_pct
  CASE WHEN m.households > 0
    THEN LEAST(ROUND(COALESCE(dg.inst_total, 0)::numeric / m.households * 100, 2), 100)
    ELSE 0 END,
  -- opportunity_score (from dg_intelligence.rs:196-213)
  LEAST(GREATEST(ROUND(
    (
      -- irr_score * 0.30: ((ghi - 3.0) / 3.5 * 100) clamped 0-100
      LEAST(GREATEST((COALESCE(sp.avg_ghi_kwh_m2_day, 4.8) - 3.0) / 3.5 * 100, 0), 100) * 0.30
      -- tariff_score * 0.25: ((tariff - 0.3) / 0.9 * 100) clamped 0-100
      + LEAST(GREATEST((
          CASE m.state_abbr""")
    for abbr in sorted(STATE_TARIFF.keys()):
        print(f"            WHEN '{abbr}' THEN {STATE_TARIFF[abbr]}")
    print("""            ELSE 0.65
          END - 0.3) / 0.9 * 100, 0), 100) * 0.25
      -- saturation_score * 0.20: (100 - penetration_pct) clamped 0-100
      + LEAST(GREATEST(100.0 - CASE WHEN m.households > 0
          THEN COALESCE(dg.inst_total, 0)::numeric / m.households * 100
          ELSE 0 END, 0), 100) * 0.20
      -- growth_score * 0.15: (yoy_growth / 2.0) clamped 0-100
      + LEAST(GREATEST((
          CASE m.state_abbr""")
    for abbr in sorted(STATE_SOLAR.keys()):
        ghi = STATE_SOLAR[abbr][0]
        growth = round(15 + (ghi - 4.0) * 20 + random.uniform(-5, 5), 1)
        print(f"            WHEN '{abbr}' THEN {growth}")
    print("""            ELSE 25.0
          END) / 2.0, 0), 100) * 0.15
      -- competition_score * 0.10: (100 - min(installations/100, 100))
      + LEAST(GREATEST(100.0 - LEAST(COALESCE(dg.inst_total, 0)::numeric / 100, 100), 0), 100) * 0.10
    )
  )::int, 0), 100),
  -- competition_density
  LEAST(COALESCE(dg.inst_total, 0) / 100, 100)::smallint
FROM shared.municipalities m
-- Join concession via temp lookup
LEFT JOIN LATERAL (
  SELECT dc.id as concession_id
  FROM _concession_lookup cl2
  JOIN centelha.distribution_concessions dc ON dc.name = cl2.concession_name
  WHERE cl2.state_abbr = m.state_abbr
  LIMIT 1
) cl ON true
-- Aggregate DG stats
LEFT JOIN LATERAL (
  SELECT
    COUNT(*) as inst_total,
    SUM(capacity_kw) as cap_total,
    ROUND(COUNT(*) FILTER (WHERE consumer_class = 'residential')::numeric / GREATEST(COUNT(*), 1) * 100, 1) as res_pct,
    ROUND(COUNT(*) FILTER (WHERE consumer_class = 'commercial')::numeric / GREATEST(COUNT(*), 1) * 100, 1) as com_pct,
    ROUND(COUNT(*) FILTER (WHERE consumer_class = 'industrial')::numeric / GREATEST(COUNT(*), 1) * 100, 1) as ind_pct,
    ROUND(COUNT(*) FILTER (WHERE consumer_class = 'rural')::numeric / GREATEST(COUNT(*), 1) * 100, 1) as rur_pct
  FROM centelha.distributed_generation dg2
  WHERE dg2.municipality_id = m.id
) dg ON true
-- Solar potential
LEFT JOIN centelha.solar_potential sp ON sp.municipality_id = m.id
ON CONFLICT (municipality_id, computed_date) DO NOTHING;
""")

    # ==================================================================
    # PHASE 6: Power plants
    # ==================================================================
    print("-- =============================================================")
    print("-- PHASE 6: Additional power plants")
    print("-- =============================================================")
    print()

    plant_records = []
    plant_seq = defaultdict(int)

    def add_plants(fuel_type, prefix, states, count, cap_range, name_prefix, owners):
        for _ in range(count):
            st = random.choice(states)
            state_munis = by_state.get(st, [])
            if not state_munis:
                continue
            muni = random.choice(state_munis)
            plant_seq[prefix] += 1
            code = f"PP-{prefix}-{st}-{plant_seq[prefix]:04d}"
            cap = round(random.uniform(*cap_range), 2)

            statuses = ["Operacao"] * 8 + ["Construcao"] * 2
            status = random.choice(statuses)
            conn_type = random.choice(["SIN", "Isolado"]) if st in ("AM", "RR", "AP") else "SIN"

            # Commission date
            yr = random.randint(2005, 2025)
            mo = random.randint(1, 12)
            comm_date = f"{yr}-{mo:02d}-01"

            plant_records.append({
                "aneel_code": code,
                "name": f"{name_prefix} {muni['name']}",
                "owner": random.choice(owners),
                "fuel_type": fuel_type,
                "capacity_kw": cap,
                "status": status,
                "connection_type": conn_type,
                "ibge_code": muni["ibge_code"],
                "lat": muni["latitude"],
                "lon": muni["longitude"],
                "commissioning_date": comm_date,
            })

    # ~100 small hydro
    hydro_states = ["MG", "PR", "SC", "RS", "SP", "GO", "MT", "MS", "RJ", "ES",
                    "BA", "TO", "PA", "MA", "PI", "RO", "AM", "CE"]
    add_plants("Hídrica", "UHE", hydro_states, 100, (1000, 30000),
               "PCH", ["Copel Geracao", "CEMIG GT", "Eletronorte", "AES Tiete",
                        "Engie Brasil", "Enel Green Power", "Neoenergia"])

    # ~150 wind (NE + RS concentrated)
    wind_states = ["BA"] * 5 + ["CE"] * 4 + ["RN"] * 4 + ["PI"] * 3 + ["MA"] * 2 + ["RS"] * 3 + ["PE"] * 2 + ["PB"] * 1
    add_plants("Eólica", "EOL", wind_states, 150, (10000, 150000),
               "Parque Eolico", ["Casa dos Ventos", "Omega Energia", "Engie Brasil",
                                  "Enel Green Power", "Neoenergia Renovaveis",
                                  "AES Brasil", "Voltalia"])

    # ~100 solar
    solar_states = ["MG", "BA", "PI", "CE", "SP", "GO", "MT", "MS", "RN", "PB",
                    "PE", "TO", "MA", "PR"]
    add_plants("Solar", "UFV", solar_states, 100, (5000, 200000),
               "Usina Solar", ["Enel Green Power", "Canadian Solar", "Atlas Renewable Energy",
                                 "AES Brasil", "Engie Brasil", "Omega Energia"])

    # ~50 biomass/thermal
    bio_states = ["SP"] * 5 + ["MT"] * 3 + ["MS"] * 3 + ["GO"] * 3 + ["PR"] * 3 + ["MG"] * 3 + ["AL"] * 2 + ["PE"] * 1
    add_plants("Biomassa", "UTE", bio_states, 50, (5000, 100000),
               "UTE Biomassa", ["Raizen Energia", "Cosan", "BP Bunge Bioenergia",
                                 "Sao Martinho", "Jalles Machado"])

    print(f"-- Generated {len(plant_records)} power plants", file=sys.stderr)

    # Emit plant inserts
    BATCH_PP = 200
    for i in range(0, len(plant_records), BATCH_PP):
        batch = plant_records[i:i + BATCH_PP]
        print("INSERT INTO centelha.power_plants")
        print("  (aneel_code, name, owner, fuel_type, capacity_kw, status,")
        print("   connection_type, municipality_id, location, commissioning_date, source)")
        print("SELECT")
        print("  v.aneel_code, v.name, v.owner, v.fuel_type, v.capacity_kw, v.status,")
        print("  v.connection_type, m.id,")
        print("  CASE WHEN v.lon IS NOT NULL AND v.lat IS NOT NULL")
        print("    THEN ST_SetSRID(ST_MakePoint(v.lon, v.lat), 4326) ELSE NULL END,")
        print("  v.commissioning_date::date, 'seed'")
        print("FROM (VALUES")

        lines = []
        for rec in batch:
            lat_s = f"{rec['lat']:.7f}" if rec["lat"] is not None else "NULL"
            lon_s = f"{rec['lon']:.7f}" if rec["lon"] is not None else "NULL"
            line = (
                f"  ({sql_str(rec['aneel_code'])}, {sql_str(rec['name'])}, "
                f"{sql_str(rec['owner'])}, {sql_str(rec['fuel_type'])}, "
                f"{rec['capacity_kw']}, {sql_str(rec['status'])}, "
                f"{sql_str(rec['connection_type'])}, {sql_str(rec['ibge_code'])}, "
                f"{lat_s}::numeric, {lon_s}::numeric, "
                f"{sql_str(rec['commissioning_date'])})"
            )
            lines.append(line)
        print(",\n".join(lines))
        print(") AS v(aneel_code, name, owner, fuel_type, capacity_kw, status, connection_type, ibge_code, lat, lon, commissioning_date)")
        print("JOIN shared.municipalities m ON m.ibge_code = v.ibge_code")
        print("ON CONFLICT (aneel_code) DO NOTHING;")
        print()

    # ==================================================================
    # PHASE 7: Tariffs for concessions missing tariff data
    # ==================================================================
    print("-- =============================================================")
    print("-- PHASE 7: Tariffs for concessions without tariff records")
    print("-- =============================================================")
    print()

    tariff_classes = [
        ("residencial", "B1", 0.65, 0.35, None, None, None),
        ("comercial", "B3", 0.55, 0.32, None, None, None),
        ("industrial", "A4", 0.45, 0.28, 35.0, 0.50, 0.38),
        ("rural", "B2", 0.48, 0.30, None, None, None),
    ]

    print("""
INSERT INTO centelha.tariff_structure
  (concession_id, effective_date, consumer_class, subgroup,
   tariff_energy, tariff_tusd, tariff_demand, tariff_peak, tariff_offpeak,
   bandeira_verde, bandeira_amarela, bandeira_vermelha1, bandeira_vermelha2,
   source)
SELECT
  dc.id, '2025-07-01'::date, v.consumer_class, v.subgroup,
  v.tariff_energy, v.tariff_tusd, v.tariff_demand, v.tariff_peak, v.tariff_offpeak,
  0.0, 0.01874, 0.03971, 0.09492,
  'seed'
FROM centelha.distribution_concessions dc
CROSS JOIN (VALUES
  ('residencial', 'B1', 0.65, 0.35, NULL::numeric, NULL::numeric, NULL::numeric),
  ('comercial',   'B3', 0.55, 0.32, NULL, NULL, NULL),
  ('industrial',  'A4', 0.45, 0.28, 35.0, 0.50, 0.38),
  ('rural',       'B2', 0.48, 0.30, NULL, NULL, NULL)
) AS v(consumer_class, subgroup, tariff_energy, tariff_tusd, tariff_demand, tariff_peak, tariff_offpeak)
WHERE NOT EXISTS (
  SELECT 1 FROM centelha.tariff_structure ts
  WHERE ts.concession_id = dc.id
)
ON CONFLICT (concession_id, effective_date, consumer_class, subgroup) DO NOTHING;
""")

    # ==================================================================
    # Cleanup
    # ==================================================================
    print("DROP TABLE IF EXISTS _concession_lookup;")
    print()
    print("COMMIT;")
    print()

    # Summary
    print("-- =============================================================")
    print(f"-- SEED COMPLETE: {len(municipalities)} municipalities,")
    print(f"--   {len(dg_records)} DG records, {len(plant_records)} power plants")
    print("-- =============================================================")


if __name__ == "__main__":
    main()
