// @vitest-environment jsdom
import { act, fireEvent, render, screen } from "@testing-library/react";
import { beforeEach, afterEach, describe, expect, it, vi } from "vitest";
const state = vi.hoisted(() => ({
  listeners: {} as Record<string, () => void>,
  register: vi.fn(),
  skip: vi.fn(),
  update: vi.fn(),
  toast: vi.fn(),
  reload: vi.fn(),
}));
vi.mock("@/lib/pwa/reload", () => ({ reloadPage: state.reload }));
vi.mock("@serwist/window", () => ({
  Serwist: class {
    register = state.register;
    update = state.update;
    messageSkipWaiting = state.skip;
    addEventListener(name: string, cb: () => void) {
      state.listeners[name] = cb;
    }
    removeEventListener(name: string) {
      delete state.listeners[name];
    }
  },
}));
vi.mock("sonner", () => ({
  toast: { message: state.toast, error: vi.fn(), dismiss: vi.fn() },
}));
import {
  ACCEPT_RELOAD_FALLBACK_MS,
  LATER_SNOOZE_MS,
  ServiceWorkerUpdater,
  UNANSWERED_SNOOZE_MS,
} from "@/components/ServiceWorkerUpdater";
beforeEach(() => {
  vi.stubEnv("NODE_ENV", "production");
  state.register.mockResolvedValue(undefined);
  state.update.mockResolvedValue(undefined);
  Object.defineProperty(navigator, "serviceWorker", {
    configurable: true,
    value: {},
  });
});
afterEach(() => {
  vi.unstubAllEnvs();
  vi.clearAllMocks();
});
it("another window's activation offers a choice without auto-accepting", async () => {
  const { unmount } = render(<ServiceWorkerUpdater />);
  await act(async () => {
    state.listeners.controlling!();
  });
  expect(state.skip).not.toHaveBeenCalled();
  const options = state.toast.mock.calls.at(-1)![1];
  expect(options.cancel.label).toBe("Later");
  expect(options.action.label).toBe("Reload");
  unmount();
  expect(state.listeners.controlling).toBeUndefined();
});
it("only asks the waiting worker to activate after acceptance", async () => {
  render(<ServiceWorkerUpdater />);
  await act(async () => {
    state.listeners.waiting!();
  });
  expect(state.skip).not.toHaveBeenCalled();
  await act(async () => {
    state.toast.mock.calls.at(-1)![1].action.onClick();
  });
  expect(state.skip).toHaveBeenCalledOnce();
});
it("does not register a worker in development and removes stale registrations", async () => {
  vi.stubEnv("NODE_ENV", "development");
  const unregister = vi.fn().mockResolvedValue(true);
  Object.defineProperty(navigator, "serviceWorker", {
    configurable: true,
    value: {
      getRegistrations: vi
        .fn()
        .mockResolvedValue([
          { active: { scriptURL: "https://folio.test/sw.js" }, unregister },
        ]),
    },
  });
  render(<ServiceWorkerUpdater />);
  await act(async () => {});
  expect(state.register).not.toHaveBeenCalled();
  expect(unregister).toHaveBeenCalledOnce();
});

function withRegistrations(unregister: () => Promise<boolean>) {
  Object.defineProperty(navigator, "serviceWorker", {
    configurable: true,
    value: {
      getRegistrations: vi.fn().mockResolvedValue([
        { active: { scriptURL: "https://folio.test/sw.js" }, unregister },
        { active: { scriptURL: "https://folio.test/other.js" }, unregister },
      ]),
    },
  });
}
it("drops the registration after the offline page's sw=bypass retry", async () => {
  // Reaching a page with sw=bypass means the worker showed the offline page
  // while the network worked. Unregister it and skip registering on this
  // load (re-registering while controlled would resurrect it); the next
  // load installs a fresh worker.
  window.history.replaceState(null, "", "/series/x?tab=issues&sw=bypass#top");
  const unregister = vi.fn().mockResolvedValue(true);
  withRegistrations(unregister);
  render(<ServiceWorkerUpdater />);
  await act(async () => {});
  expect(unregister).toHaveBeenCalledOnce();
  expect(state.register).not.toHaveBeenCalled();
  expect(window.location.pathname + window.location.search).toBe(
    "/series/x?tab=issues",
  );
  expect(window.location.hash).toBe("#top");
});
it("keeps the registration on an ordinary load", async () => {
  window.history.replaceState(null, "", "/series/x");
  const unregister = vi.fn().mockResolvedValue(true);
  withRegistrations(unregister);
  render(<ServiceWorkerUpdater />);
  await act(async () => {});
  expect(unregister).not.toHaveBeenCalled();
  expect(state.register).toHaveBeenCalledOnce();
});

