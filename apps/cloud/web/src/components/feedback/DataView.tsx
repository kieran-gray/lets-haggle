import type { ReactNode } from "react";
import type { UseQueryResult } from "@tanstack/react-query";
import DataError, { BusyOverlay } from "./DataError";

/**
 * Standardises the loading / empty / error / loaded states for a query-backed
 * island, so feature components don't re-derive `show overlay?` booleans.
 *
 *  - no data yet + pending  → centered spinner
 *  - no data yet + error    → full error panel with retry
 *  - data + empty           → the `empty` node (if `isEmpty` matches)
 *  - data + background error → inline "couldn't refresh" banner above the content
 *  - data                   → `children(data)`
 *
 * Seed the query with SSR `initialData` for a flash-free first paint; then this
 * only shows the spinner/error path when there was no server data to begin with.
 */
interface DataViewProps<T> {
  query: UseQueryResult<T>;
  loadingLabel?: string;
  errorMessage?: string;
  errorDetail?: string;
  isEmpty?: (data: T) => boolean;
  empty?: ReactNode;
  skeleton?: ReactNode;
  children: (data: T) => ReactNode;
}

export default function DataView<T>({
  query,
  loadingLabel = "Loading",
  errorMessage = "Couldn't load data",
  errorDetail = "We couldn't reach the API. Check your connection and try again.",
  isEmpty,
  empty,
  skeleton,
  children,
}: DataViewProps<T>) {
  const { data, isError, isFetching } = query;
  const retry = () => void query.refetch();

  if (data === undefined) {
    if (isError) {
      return (
        <div className="relative min-h-64">
          <DataError
            message={errorMessage}
            detail={errorDetail}
            onRetry={retry}
            retrying={isFetching}
          />
        </div>
      );
    }
    if (skeleton) return <>{skeleton}</>;
    return (
      <div className="relative min-h-64">
        <BusyOverlay label={loadingLabel} />
      </div>
    );
  }

  if (empty && isEmpty?.(data)) return <>{empty}</>;

  return (
    <>
      {isError && (
        <DataError
          inline
          message="Couldn't refresh. Showing the last loaded data."
          onRetry={retry}
          retrying={isFetching}
        />
      )}
      {children(data)}
    </>
  );
}
