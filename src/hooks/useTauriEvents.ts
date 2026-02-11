import { useEffect, useRef, useState } from "react";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { MonitorUpdate, Task } from "../types";

export function useMonitorUpdates(
  tasks: Task[],
  setTasks: React.Dispatch<React.SetStateAction<Task[]>>
) {
  const [lastUpdate, setLastUpdate] = useState<MonitorUpdate | null>(null);
  const tasksRef = useRef(tasks);
  tasksRef.current = tasks;

  useEffect(() => {
    let unlisten: UnlistenFn | undefined;

    const setup = async () => {
      unlisten = await listen<MonitorUpdate>("monitor-update", (event) => {
        const update = event.payload;
        setLastUpdate(update);

        // Merge monitor data into the matching task
        setTasks((prev) =>
          prev.map((t) =>
            t.id === update.taskId
              ? {
                  ...t,
                  gitStatus: update.gitStatus,
                  terminalSessions: update.terminalSessions,
                }
              : t
          )
        );
      });
    };
    setup();

    return () => {
      if (unlisten) unlisten();
    };
  }, [setTasks]);

  return lastUpdate;
}
