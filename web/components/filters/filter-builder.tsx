"use client";

import * as React from "react";
import { ListFilter, Plus } from "lucide-react";

import { EmptyState } from "@/components/folio/empty-state";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/folio/select";
import { Separator } from "@/components/ui/separator";
import { IssueCard, IssueCardSkeleton } from "@/components/library/IssueCard";
import {
  SeriesCard,
  SeriesCardSkeleton,
} from "@/components/library/SeriesCard";
import { previewSavedIssueView, previewSavedView } from "@/lib/api/queries";
import type {
  Condition,
  FilterDsl,
  IssueListView,
  MatchMode,
  PreviewReq,
  SavedViewSortField,
  SeriesListView,
  SortOrder,
} from "@/lib/api/types";
import { HttpError } from "@/lib/api/queries";
import { collectServerErrors } from "@/lib/api/form-errors";
import { ApiMutationError } from "@/lib/api/mutations/_core";
import { MAX_FILTER_CONDITIONS } from "@/lib/saved-views/filter-bounds";

import { ConditionRow } from "./condition-row";
import { fieldAvailableOn, specFor, type ViewEntity } from "./field-registry";

type Preview =
  | { entity: "series"; data: SeriesListView }
  | { entity: "issue"; data: IssueListView };

export type FilterBuilderState = {
  name: string;
  description: string;
  /** What the view lists: series (`filter_series`) or issues
   *  (`filter_issues`, WP-5.4). */
  entity: ViewEntity;
  matchMode: MatchMode;
  conditions: Condition[];
  sortField: SavedViewSortField;
  sortOrder: SortOrder;
  resultLimit: number;
};

export type FilterBuilderProps = {
  initial?: Partial<FilterBuilderState>;
  /** When provided, the Save button stays visible. The builder remains
   *  fully usable when omitted (preview-only mode). */
  onSave?: (state: FilterBuilderState) => Promise<void> | void;
  onCancel?: () => void;
  /** Optional library scope passed to async option lookups. */
  library?: string;
  saveLabel?: string;
  /** Hide the series/issues switch — a saved view's kind is fixed after
   *  creation, so the edit sheet locks it. */
  entityLocked?: boolean;
};

const DEFAULT_STATE: FilterBuilderState = {
  name: "",
  description: "",
  entity: "series",
  matchMode: "all",
  conditions: [],
  sortField: "created_at",
  sortOrder: "desc",
  resultLimit: 12,
};

// Labels mirror the grid sort dropdowns (LibraryGridView's
// `SERIES_SORT_LABELS` / `ISSUE_SORT_LABELS`) so users see the same
// names in saved views, the series list, and the issues list. The
// per-user axes (`last_read`, `read_progress`, `finished_at`, `rating`)
// are exclusive to saved views on the series side — extending the grid
// sort enums to expose them would need a server-side enum + cursor
// change; tracked as a follow-up.
const SORT_FIELDS: { value: SavedViewSortField; label: string }[] = [
  { value: "name", label: "Name" },
  { value: "year", label: "Year" },
  { value: "created_at", label: "Recently added" },
  { value: "updated_at", label: "Recently updated" },
  { value: "last_read", label: "Last read" },
  { value: "read_progress", label: "Read progress" },
  { value: "finished_at", label: "Finished" },
  { value: "rating", label: "My rating" },
];

/** Sort axes an issue view accepts. `name` sorts by series name, then
 *  issue number; the per-user axes read the caller's own progress /
 *  rating row (filter-parity-and-builtin-views-1.0 M1). */
const ISSUE_SORT_FIELDS: { value: SavedViewSortField; label: string }[] = [
  { value: "name", label: "Series & number" },
  { value: "number", label: "Issue number" },
  { value: "year", label: "Release date" },
  { value: "created_at", label: "Recently added" },
  { value: "updated_at", label: "Recently updated" },
  { value: "last_read", label: "Last read" },
  { value: "read_progress", label: "Read progress" },
  { value: "finished_at", label: "Finished" },
  { value: "rating", label: "My rating" },
  { value: "page_count", label: "Page count" },
];

