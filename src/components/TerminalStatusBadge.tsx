import type { TerminalSession } from "../types";

interface Props {
  session: TerminalSession;
}

const STATUS_CONFIG = {
  running: { color: "text-emerald-400", dot: "bg-emerald-400", label: "running" },
  waitingForInput: { color: "text-amber-400", dot: "bg-amber-400", label: "waiting" },
  idle: { color: "text-gray-400", dot: "bg-gray-500", label: "idle" },
  completed: { color: "text-blue-400", dot: "bg-blue-400", label: "done" },
  failed: { color: "text-red-400", dot: "bg-red-400", label: "failed" },
} as const;

export function TerminalStatusBadge({ session }: Props) {
  const config = STATUS_CONFIG[session.status] ?? STATUS_CONFIG.idle;
  const isClaudeProcess = session.name.toLowerCase().includes("claude");

  return (
    <div className={`flex items-center gap-1.5 text-xs ${config.color}`}>
      <span
        className={`inline-block w-1.5 h-1.5 rounded-full ${config.dot} ${
          session.status === "running" ? "animate-pulse" : ""
        }`}
      />
      <span className="font-mono truncate max-w-[140px]">
        {isClaudeProcess ? "claude" : session.name}
      </span>
      <span className="text-gray-500">({config.label})</span>
      {isClaudeProcess && session.status === "waitingForInput" && (
        <span className="text-amber-400 font-bold ml-0.5">!</span>
      )}
    </div>
  );
}
