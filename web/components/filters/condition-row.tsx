"use client";

import { Trash2 } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Combobox } from "@/components/folio/combobox";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/folio/select";
import type { Condition, Field, Op } from "@/lib/api/types";

import {
  OP_LABELS,
  enumValuesFor,
  fieldLabel,
  fieldsFor,
  opTakesNoValue,
  specFor,
  type FieldSpec,
  type ViewEntity,
} from "./field-registry";
import { TextEditor } from "./value-editors/TextEditor";
import { NumberEditor } from "./value-editors/NumberEditor";
import { DateEditor } from "./value-editors/DateEditor";
import { EnumEditor } from "./value-editors/EnumEditor";
import { MultiSelectEditor } from "./value-editors/MultiSelectEditor";

export type ConditionRowProps = {
  condition: Condition;
  /** Optional library scope passed to async option lookups. */
  library?: string;
  /** Which root the view compiles against — narrows the field picker
   *  to fields available there (WP-5.4). Defaults to series. */
  entity?: ViewEntity;
  onChange: (next: Condition) => void;
  onRemove: () => void;
};

const FIELD_OPTIONS: Record<ViewEntity, { value: Field; label: string }[]> = {
  series: fieldsFor("series").map((s) => ({
    value: s.id,
    label: fieldLabel(s, "series"),
  })),
  issue: fieldsFor("issue").map((s) => ({
    value: s.id,
    label: fieldLabel(s, "issue"),
  })),
};

export function ConditionRow({
  condition,
  library,
  entity = "series",
  onChange,
  onRemove,
}: ConditionRowProps) {
  const spec = specFor(condition.field);
  const valueEditor = renderValueEditor(spec, entity, condition, library, (v) =>
    onChange({ ...condition, value: v }),
  );

  return (
    // Laid out by the row's own width (a container query), not the
    // viewport: the editor sheet is ~620px even on a desktop, where four
    // columns cut "Metadata Completeness" to "Metadata Com…".
    //  - wide (@4xl, 56rem+): field | op | value | delete on one line;
    //  - sheet / tablet (@md, 28rem+): field | op | delete, value below;
    //  - phone: field | delete, then op, then value, each full width.
    // Stacked layouts space whole conditions apart so the next row's field
    // doesn't read as part of this one.
    <div className="@container py-1.5 @4xl:py-0">
      <div className="grid grid-cols-[minmax(0,1fr)_auto] items-start gap-2 @md:grid-cols-[minmax(0,1fr)_minmax(0,1fr)_auto] @4xl:grid-cols-[minmax(0,1.2fr)_minmax(0,1fr)_minmax(0,2fr)_auto]">
        <div className="col-start-1 row-start-1 min-w-0">
          <Combobox
            options={FIELD_OPTIONS[entity]}
            value={condition.field}
            onChange={(next) => {
              const nextSpec = specFor(next as Field);
              const nextOp = nextSpec.allowedOps.includes(condition.op)
                ? condition.op
                : nextSpec.allowedOps[0];
              onChange({
                ...condition,
                field: next as Field,
                op: nextOp,
                value: undefined,
              });
            }}
            placeholder="Choose a field…"
            searchPlaceholder="Search fields…"
          />
        </div>
        <div className="col-span-full row-start-2 min-w-0 @md:col-span-1 @md:col-start-2 @md:row-start-1">
          <Select
            value={condition.op}
            onValueChange={(next) => {
              const op = next as Op;
              // Value-less ops (is_empty, …) drop any stale value.
              onChange(
                opTakesNoValue(op)
                  ? { ...condition, op, value: undefined }
                  : { ...condition, op },
              );
            }}
          >
            <SelectTrigger>
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {spec.allowedOps.map((op) => (
                <SelectItem key={op} value={op}>
                  {OP_LABELS[op]}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>
        {valueEditor ? (
          <div className="col-span-full row-start-3 min-w-0 @md:row-start-2 @4xl:col-span-1 @4xl:col-start-3 @4xl:row-start-1">
            {valueEditor}
          </div>
        ) : null}
        <Button
          type="button"
          variant="ghost"
          size="icon"
          onClick={onRemove}
          aria-label="Remove condition"
          className="col-start-2 row-start-1 @md:col-start-3 @4xl:col-start-4"
        >
          <Trash2 className="size-4" />
        </Button>
      </div>
    </div>
  );
}

function renderValueEditor(
  spec: FieldSpec,
  entity: ViewEntity,
  condition: Condition,
  library: string | undefined,
  onValueChange: (value: unknown) => void,
) {
  if (opTakesNoValue(condition.op)) return null;

  switch (spec.kind) {
    case "text":
      return (
        <TextEditor
          value={condition.value}
          onChange={(v) => onValueChange(v)}
        />
      );
    case "number":
      return (
        <NumberEditor
          op={condition.op}
          value={condition.value}
          onChange={(v) => onValueChange(v)}
        />
      );
    case "date":
      return (
        <DateEditor
          op={condition.op}
          value={condition.value}
          onChange={(v) => onValueChange(v)}
        />
      );
    case "enum":
      return (
        <EnumEditor
          op={condition.op}
          value={condition.value}
          values={enumValuesFor(spec, entity)}
          labels={spec.enumLabels}
          onChange={(v) => onValueChange(v)}
        />
      );
    case "multi":
      return (
        <MultiSelectEditor
          value={condition.value}
          onChange={(v) => onValueChange(v)}
          endpoint={spec.optionsEndpoint}
          library={library}
        />
      );
    case "bool":
      // `is_true` / `is_false` carry no value (handled above).
      return null;
    case "uuid":
      // Library is the only UUID field today. Use MultiSelectEditor for
      // `in/not_in`; a TextEditor placeholder for direct equals/not.
      if (condition.op === "in" || condition.op === "not_in") {
        return (
          <MultiSelectEditor
            value={condition.value}
            onChange={(v) => onValueChange(v)}
            endpoint={spec.optionsEndpoint}
            library={library}
          />
        );
      }
      return (
        <TextEditor
          value={condition.value}
          onChange={(v) => onValueChange(v)}
          placeholder="Library ID"
        />
      );
  }
}
