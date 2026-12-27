"use client";

import { useEffect } from "react";
import { Undo2 } from "lucide-react";

import { useJumpBack } from "@/lib/reader/jump-back";
import { usePageWall } from "@/lib/reader/page-wall";
import { useReaderStore } from "@/lib/reader/store";

/**
 * "Back to page N" after a jump from the page line or the page wall. Goes
 * away when used, or after a few page turns (`jump-back.ts`). `hidden`
 * keeps the offer but not the button, while the page browser is over it.
 */
export function BackToPage({ hidden = false }: { hidden?: boolean }) {
  const from = useJumpBack((s) => s.from);
  const marking = useReaderStore((s) => s.markerMode !== "idle");
  const wallOpen = usePageWall((s) => s.open);

  useEffect(() => {
    const unsubscribe = useReaderStore.subscribe((s, prev) => {
      const back = useJumpBack.getState();
      if (s.issueId !== prev.issueId) back.clear();
      else if (s.currentPage !== prev.currentPage) {
        back.notePage(s.currentPage, s.viewMode === "webtoon");
      }
    });
    return () => {
      unsubscribe();
      useJumpBack.getState().clear();
    };
  }, []);

  if (from === null || marking || wallOpen || hidden) return null;
  return (
    <div className="pointer-events-none fixed inset-x-0 bottom-0 z-30 flex justify-center pb-[calc(var(--reader-overlay-bottom)+0.75rem)]">
      <button
        type="button"
        onClick={() => {
          useJumpBack.getState().clear();
          useReaderStore.getState().setPage(from);
        }}
        className="folio-tap focus-visible:ring-ring pointer-events-auto relative inline-flex h-9 items-center gap-2 rounded-full border border-neutral-700 bg-neutral-950/90 px-4 text-sm font-medium text-neutral-100 shadow-lg backdrop-blur transition-colors hover:bg-neutral-800 focus-visible:ring-2 focus-visible:outline-none [&_svg]:size-4"
      >
        <Undo2 aria-hidden="true" />
        Back to page {from + 1}
      </button>
    </div>
  );
}
