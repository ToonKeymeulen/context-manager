import type { GitStatus } from "../types";

interface Props {
  status: GitStatus;
}

export function GitStatusBadge({ status }: Props) {
  const parts: string[] = [];
  if (status.staged > 0) parts.push(`${status.staged} staged`);
  if (status.modified > 0) parts.push(`${status.modified} modified`);
  if (status.untracked > 0) parts.push(`${status.untracked} untracked`);

  const aheadBehind: string[] = [];
  if (status.ahead > 0) aheadBehind.push(`↑${status.ahead}`);
  if (status.behind > 0) aheadBehind.push(`↓${status.behind}`);

  return (
    <div className="flex items-center gap-2 text-xs">
      <span className="text-emerald-400 font-mono">{status.branch}</span>
      {parts.length > 0 && (
        <span className="text-yellow-400">{parts.join(" · ")}</span>
      )}
      {aheadBehind.length > 0 && (
        <span className="text-blue-400">{aheadBehind.join(" ")}</span>
      )}
    </div>
  );
}
