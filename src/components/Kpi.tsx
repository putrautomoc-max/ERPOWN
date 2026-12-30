import type { ReactNode } from "react";

type KpiProps = { label: string; value: string; delta: string; icon: ReactNode; tone: string };

export default function Kpi({ label, value, delta, icon, tone }: KpiProps) {
  return (
    <div className="kpi-card">
      <div className="kpi-top">
        <span>{label}</span>
        <i className={"kpi-icon " + tone}>{icon}</i>
      </div>
      <strong>{value}</strong>
      <small>{delta}</small>
    </div>
  );
}
