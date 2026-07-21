import { useEffect, useId, useRef, useState } from "react";
import Icon from "@/components/Icon";

export interface SelectMenuOption {
  value: string;
  label: string;
  disabled?: boolean;
}

export default function SelectMenu({
  label,
  value,
  options,
  disabled = false,
  required = false,
  onChange,
}: {
  label: string;
  value: string;
  options: SelectMenuOption[];
  disabled?: boolean;
  required?: boolean;
  onChange: (value: string) => void;
}) {
  const id = useId();
  const [open, setOpen] = useState(false);
  const [highlighted, setHighlighted] = useState(-1);
  const root = useRef<HTMLDivElement>(null);
  const trigger = useRef<HTMLButtonElement>(null);
  const optionRefs = useRef<Array<HTMLButtonElement | null>>([]);
  const selectedIndex = options.findIndex((option) => option.value === value);
  const selected = options[selectedIndex] ?? options[0];

  const enabledIndices = options.flatMap((option, index) =>
    option.disabled ? [] : [index],
  );

  const focusOption = (index: number) => {
    setHighlighted(index);
    optionRefs.current[index]?.focus();
  };

  const openMenu = (preferLast = false) => {
    const fallback = preferLast ? enabledIndices.at(-1) : enabledIndices.at(0);
    const initial =
      selectedIndex >= 0 && !options[selectedIndex]?.disabled
        ? selectedIndex
        : fallback;
    setHighlighted(initial === -1 || initial === undefined ? -1 : initial);
    setOpen(true);
  };

  const closeMenu = (returnFocus = false) => {
    setOpen(false);
    if (returnFocus)
      window.requestAnimationFrame(() => trigger.current?.focus());
  };

  const move = (direction: 1 | -1) => {
    if (!enabledIndices.length) return;
    const current = enabledIndices.indexOf(highlighted);
    const next =
      current === -1
        ? direction === 1
          ? 0
          : enabledIndices.length - 1
        : (current + direction + enabledIndices.length) % enabledIndices.length;
    focusOption(enabledIndices[next]);
  };

  useEffect(() => {
    if (!open || highlighted < 0) return;
    const frame = window.requestAnimationFrame(() =>
      optionRefs.current[highlighted]?.focus(),
    );
    return () => window.cancelAnimationFrame(frame);
  }, [highlighted, open]);

  useEffect(() => {
    if (!open) return;
    const closeOnPointerDown = (event: PointerEvent) => {
      if (!root.current?.contains(event.target as Node)) closeMenu();
    };
    document.addEventListener("pointerdown", closeOnPointerDown);
    return () =>
      document.removeEventListener("pointerdown", closeOnPointerDown);
  }, [open]);

  return (
    <div ref={root} className="relative">
      <button
        ref={trigger}
        type="button"
        className="border-base-300 bg-base-200 text-base-content focus-visible:border-primary focus-visible:outline-primary/30 rounded-field flex min-h-11 w-full items-center justify-between gap-3 border px-3 py-2 text-left text-sm focus-visible:outline-2 focus-visible:outline-offset-2 disabled:cursor-not-allowed disabled:opacity-45"
        disabled={disabled}
        aria-label={label}
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-controls={id}
        aria-required={required}
        onClick={(event) => {
          event.preventDefault();
          if (open) closeMenu();
          else openMenu();
        }}
        onKeyDown={(event) => {
          if (event.key === "ArrowDown" || event.key === "ArrowUp") {
            event.preventDefault();
            if (open) move(event.key === "ArrowDown" ? 1 : -1);
            else openMenu(event.key === "ArrowUp");
          }
          if (event.key === "Escape" && open) {
            event.preventDefault();
            closeMenu(true);
          }
        }}
      >
        <span className="truncate">
          {selected?.label ?? "Choose an option"}
        </span>
        <Icon
          name="chevron-down"
          className={`size-4 shrink-0 transition-transform duration-150 ${open ? "rotate-180" : ""}`}
        />
      </button>

      {open && (
        <div
          id={id}
          role="listbox"
          aria-label={label}
          className="border-base-300 bg-base-100/95 text-base-content rounded-field absolute top-full right-0 left-0 z-50 mt-1 max-h-72 overflow-y-auto border p-1 backdrop-blur-xl"
        >
          {options.map((option, index) => {
            const isSelected = option.value === value;
            return (
              <button
                key={`${option.value}-${index}`}
                ref={(element) => {
                  optionRefs.current[index] = element;
                }}
                type="button"
                role="option"
                aria-selected={isSelected}
                disabled={option.disabled}
                tabIndex={highlighted === index ? 0 : -1}
                className={`rounded-field flex min-h-10 w-full items-center gap-2 px-3 py-2 text-left text-sm focus:outline-none disabled:cursor-not-allowed disabled:opacity-40 ${
                  isSelected
                    ? "bg-primary/10 text-primary"
                    : "hover:bg-base-200 focus:bg-base-200"
                }`}
                onClick={(event) => {
                  event.preventDefault();
                  onChange(option.value);
                  closeMenu(true);
                }}
                onKeyDown={(event) => {
                  if (event.key === "ArrowDown" || event.key === "ArrowUp") {
                    event.preventDefault();
                    move(event.key === "ArrowDown" ? 1 : -1);
                  } else if (event.key === "Home") {
                    event.preventDefault();
                    const first = enabledIndices.at(0);
                    if (first !== undefined) focusOption(first);
                  } else if (event.key === "End") {
                    event.preventDefault();
                    const last = enabledIndices.at(-1);
                    if (last !== undefined) focusOption(last);
                  } else if (event.key === "Escape") {
                    event.preventDefault();
                    closeMenu(true);
                  } else if (event.key === "Tab") {
                    closeMenu();
                  }
                }}
              >
                <span className="grid size-4 shrink-0 place-items-center">
                  {isSelected && <Icon name="check" className="size-3.5" />}
                </span>
                <span>{option.label}</span>
              </button>
            );
          })}
        </div>
      )}
    </div>
  );
}
