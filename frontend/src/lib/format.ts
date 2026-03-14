export function formatNumber(n: number | undefined | null): string {
  if (n === undefined || n === null) return "-";
  return n.toLocaleString("pt-BR");
}

export function formatCurrency(n: number | undefined | null): string {
  if (n === undefined || n === null) return "-";
  if (Math.abs(n) >= 1_000_000_000) return `R$ ${(n / 1_000_000_000).toFixed(1).replace(".", ",")} bi`;
  if (Math.abs(n) >= 1_000_000) return `R$ ${(n / 1_000_000).toFixed(1).replace(".", ",")} mi`;
  if (Math.abs(n) >= 1_000) return `R$ ${(n / 1_000).toFixed(1).replace(".", ",")} mil`;
  return `R$ ${n.toFixed(2).replace(".", ",")}`;
}

export function formatPercent(n: number | undefined | null, decimals: number = 1): string {
  if (n === undefined || n === null) return "-";
  return `${n.toFixed(decimals).replace(".", ",")}%`;
}

export function formatMW(mw: number | undefined | null): string {
  if (mw === undefined || mw === null) return "-";
  if (Math.abs(mw) >= 1_000) return `${(mw / 1_000).toFixed(1).replace(".", ",")} GW`;
  return `${mw.toFixed(0)} MW`;
}

export function classNames(...classes: (string | boolean | undefined | null)[]): string {
  return classes.filter(Boolean).join(" ");
}

export function scoreColor(score: number): string {
  if (score >= 80) return "text-success-500";
  if (score >= 60) return "text-warning-500";
  if (score >= 40) return "text-orange-500";
  return "text-danger-500";
}

export function scoreBgColor(score: number): string {
  if (score >= 80) return "bg-success-50 text-success-600";
  if (score >= 60) return "bg-warning-50 text-warning-600";
  if (score >= 40) return "bg-orange-50 text-orange-600";
  return "bg-danger-50 text-danger-600";
}

export function toNumber(v: unknown): number {
  if (v === null || v === undefined) return 0;
  const n = Number(v);
  return isNaN(n) ? 0 : n;
}
