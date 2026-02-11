import type { Task } from "../types";
import { GitStatusBadge } from "./GitStatusBadge";
import { TerminalStatusBadge } from "./TerminalStatusBadge";

interface Props {
  task: Task;
  onActivate: (id: string) => void;
  onDelete: (id: string) => void;
  onFocusWindows: (patterns: string[]) => void;
}

export function TaskCard({ task, onActivate, onDelete, onFocusWindows }: Props) {
  const hasWaitingClaude = task.terminalSessions.some(
    (s) =>
      s.name.toLowerCase().includes("claude") &&
      s.status === "waitingForInput"
  );

  if (!task.isActive) {
    // Collapsed card for inactive tasks
    return (
      <button
        onClick={() => onActivate(task.id)}
        className="w-full text-left px-4 py-3 bg-gray-800 rounded-lg border border-gray-700 hover:border-gray-500 hover:bg-gray-750 transition-colors"
      >
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2 min-w-0">
            <span className="text-sm font-medium truncate">{task.name}</span>
            {task.gitStatus && (
              <span className="text-xs text-emerald-400 font-mono shrink-0">
                {task.gitStatus.branch}
              </span>
            )}
          </div>
          <div className="flex items-center gap-2 shrink-0">
            {task.terminalSessions.length > 0 && (
              <span className="text-xs text-gray-500">
                {task.terminalSessions.length} proc
              </span>
            )}
            {hasWaitingClaude && (
              <span className="text-amber-400 text-sm font-bold" title="Claude waiting for input">
                !
              </span>
            )}
          </div>
        </div>
      </button>
    );
  }

  // Expanded card for active task
  return (
    <div className="px-4 py-4 bg-gray-800 rounded-lg border-2 border-blue-500/50 space-y-3">
      <div className="flex items-start justify-between">
        <div>
          <div className="flex items-center gap-2">
            <span className="text-blue-400 text-xs">*</span>
            <h2 className="text-sm font-semibold">{task.name}</h2>
          </div>
          {task.description && (
            <p className="text-xs text-gray-400 mt-0.5 ml-4">
              {task.description}
            </p>
          )}
        </div>
        <button
          onClick={() => onDelete(task.id)}
          className="text-gray-500 hover:text-red-400 text-xs px-1"
          title="Delete task"
        >
          x
        </button>
      </div>

      {/* Git status */}
      {task.gitStatus && (
        <div className="ml-4">
          <GitStatusBadge status={task.gitStatus} />
        </div>
      )}

      {/* Working directory */}
      <div className="ml-4 text-xs text-gray-500 font-mono truncate">
        {task.workingDirectory}
      </div>

      {/* Terminal sessions */}
      {task.terminalSessions.length > 0 && (
        <div className="ml-4 space-y-1">
          <span className="text-xs text-gray-500">Terminals:</span>
          {task.terminalSessions.map((session) => (
            <TerminalStatusBadge key={session.pid} session={session} />
          ))}
        </div>
      )}

      {/* Window patterns & actions */}
      {task.windowTitlePatterns.length > 0 && (
        <div className="ml-4 flex items-center gap-2">
          <span className="text-xs text-gray-500">
            {task.windowTitlePatterns.length} window pattern
            {task.windowTitlePatterns.length !== 1 ? "s" : ""}
          </span>
          <button
            onClick={() => onFocusWindows(task.windowTitlePatterns)}
            className="text-xs px-2 py-0.5 bg-blue-600/30 text-blue-300 rounded hover:bg-blue-600/50 transition-colors"
          >
            Focus All
          </button>
        </div>
      )}
    </div>
  );
}
