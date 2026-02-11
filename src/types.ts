export interface Task {
  id: string;
  name: string;
  description: string | null;
  workingDirectory: string;
  branchPattern: string | null;
  windowTitlePatterns: string[];
  createdAt: string;
  lastActiveAt: string;
  isActive: boolean;
  gitStatus: GitStatus | null;
  terminalSessions: TerminalSession[];
}

export interface GitStatus {
  branch: string;
  staged: number;
  modified: number;
  untracked: number;
  ahead: number;
  behind: number;
}

export interface TerminalSession {
  pid: number;
  name: string;
  status: SessionStatus;
  cwd: string | null;
  cpuUsage: number;
}

export type SessionStatus =
  | "idle"
  | "running"
  | "waitingForInput"
  | "completed"
  | "failed";

export interface WindowInfo {
  appName: string;
  title: string;
  isVisible: boolean;
}

export interface MonitorUpdate {
  taskId: string;
  gitStatus: GitStatus | null;
  terminalSessions: TerminalSession[];
  matchedWindows: WindowInfo[];
  timestamp: string;
}
