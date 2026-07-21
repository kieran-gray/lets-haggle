export const offerStages = [
  { label: "Product", short: "Product", slug: "product" },
  { label: "Offer details", short: "Details", slug: "offer-details" },
  { label: "Flexibility", short: "Flexibility", slug: "flexibility" },
  {
    label: "Customer access",
    short: "Access",
    slug: "customer-access",
  },
  { label: "Review", short: "Review", slug: "review" },
] as const;

export default function StageRail({
  stage,
  goTo,
}: {
  stage: number;
  goTo: (stage: number) => void;
}) {
  return (
    <aside className="hidden lg:block">
      <nav className="sticky top-20" aria-label="Offer setup progress">
        <ol className="space-y-1">
          {offerStages.map((item, index) => (
            <li key={item.label}>
              <button
                type="button"
                className={`flex min-h-11 w-full items-center gap-3 px-2 text-left text-sm transition-colors ${
                  stage === index
                    ? "text-primary font-semibold"
                    : "text-base-content/55 hover:text-base-content"
                }`}
                aria-current={stage === index ? "step" : undefined}
                onClick={() => goTo(index)}
              >
                <span
                  className={`grid size-8 shrink-0 place-items-center border font-mono text-xs ${
                    stage === index
                      ? "border-primary bg-primary text-primary-content"
                      : index < stage
                        ? "border-primary/30 bg-primary/8 text-primary"
                        : "border-base-300 bg-base-100"
                  }`}
                >
                  {index < stage ? "✓" : index + 1}
                </span>
                {item.label}
              </button>
            </li>
          ))}
        </ol>
      </nav>
    </aside>
  );
}
