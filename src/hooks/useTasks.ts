import { useState, useCallback, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { Task } from "../types";

export function useTasks() {
  const [tasks, setTasks] = useState<Task[]>([]);
  const [loading, setLoading] = useState(true);

  const refresh = useCallback(async () => {
    try {
      const result = await invoke<Task[]>("get_tasks");
      setTasks(result);
    } catch (err) {
      console.error("Failed to fetch tasks:", err);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  const createTask = useCallback(
    async (
      name: string,
      workingDirectory: string,
      opts?: {
        description?: string;
        branchPattern?: string;
        windowTitlePatterns?: string[];
      }
    ) => {
      const task = await invoke<Task>("create_task", {
        name,
        workingDirectory,
        description: opts?.description ?? null,
        branchPattern: opts?.branchPattern ?? null,
        windowTitlePatterns: opts?.windowTitlePatterns ?? null,
      });
      setTasks((prev) => [...prev, task]);
      return task;
    },
    []
  );

  const updateTask = useCallback(
    async (id: string, updates: Partial<Omit<Task, "id">>) => {
      const task = await invoke<Task>("update_task", { id, ...updates });
      setTasks((prev) => prev.map((t) => (t.id === id ? task : t)));
      return task;
    },
    []
  );

  const deleteTask = useCallback(async (id: string) => {
    await invoke<void>("delete_task", { id });
    setTasks((prev) => prev.filter((t) => t.id !== id));
  }, []);

  const activateTask = useCallback(async (id: string) => {
    const task = await invoke<Task>("activate_task", { id });
    // Refresh full list since activation reorders and updates all tasks
    const result = await invoke<Task[]>("get_tasks");
    setTasks(result);
    return task;
  }, []);

  const focusWindows = useCallback(async (pattern: string) => {
    return invoke<number>("focus_windows_matching", { pattern });
  }, []);

  const minimizeOthers = useCallback(async (patterns: string[]) => {
    return invoke<number>("minimize_non_matching", { patterns });
  }, []);

  return {
    tasks,
    setTasks,
    loading,
    createTask,
    updateTask,
    deleteTask,
    activateTask,
    focusWindows,
    minimizeOthers,
    refresh,
  };
}
