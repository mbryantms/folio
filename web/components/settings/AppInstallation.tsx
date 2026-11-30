"use client";
import { useState } from "react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { SettingsSection } from "./SettingsSection";
import {
  installInstructions,
  setInstallState,
  useInstall,
} from "@/lib/pwa/install";
import { collectDisplayDiagnostics } from "@/lib/pwa/diagnostics";
export function AppInstallation() {
  const { prompt, standalone } = useInstall();
  const [instructions, setInstructions] = useState("");
  const [details, setDetails] = useState("");
  // What this device reports about its screen, safe areas and service
  // worker: for reporting a layout problem only the device can show.
  const copyDetails = async () => {
    const text = JSON.stringify(await collectDisplayDiagnostics(), null, 1);
    setDetails(text);
    try {
      await navigator.clipboard.writeText(text);
      toast.success("Display details copied.");
    } catch {
      toast.message("Could not copy. Select the text below instead.");
    }
  };
  const install = async () => {
    if (!prompt) {
      setInstructions(installInstructions());
      return;
    }
    try {
      await prompt.prompt();
      const choice = await prompt.userChoice;
      setInstallState({
        prompt: null,
        standalone: choice.outcome === "accepted",
      });
    } catch {
      toast.error("Could not open installation. Try your browser’s menu.");
    }
  };
  return (
    <SettingsSection
      title="Folio app"
      description="Install Folio for easy access from your home screen or dock."
    >
      <div className="flex flex-wrap gap-3">
        <Button onClick={() => void install()} disabled={standalone}>
          {standalone ? "Running as an app" : "Install Folio"}
        </Button>
        <Button
          variant="outline"
          onClick={() => window.dispatchEvent(new Event("folio:check-update"))}
        >
          Check for updates
        </Button>
        <Button variant="ghost" onClick={() => void copyDetails()}>
          Copy display details
        </Button>
      </div>
      {instructions && (
        <p role="status" className="mt-3 text-sm">
          {instructions}
        </p>
      )}
      {details && (
        <pre className="bg-muted text-muted-foreground mt-3 max-h-64 overflow-auto rounded-md p-3 text-xs select-text">
          {details}
        </pre>
      )}
    </SettingsSection>
  );
}
