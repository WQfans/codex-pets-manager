export type PetStatus = "ready" | "broken";

export type InstalledPet = {
  slug: string;
  displayName: string | null;
  path: string;
  spritesheetType: "webp" | "png" | null;
  status: PetStatus;
  problem: string | null;
  metadata: Record<string, unknown> | null;
};

export type HistoryAction = "install" | "reinstall" | "uninstall";

export type DownloadHistoryEvent = {
  slug: string;
  displayName: string | null;
  action: HistoryAction;
  timestamp: string;
  petDir: string;
  sourceCommand: string | null;
  sourceUrl: string | null;
};

export type CcpetsConfig = {
  activeSlug: string | null;
  overlayVisible: boolean;
  alwaysOnTop: boolean;
  clickThrough: boolean;
  size: number;
  position: { x: number; y: number } | null;
};

export type CcpetsState = {
  activeSlug: string | null;
  mood: string;
  lastEvent: string | null;
  updatedAt: string;
};

export type CcpetsEvent = {
  event: string;
  mood: string;
  timestamp: string;
};

export type ClaudeIntegrationStatus = {
  settingsPath: string;
  settingsExists: boolean;
  hooksInstalled: boolean;
};
