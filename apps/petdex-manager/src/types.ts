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
  petdexUrl: string | null;
};
