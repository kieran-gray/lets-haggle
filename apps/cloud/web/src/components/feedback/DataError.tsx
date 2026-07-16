import Icon from "@/components/Icon";

function ErrorRing() {
  return (
    <span className="border-error text-error grid size-12 place-items-center rounded-full border-2">
      <Icon name="x" className="lh-error-glyph size-6" />
    </span>
  );
}

export function BusyOverlay({ label = "Loading" }: { label?: string }) {
  return (
    <div className="bg-base-100/60 absolute inset-0 z-20 grid place-items-center backdrop-blur-md">
      <div className="flex flex-col items-center gap-4">
        <span className="loading loading-spinner loading-lg text-base-content/30" />
        <p className="text-base-content/50 text-xs tracking-[0.18em] uppercase">
          {label}
        </p>
      </div>
    </div>
  );
}

export default function DataError({
  message = "Couldn't load data",
  detail,
  onRetry,
  retrying = false,
  inline = false,
}: {
  message?: string;
  detail?: string;
  onRetry?: () => void;
  retrying?: boolean;
  inline?: boolean;
}) {
  if (inline) {
    return (
      <div role="alert" className="alert alert-soft alert-error mb-4">
        <Icon name="warning" className="size-5 shrink-0" />
        <span className="text-sm">{message}</span>
        {onRetry && (
          <button
            type="button"
            className="btn btn-ghost btn-xs"
            onClick={onRetry}
            disabled={retrying}
          >
            {retrying ? "Retrying…" : "Retry"}
          </button>
        )}
      </div>
    );
  }

  return (
    <div
      role="alert"
      aria-live="polite"
      className="bg-base-100/60 absolute inset-0 z-20 grid place-items-center backdrop-blur-md"
    >
      <div className="flex max-w-sm flex-col items-center gap-4 px-6 text-center">
        <ErrorRing />
        <div>
          <p className="text-error text-xs tracking-[0.18em] uppercase">
            {message}
          </p>
          {detail && (
            <p className="text-base-content/50 mt-2 text-sm">{detail}</p>
          )}
        </div>
        {onRetry && (
          <button
            type="button"
            className="btn btn-sm btn-outline btn-error"
            onClick={onRetry}
            disabled={retrying}
          >
            {retrying ? "Retrying…" : "Try again"}
          </button>
        )}
      </div>
    </div>
  );
}
