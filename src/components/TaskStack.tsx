import type { Task } from "../types";
import { TaskCard } from "./TaskCard";

interface Props {
  tasks: Task[];
  onActivate: (id: string) => void;
  onDelete: (id: string) => void;
  onFocusWindows: (patterns: string[]) => void;
}

export function TaskStack({ tasks, onActivate, onDelete, onFocusWindows }: Props) {
  // Active task first, then sorted by last active time (most recent first)
  const sorted = [...tasks].sort((a, b) => {
    if (a.isActive && !b.isActive) return -1;
    if (!a.isActive && b.isActive) return 1;
    return new Date(b.lastActiveAt).getTime() - new Date(a.lastActiveAt).getTime();
  });

  if (sorted.length === 0) {
    return (
      <div className="text-center py-12 text-gray-500">
        <p className="text-sm">No tasks yet</p>
        <p className="text-xs mt-1">Create a task to start tracking your work contexts</p>
      </div>
    );
  }

  return (
    <div className="space-y-2">
      {sorted.map((task) => (
        <TaskCard
          key={task.id}
          task={task}
          onActivate={onActivate}
          onDelete={onDelete}
          onFocusWindows={onFocusWindows}
        />
      ))}
    </div>
  );
}
