import { useEffect, useId, useRef, useState, type ReactNode } from "react";

export default function InfoTip({
  label,
  children,
}: {
  label: string;
  children: ReactNode;
}) {
  const id = useId();
  const [open, setOpen] = useState(false);
  const root = useRef<HTMLSpanElement>(null);

  useEffect(() => {
    if (!open) return;
    const close = (event: KeyboardEvent | MouseEvent) => {
      if (event instanceof KeyboardEvent && event.key !== "Escape") return;
      if (
        event instanceof MouseEvent &&
        root.current?.contains(event.target as Node)
      )
        return;
      setOpen(false);
    };
    document.addEventListener("keydown", close);
    document.addEventListener("pointerdown", close);
    return () => {
      document.removeEventListener("keydown", close);
      document.removeEventListener("pointerdown", close);
    };
  }, [open]);

  return (
    <span
      ref={root}
      className="relative inline-flex"
      onMouseEnter={() => setOpen(true)}
      onMouseLeave={() => setOpen(false)}
    >
      <button
        type="button"
        className="text-base-content/45 hover:text-primary focus-visible:outline-primary grid size-11 place-items-center rounded-full focus-visible:outline-2 focus-visible:outline-offset-2"
        aria-label={label}
        aria-expanded={open}
        aria-controls={id}
        onClick={(event) => {
          event.preventDefault();
          setOpen((current) => !current);
        }}
      >
        <span className="border-base-300 grid size-4 place-items-center rounded-full border font-mono text-[10px]">
          i
        </span>
      </button>
      {open && (
        <span
          id={id}
          role="tooltip"
          className="border-base-300 bg-base-100 text-base-content absolute top-10 left-1/2 z-30 w-64 -translate-x-1/2 border p-3 text-xs leading-5 normal-case shadow-sm"
        >
          {children}
        </span>
      )}
    </span>
  );
}