describe("reload over an edited form", () => {
  async function offerReload() {
    render(
      <>
        <form>
          <input aria-label="Name" />
        </form>
        <ServiceWorkerUpdater />
      </>,
    );
    await act(async () => {
      state.listeners.waiting!();
    });
    fireEvent.input(screen.getByLabelText("Name"), {
      target: { value: "edited" },
    });
    await act(async () => {
      state.toast.mock.calls.at(-1)![1].action.onClick();
    });
  }

  it("asks in a dialog and activates the worker only on Reload", async () => {
    const confirm = vi.spyOn(window, "confirm");
    await offerReload();
    expect(
      screen.getByRole("alertdialog", { name: "Reload Folio?" }),
    ).toBeTruthy();
    expect(state.skip).not.toHaveBeenCalled();
    fireEvent.click(screen.getByRole("button", { name: "Reload" }));
    expect(state.skip).toHaveBeenCalledOnce();
    expect(confirm).not.toHaveBeenCalled();
    confirm.mockRestore();
  });

  it("does nothing on Cancel or Escape", async () => {
    await offerReload();
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    expect(screen.queryByRole("alertdialog")).toBeNull();
    await act(async () => {
      state.toast.mock.calls.at(-1)![1].action.onClick();
    });
    fireEvent.keyDown(screen.getByRole("alertdialog"), { key: "Escape" });
    expect(screen.queryByRole("alertdialog")).toBeNull();
    expect(state.skip).not.toHaveBeenCalled();
  });
});

describe("one offer per release", () => {
  function foreground() {
    document.dispatchEvent(new Event("visibilitychange"));
  }
  beforeEach(() => {
    vi.useFakeTimers();
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  it("does not offer again on every return to the app", async () => {
    render(<ServiceWorkerUpdater />);
    await act(async () => {
      state.listeners.waiting!();
    });
    expect(state.toast).toHaveBeenCalledTimes(1);
    // Reopening the app, again and again, with the offer left unanswered.
    for (let i = 0; i < 5; i++) {
      vi.advanceTimersByTime(60_000);
      foreground();
    }
    expect(state.toast).toHaveBeenCalledTimes(1);
    vi.advanceTimersByTime(UNANSWERED_SNOOZE_MS);
    foreground();
    expect(state.toast).toHaveBeenCalledTimes(2);
  });

  it("holds the offer back longer after Later", async () => {
    render(<ServiceWorkerUpdater />);
    await act(async () => {
      state.listeners.waiting!();
    });
    state.toast.mock.calls.at(-1)![1].cancel.onClick();
    vi.advanceTimersByTime(UNANSWERED_SNOOZE_MS + 60_000);
    foreground();
    expect(state.toast).toHaveBeenCalledTimes(1);
    vi.advanceTimersByTime(LATER_SNOOZE_MS);
    foreground();
    expect(state.toast).toHaveBeenCalledTimes(2);
  });

  it("still offers at once when asked from Settings", async () => {
    render(<ServiceWorkerUpdater />);
    await act(async () => {
      state.listeners.waiting!();
    });
    state.toast.mock.calls.at(-1)![1].cancel.onClick();
    window.dispatchEvent(new Event("folio:check-update"));
    expect(state.toast).toHaveBeenCalledTimes(2);
  });
});

describe("Reload always reloads", () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });
  afterEach(() => {
    vi.useRealTimers();
  });
  async function accept() {
    render(<ServiceWorkerUpdater />);
    await act(async () => {
      state.listeners.waiting!();
    });
    await act(async () => {
      state.toast.mock.calls.at(-1)![1].action.onClick();
    });
  }

  it("reloads at once when no worker is waiting any more", async () => {
    // The new worker already activated (this page was uncontrolled or
    // suspended at the time), so no change of controller will follow.
    Object.defineProperty(navigator, "serviceWorker", {
      configurable: true,
      value: {
        getRegistration: vi.fn().mockResolvedValue({ active: {} }),
      },
    });
    await accept();
    expect(state.reload).toHaveBeenCalledOnce();
  });

  it("waits for the waiting worker, then reloads anyway", async () => {
    Object.defineProperty(navigator, "serviceWorker", {
      configurable: true,
      value: {
        getRegistration: vi.fn().mockResolvedValue({ waiting: {} }),
      },
    });
    await accept();
    expect(state.skip).toHaveBeenCalledOnce();
    expect(state.reload).not.toHaveBeenCalled();
    vi.advanceTimersByTime(ACCEPT_RELOAD_FALLBACK_MS);
    expect(state.reload).toHaveBeenCalledOnce();
  });

  it("reloads when the new worker takes control", async () => {
    Object.defineProperty(navigator, "serviceWorker", {
      configurable: true,
      value: {
        getRegistration: vi.fn().mockResolvedValue({ waiting: {} }),
      },
    });
    await accept();
    await act(async () => {
      state.listeners.controlling!();
    });
    expect(state.reload).toHaveBeenCalledOnce();
  });
});
