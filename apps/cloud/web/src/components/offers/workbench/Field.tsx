import type { ReactNode } from "react";
import InfoTip from "./InfoTip";

export default function Field({
  label,
  info,
  requirement,
  children,
}: {
  label: string;
  info?: string;
  requirement?: "required" | "activation";
  children: ReactNode;
}) {
  return (
    <label className="grid gap-1.5 py-1">
      <span className="flex h-11 items-center justify-between gap-2 text-sm font-medium">
        <span className="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1">
          <span>{label}</span>
          {requirement && (
            <span className="text-primary font-mono text-[9px] font-semibold tracking-[0.1em] uppercase">
              {requirement === "activation"
                ? "Required to activate"
                : "Required"}
            </span>
          )}
        </span>
        {info && <InfoTip label={`About ${label}`}>{info}</InfoTip>}
      </span>
      {children}
    </label>
  );
}
