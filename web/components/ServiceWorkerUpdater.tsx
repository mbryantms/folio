"use client";
import { useEffect, useRef, useState } from "react";
import { Serwist } from "@serwist/window";
import { toast } from "sonner";

import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { reloadPage } from "@/lib/pwa/reload";
import { installViewportResume } from "@/lib/pwa/viewport-resume";

/** An offer nobody answered comes back at most this often when the app
 *  returns to the foreground. */
export const UNANSWERED_SNOOZE_MS = 6 * 60 * 60 * 1000;
/** "Later" holds the offer back this long (a full page load still asks). */
export const LATER_SNOOZE_MS = 24 * 60 * 60 * 1000;
/** How long an accepted update may take to switch workers before the page
 *  reloads anyway. */
export const ACCEPT_RELOAD_FALLBACK_MS = 4000;

/** Unregister this origin's `/sw.js` registrations; resolves to how many. */
async function unregisterOurs(): Promise<number> {
  const registrations = await navigator.serviceWorker.getRegistrations();
  const ours = registrations.filter((r) =>
    [r.active, r.waiting, r.installing].some(
      (w) => w && new URL(w.scriptURL).pathname === "/sw.js",
    ),
  );
  await Promise.all(ours.map((r) => r.unregister()));
  return ours.length;
}

/** The offline page's "Try this page again" adds `sw=bypass`, which the
 *  worker leaves to the browser. Reaching a page that way means the worker
 *  showed the offline page while the network worked: its own page loads are
 *  failing. Drop the param and say whether to reset the registration. */
function takeRecoveryParam(): boolean {
  const params = new URLSearchParams(window.location.search);
  if (params.get("sw") !== "bypass") return false;
  params.delete("sw");
  const query = params.toString();
  window.history.replaceState(
    window.history.state,
    "",
    `${window.location.pathname}${query ? `?${query}` : ""}${window.location.hash}`,
  );
  return true;
}

/** Updates never reload another open reader. Only the accepting client
 *  reloads; with a form edited on the page it asks first.
 *
 *  One release is one offer. The offer used to come back on every return
 *  to the foreground (each reopen of the installed app, each switch back
 *  to the tab) for as long as the page lived, whether it had been left to
 *  time out or answered "Later"; it is now held back (`*_SNOOZE_MS`). And
 *  "Reload" always reloads: the page used to wait for the new worker to
 *  take control, which never happens when the worker is already active
 *  (it activated while this page was uncontrolled or suspended), so the
 *  button did nothing and the offer kept returning. */
