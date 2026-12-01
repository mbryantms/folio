"use client";

import * as React from "react";
import { Check, ChevronsUpDown } from "lucide-react";

import { cn } from "@/lib/utils";
import { Button } from "@/components/ui/button";
import {
  Command,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
} from "@/components/ui/command";
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@/components/folio/popover";

/* The list sizes to its labels like every menu (docs/dev/menus.md): never
 * narrower than the trigger or 12rem, never wider than 20rem or the room
 * left on screen. Locking it to the trigger's width squeezed the saved-view
 * field picker to ~150px and cut "Metadata Completeness" to "Metadata…".
 * A full-width phone trigger wider than the cap keeps its own width
 * (min-width wins over max-width). */
export const COMBOBOX_CONTENT_WIDTH =
  "w-auto min-w-[max(var(--radix-popover-trigger-width),12rem)] max-w-[min(20rem,var(--radix-popover-content-available-width))]";

export type ComboboxOption = {
  value: string;
  label: string;
  /** Optional second-line description rendered below the label. */
  description?: string;
};

export type ComboboxProps = {
  options: ComboboxOption[];
  value?: string;
  onChange: (value: string) => void;
  placeholder?: string;
  emptyText?: string;
  searchPlaceholder?: string;
  /** Synchronous filter. Pass `false` to disable cmdk's internal
   *  filtering when options are already filtered upstream (e.g. async
   *  search backed by an API). */
  shouldFilter?: boolean;
  onSearchChange?: (search: string) => void;
  className?: string;
  triggerClassName?: string;
  contentClassName?: string;
  disabled?: boolean;
  /** Accessible name of the trigger. `role="combobox"` takes no name from
   *  its content, so a combobox outside a labelled form field needs one. */
  "aria-label"?: string;
};

export function Combobox({
  options,
  value,
  onChange,
  placeholder = "Select…",
  emptyText = "No results.",
  searchPlaceholder = "Search…",
  shouldFilter,
  onSearchChange,
  triggerClassName,
  contentClassName,
  disabled,
  "aria-label": ariaLabel,
}: ComboboxProps) {
  const [open, setOpen] = React.useState(false);
  const selected = options.find((opt) => opt.value === value);

  return (
    // When this combobox is mounted inside a Dialog, wrap the dialog
    // body in <PopoverPortalContainer value={dialogContentEl}> so the
    // popover portals into the dialog subtree and inherits its focus
    // management. Without that, modal Dialog aria-hides the body-level
    // popover portal and the search input goes unresponsive.
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger asChild>
        <Button
          type="button"
          variant="outline"
          role="combobox"
          aria-expanded={open}
          aria-label={ariaLabel}
          title={selected?.label}
          disabled={disabled}
          className={cn(
            "w-full justify-between font-normal",
            !selected && "text-muted-foreground",
            triggerClassName,
          )}
        >
          <span className="truncate">
            {selected ? selected.label : placeholder}
          </span>
          <ChevronsUpDown className="ml-2 size-4 shrink-0 opacity-50" />
        </Button>
      </PopoverTrigger>
      <PopoverContent
        className={cn(COMBOBOX_CONTENT_WIDTH, "p-0", contentClassName)}
        align="start"
      >
        <Command shouldFilter={shouldFilter}>
          <CommandInput
            placeholder={searchPlaceholder}
            onValueChange={onSearchChange}
          />
          <CommandList>
            <CommandEmpty>{emptyText}</CommandEmpty>
            <CommandGroup>
              {options.map((opt) => (
                <CommandItem
                  key={opt.value}
                  value={opt.value}
                  keywords={[opt.label]}
                  onSelect={(curr) => {
                    onChange(curr);
                    setOpen(false);
                  }}
                >
                  <Check
                    className={cn(
                      "mr-2 size-4 shrink-0",
                      value === opt.value ? "opacity-100" : "opacity-0",
                    )}
                  />
                  <div className="flex min-w-0 flex-col [overflow-wrap:anywhere]">
                    <span>{opt.label}</span>
                    {opt.description ? (
                      <span className="text-muted-foreground text-xs">
                        {opt.description}
                      </span>
                    ) : null}
                  </div>
                </CommandItem>
              ))}
            </CommandGroup>
          </CommandList>
        </Command>
      </PopoverContent>
    </Popover>
  );
}
