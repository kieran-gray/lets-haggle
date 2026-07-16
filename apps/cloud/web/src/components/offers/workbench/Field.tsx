import type { ReactNode } from "react";
import InfoTip from "./InfoTip";

export default function Field({
  label,
  info,
  children,
}: {
  label: string;
  info?: string;
  children: ReactNode;
}) {
  return (
    <label className="fieldset">
      <span className="fieldset-legend flex min-h-7 items-center gap-1.5 text-sm font-medium">
        {label}
        {info && <InfoTip label={`About ${label}`}>{info}</InfoTip>}
      </span>
      {children}
    </label>
  );
}
