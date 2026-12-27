"use client";

import { useCallback, useSyncExternalStore } from "react";

/** Tailwind's `sm` breakpoint is 640px; anything narrower is "phone"
 *  for layout purposes (the reader chrome, toasts, the grid controls
 *  and page headers all branch on the same line). */
export const PHONE_QUERY = "(max-width: 639px)";

/** Whether `query` matches, live. SSR (and the first client render)
 *  report `false` so server and client markup agree. */
export function useMediaQuery(query: string): boolean {
  const subscribe = useCallback(
    (cb: () => void) => {
      const mq = window.matchMedia(query);
      mq.addEventListener?.("change", cb);
      return () => mq.removeEventListener?.("change", cb);
    },
    [query],
  );
  return useSyncExternalStore(
    subscribe,
    () => window.matchMedia(query).matches,
    () => false,
  );
}

/** True below Tailwind's `sm` breakpoint; the swap to the phone
 *  composition happens on hydration. Callers that can express the
 *  difference in CSS alone (`sm:hidden`, `max-sm:`) should keep doing
 *  so — use this only where the *component tree* differs. */
export function useIsPhone(): boolean {
  return useMediaQuery(PHONE_QUERY);
}