export function sortFieldsFor(
  entity: ViewEntity,
): { value: SavedViewSortField; label: string }[] {
  return entity === "issue" ? ISSUE_SORT_FIELDS : SORT_FIELDS;
}

/** Switching entity keeps only the conditions (and sort) still valid on
 *  the new root, so the preview/save never 422s on a hidden field. */
export function switchEntity(
  state: FilterBuilderState,
  entity: ViewEntity,
): FilterBuilderState {
  const conditions = state.conditions.filter((c) =>
    fieldAvailableOn(specFor(c.field), entity),
  );
  const sortOk = sortFieldsFor(entity).some((f) => f.value === state.sortField);
  return {
    ...state,
    entity,
    conditions,
    sortField: sortOk ? state.sortField : "created_at",
  };
}

function mergeInitial(
  initial?: Partial<FilterBuilderState>,
): FilterBuilderState {
  return { ...DEFAULT_STATE, ...(initial ?? {}) };
}

export function FilterBuilder({
  initial,
  onSave,
  onCancel,
  library,
  saveLabel = "Save view",
  entityLocked = false,
}: FilterBuilderProps) {
  const [state, setState] = React.useState<FilterBuilderState>(() =>
    mergeInitial(initial),
  );
  const [preview, setPreview] = React.useState<Preview | null>(null);
  const [previewError, setPreviewError] = React.useState<string | null>(null);
  const [isPreviewing, setIsPreviewing] = React.useState(false);
  const [isSaving, setIsSaving] = React.useState(false);
  /** The server's 422 `error.details`, keyed by field path (`name`,
   *  `filter.conditions`, `filter.conditions[3].value`, …). Cleared on
   *  the next edit. */
  const [serverErrors, setServerErrors] = React.useState<
    Record<string, string>
  >({});
  const atConditionCap = state.conditions.length >= MAX_FILTER_CONDITIONS;

  function patch(p: Partial<FilterBuilderState>) {
    setState((prev) => ({ ...prev, ...p }));
    setServerErrors({});
  }

  function addCondition() {
    if (atConditionCap) return;
    const seed = specFor("name");
    const next: Condition = { field: "name", op: seed.allowedOps[0] };
    patch({ conditions: [...state.conditions, next] });
  }

  function updateCondition(idx: number, next: Condition) {
    patch({
      conditions: state.conditions.map((c, i) => (i === idx ? next : c)),
    });
  }

  function removeCondition(idx: number) {
    patch({
      conditions: state.conditions.filter((_, i) => i !== idx),
    });
  }

  async function runPreview() {
    setIsPreviewing(true);
    setPreviewError(null);
    setServerErrors({});
    try {
      const filter: FilterDsl = {
        match_mode: state.matchMode,
        conditions: state.conditions,
      };
      const req: PreviewReq = {
        filter,
        sort_field: state.sortField,
        sort_order: state.sortOrder,
        result_limit: state.resultLimit,
      };
      if (state.entity === "issue") {
        setPreview({ entity: "issue", data: await previewSavedIssueView(req) });
      } else {
        setPreview({ entity: "series", data: await previewSavedView(req) });
      }
    } catch (e) {
      const msg =
        e instanceof HttpError
          ? e.message
          : e instanceof Error
            ? e.message
            : "Preview failed";
      // A 422 with field errors binds them like a save would; the
      // too-slow notice (and any other failure) shows inline below.
      const fields =
        e instanceof HttpError && e.fields.length > 0
          ? collectServerErrors(
              new ApiMutationError(msg, e.status, e.fields, e.code),
            )
          : {};
      setServerErrors(fields);
      setPreview(null);
      setPreviewError(Object.keys(fields).length > 0 ? null : msg);
    } finally {
      setIsPreviewing(false);
    }
  }

  async function handleSave() {
    if (!onSave) return;
    setIsSaving(true);
    setServerErrors({});
    try {
      await onSave(state);
    } catch (e) {
      // `onSave` rethrows the mutation error (its toast already fired);
      // bind a 422's field errors inline.
      setServerErrors(collectServerErrors(e));
    } finally {
      setIsSaving(false);
    }
  }

  const conditionsError = serverErrors["filter.conditions"];
  const otherErrors = Object.entries(serverErrors).filter(
    ([field]) =>
      field !== "name" &&
      field !== "filter.conditions" &&
      !/^filter\.conditions\[\d+\]/.test(field),
  );

  function reset() {
    setState(mergeInitial(initial));
    setPreview(null);
    setPreviewError(null);
  }

  return (
    <div className="flex flex-col gap-4">
      <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <div className="flex flex-col gap-1">
          <Label htmlFor="filter-name">Name</Label>
          <Input
            id="filter-name"
            value={state.name}
            onChange={(e) => patch({ name: e.target.value })}
            placeholder="My horror shelf"
            aria-invalid={serverErrors.name ? true : undefined}
            aria-describedby={
              serverErrors.name ? "filter-name-error" : undefined
            }
          />
          {serverErrors.name ? (
            <p id="filter-name-error" className="text-destructive text-sm">
              {serverErrors.name}
            </p>
          ) : null}
        </div>
        <div className="flex flex-col gap-1">
          <Label htmlFor="filter-desc">Description (optional)</Label>
          <Input
            id="filter-desc"
            value={state.description}
            onChange={(e) => patch({ description: e.target.value })}
            placeholder="Why this view exists"
          />
        </div>
      </div>

      {entityLocked ? null : (
        <div className="flex flex-col gap-1 sm:max-w-xs">
          <Label htmlFor="filter-entity">Show</Label>
          <Select
            value={state.entity}
            onValueChange={(v) => {
              setState((prev) => switchEntity(prev, v as ViewEntity));
              setPreview(null);
            }}
          >
            <SelectTrigger id="filter-entity">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="series">Series</SelectItem>
              <SelectItem value="issue">Issues</SelectItem>
            </SelectContent>
          </Select>
        </div>
      )}

      <Separator />

      <div className="flex flex-col gap-2">
        {/* Wraps on a phone: "Add condition" drops to its own line
            instead of running off the sheet's edge. */}
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex items-center gap-2">
            <span className="text-muted-foreground text-sm">Match</span>
            <Select
              value={state.matchMode}
              onValueChange={(v) => patch({ matchMode: v as MatchMode })}
            >
              <SelectTrigger className="w-32">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="all">all of</SelectItem>
                <SelectItem value="any">any of</SelectItem>
              </SelectContent>
            </Select>
            <span className="text-muted-foreground text-sm whitespace-nowrap">
              the following
            </span>
          </div>
          <div className="ml-auto flex items-center gap-2">
            {atConditionCap ? (
              <span
                id="filter-condition-cap"
                className="text-muted-foreground text-xs"
              >
                Up to {MAX_FILTER_CONDITIONS} conditions
              </span>
            ) : null}
            <Button
              type="button"
              variant="outline"
              size="sm"
              onClick={addCondition}
              disabled={atConditionCap}
              aria-describedby={
                atConditionCap ? "filter-condition-cap" : undefined
              }
            >
              <Plus className="mr-1 size-4" /> Add condition
            </Button>
          </div>
        </div>
        {conditionsError ? (
          <p role="alert" className="text-destructive text-sm">
            {conditionsError}
          </p>
        ) : null}
        {state.conditions.length === 0 ? (
          // Compact (no cover illustration): it sits inside the
          // filter dialog above the live preview grid.
          <EmptyState
            size="sm"
            illustration={false}
            icon={ListFilter}
            className="border-dashed p-4"
            description="No conditions yet. Add one to start filtering."
          />
        ) : (
          state.conditions.map((c, i) => {
            const rowError = Object.entries(serverErrors).find(([field]) =>
              field.startsWith(`filter.conditions[${i}]`),
            )?.[1];
            return (
              <React.Fragment key={i}>
                <ConditionRow
                  condition={c}
                  library={library}
                  entity={state.entity}
                  onChange={(next) => updateCondition(i, next)}
                  onRemove={() => removeCondition(i)}
                />
                {rowError ? (
                  <p className="text-destructive text-sm">{rowError}</p>
                ) : null}
              </React.Fragment>
            );
          })
        )}
      </div>

      <Separator />

      <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
        <div className="flex flex-col gap-1">
          <Label htmlFor="filter-sort-field">Sort by</Label>
          <Select
            value={state.sortField}
            onValueChange={(v) => patch({ sortField: v as SavedViewSortField })}
          >
            <SelectTrigger id="filter-sort-field">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {sortFieldsFor(state.entity).map((f) => (
                <SelectItem key={f.value} value={f.value}>
                  {f.label}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>
        <div className="flex flex-col gap-1">
          <Label htmlFor="filter-sort-order">Order</Label>
          <Select
            value={state.sortOrder}
            onValueChange={(v) => patch({ sortOrder: v as SortOrder })}
          >
            <SelectTrigger id="filter-sort-order">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="desc">Descending</SelectItem>
              <SelectItem value="asc">Ascending</SelectItem>
            </SelectContent>
          </Select>
        </div>
        <div className="flex flex-col gap-1">
          <Label htmlFor="filter-limit">Limit</Label>
          <Input
            id="filter-limit"
            type="number"
            min={1}
            max={200}
            value={state.resultLimit}
            onChange={(e) => {
              const n = parseInt(e.target.value, 10);
              if (Number.isFinite(n))
                patch({ resultLimit: Math.max(1, Math.min(200, n)) });
            }}
          />
        </div>
      </div>

      <div className="flex flex-wrap items-center gap-2">
        <Button
          type="button"
          onClick={runPreview}
          disabled={isPreviewing || state.conditions.length === 0}
        >
          {isPreviewing ? "Previewing…" : "Preview"}
        </Button>
        {onSave ? (
          <Button
            type="button"
            variant="default"
            onClick={handleSave}
            disabled={
              isSaving ||
              state.name.trim() === "" ||
              state.conditions.length === 0
            }
          >
            {isSaving ? "Saving…" : saveLabel}
          </Button>
        ) : null}
        <Button type="button" variant="ghost" onClick={reset}>
          Reset
        </Button>
        {onCancel ? (
          <Button type="button" variant="ghost" onClick={onCancel}>
            Cancel
          </Button>
        ) : null}
      </div>

      {otherErrors.length > 0 ? (
        <div
          role="alert"
          className="border-destructive bg-destructive/10 text-destructive rounded-md border p-3 text-sm"
        >
          {otherErrors.map(([field, message]) => (
            <p key={field}>{message}</p>
          ))}
        </div>
      ) : null}

      {previewError ? (
        <div
          role="alert"
          className="border-destructive bg-destructive/10 text-destructive rounded-md border p-3 text-sm"
        >
          {previewError}
        </div>
      ) : null}

      <PreviewGrid
        preview={preview}
        entity={state.entity}
        loading={isPreviewing}
      />
    </div>
  );
}

function PreviewGrid({
  preview,
  entity,
  loading,
}: {
  preview: Preview | null;
  entity: ViewEntity;
  loading: boolean;
}) {
  // Use SeriesCard `size="md"` (`w-full`) inside the grid so each card
  // fills its column. The "sm" size has a fixed pixel width meant for
  // horizontal rails and overflows narrow grid columns.
  // Column count is tuned for the dialog width (max-w-4xl): four
  // columns max so cards stay legible. The wrapping scroll-container
  // (`overflow-y-auto` on the dialog body) handles tall result sets.
  const gridClass = "grid grid-cols-2 gap-3 sm:grid-cols-3 md:grid-cols-4";
  if (loading) {
    return (
      <div className={gridClass}>
        {Array.from({ length: 6 }).map((_, i) =>
          entity === "issue" ? (
            <IssueCardSkeleton key={i} />
          ) : (
            <SeriesCardSkeleton key={i} size="md" />
          ),
        )}
      </div>
    );
  }
  if (!preview) return null;
  if (preview.data.items.length === 0) {
    return (
      <div className="text-muted-foreground rounded-md border border-dashed p-6 text-center text-sm">
        No matches.
      </div>
    );
  }
  return (
    <div className={gridClass}>
      {preview.entity === "issue"
        ? preview.data.items.map((i) => <IssueCard key={i.id} issue={i} />)
        : preview.data.items.map((s) => (
            <SeriesCard key={s.id} series={s} size="md" />
          ))}
    </div>
  );
}