export function ServiceWorkerUpdater() {
  const [confirmOpen, setConfirmOpen] = useState(false);
  /** The reload the dialog confirms; set by the effect below. */
  const acceptRef = useRef<(() => void) | null>(null);
  // Not a service-worker concern: it rides in this component because it
  // is the root layout's one deferred chunk, so the check costs the
  // pages' first load (and the reader's bundle budget) nothing.
  useEffect(() => installViewportResume(), []);
  useEffect(() => {
    if (!("serviceWorker" in navigator)) return;
    let disposed = false;
    if (process.env.NODE_ENV !== "production") {
      // A previous production build may have controlled this dev origin.
      void unregisterOurs()
        .then((removed) => {
          if (!disposed && removed && navigator.serviceWorker.controller) {
            toast.message(
              "Development worker removed. Reload to use the development server.",
              {
                action: {
                  label: "Reload",
                  onClick: () => window.location.reload(),
                },
              },
            );
          }
        })
        .catch(() => undefined);
      return () => {
        disposed = true;
      };
    }
    const sw = new Serwist("/sw.js", { updateViaCache: "none" });
    let accepted = false;
    let activated = false;
    let pending = false;
    let snoozedUntil = 0;
    let fallback: ReturnType<typeof setTimeout> | undefined;
    let notification = 0;
    let toastId: string | undefined;
    let dirty = false;
    let lastCheck = Date.now();
    const markDirty = (event: Event) => {
      if (
        (event.target as HTMLElement)?.closest(
          "form, textarea, input:not([type=search]), [contenteditable=true]",
        )
      )
        dirty = true;
    };
    const accept = () => {
      accepted = true;
      window.dispatchEvent(new Event("folio:before-reload"));
      if (activated) {
        reloadPage();
        return;
      }
      sw.messageSkipWaiting();
      // The reload normally follows the new worker taking control
      // (`onControlling`). That never comes when no worker is waiting any
      // more or this page has no controller, so reload regardless: at once
      // when nothing is waiting, else after a short grace.
      clearTimeout(fallback);
      fallback = setTimeout(reloadPage, ACCEPT_RELOAD_FALLBACK_MS);
      void navigator.serviceWorker
        .getRegistration?.()
        .then((registration) => {
          if (!disposed && !registration?.waiting && !registration?.installing)
            reloadPage();
        })
        .catch(() => undefined);
    };
    acceptRef.current = accept;
    const reload = () => {
      if (dirty) setConfirmOpen(true);
      else accept();
    };
    const show = () => {
      if (disposed) return;
      pending = true;
      snoozedUntil = Date.now() + UNANSWERED_SNOOZE_MS;
      if (toastId) toast.dismiss(toastId);
      toastId = `service-worker-update-${++notification}`;
      toast.message("A new version of Folio is available.", {
        id: toastId,
        duration: 10000,
        action: { label: "Reload", onClick: reload },
        cancel: {
          label: "Later",
          onClick: () => {
            snoozedUntil = Date.now() + LATER_SNOOZE_MS;
          },
        },
      });
    };
    const onControlling = () => {
      activated = true;
      if (accepted) reloadPage();
      else if (document.visibilityState === "visible") show();
      else pending = true;
    };
    const onForeground = () => {
      if (document.visibilityState !== "visible") return;
      if (pending && Date.now() >= snoozedUntil) show();
      if (Date.now() - lastCheck < 60 * 60 * 1000) return;
      lastCheck = Date.now();
      void sw.update().catch(() => undefined);
    };
    const manualCheck = () => {
      if (pending) show();
      else
        void sw
          .update()
          .catch(() => toast.error("Could not check for updates."));
    };
    sw.addEventListener("waiting", show);
    sw.addEventListener("controlling", onControlling);
    document.addEventListener("input", markDirty);
    document.addEventListener("visibilitychange", onForeground);
    window.addEventListener("online", onForeground);
    window.addEventListener("folio:check-update", manualCheck);
    if (takeRecoveryParam()) {
      // Recovery from a stuck worker: drop its registration and don't
      // register on this load. Registering again while this page is still
      // controlled resurrects the registration being removed; the next
      // page load goes to the network instead and installs a fresh worker.
      void unregisterOurs().catch(() => undefined);
    } else {
      void sw.register().catch(() => {
        if (!disposed)
          toast.error("Offline support could not start. Reload to try again.");
      });
    }
    return () => {
      disposed = true;
      clearTimeout(fallback);
      sw.removeEventListener("waiting", show);
      sw.removeEventListener("controlling", onControlling);
      document.removeEventListener("input", markDirty);
      document.removeEventListener("visibilitychange", onForeground);
      window.removeEventListener("online", onForeground);
      window.removeEventListener("folio:check-update", manualCheck);
      acceptRef.current = null;
    };
  }, []);
  return (
    <AlertDialog open={confirmOpen} onOpenChange={setConfirmOpen}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Reload Folio?</AlertDialogTitle>
          <AlertDialogDescription>
            Reloading loads the new version, and unsaved form changes on this
            page may be lost.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>Cancel</AlertDialogCancel>
          <AlertDialogAction
            variant="destructive"
            onClick={() => acceptRef.current?.()}
          >
            Reload
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
