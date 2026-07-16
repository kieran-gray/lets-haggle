export default function ChoiceCard({
  selected,
  title,
  detail,
  onSelect,
}: {
  selected: boolean;
  title: string;
  detail: string;
  onSelect: () => void;
}) {
  return (
    <button
      type="button"
      className={`min-h-28 border p-4 text-left transition-[background-color,border-color,transform] duration-150 active:scale-[0.98] ${
        selected
          ? "border-primary bg-primary/8"
          : "border-base-300 bg-base-100 hover:border-primary/45"
      }`}
      aria-pressed={selected}
      onClick={onSelect}
    >
      <span className="flex items-start gap-3">
        <span
          className={`mt-0.5 grid size-5 shrink-0 place-items-center rounded-full border ${selected ? "border-primary" : "border-base-300"}`}
        >
          {selected && <span className="bg-primary size-2 rounded-full" />}
        </span>
        <span>
          <strong className="block text-sm font-semibold">{title}</strong>
          <span className="text-base-content/55 mt-2 block text-xs leading-5">
            {detail}
          </span>
        </span>
      </span>
    </button>
  );
}
