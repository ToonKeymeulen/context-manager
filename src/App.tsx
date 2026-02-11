import { useState } from "react";
import { TaskStack } from "./components/TaskStack";
import { AddTaskDialog } from "./components/AddTaskDialog";
import { useTasks } from "./hooks/useTasks";
import { useMonitorUpdates } from "./hooks/useTauriEvents";

function App() {
  const {
    tasks,
    setTasks,
    loading,
    createTask,
    deleteTask,
    activateTask,
    focusWindows,
  } = useTasks();
  const [showForm, setShowForm] = useState(false);

  useMonitorUpdates(tasks, setTasks);

  const handleFocusWindows = async (patterns: string[]) => {
    for (const pattern of patterns) {
      await focusWindows(pattern);
    }
  };

  const waitingCount = tasks.reduce(
    (count, task) =>
      count +
      task.terminalSessions.filter(
        (s) =>
          s.name.toLowerCase().includes("claude") &&
          s.status === "waitingForInput"
      ).length,
    0
  );

  return (
    <div className="flex flex-col h-screen bg-gray-900 text-gray-100 select-none">
      {/* Header */}
      <header className="flex items-center justify-between px-4 py-3 border-b border-gray-800 shrink-0">
        <div className="flex items-center gap-2">
          <h1 className="text-sm font-semibold tracking-tight">
            Context Stack
          </h1>
          {waitingCount > 0 && (
            <span className="px-1.5 py-0.5 text-xs bg-amber-500/20 text-amber-400 rounded font-medium">
              {waitingCount} waiting
            </span>
          )}
        </div>
        <button
          onClick={() => setShowForm(!showForm)}
          className="px-2.5 py-1 text-xs bg-blue-600 text-white rounded hover:bg-blue-500 transition-colors"
        >
          {showForm ? "Cancel" : "+ Task"}
        </button>
      </header>

      {/* Main content */}
      <main className="flex-1 overflow-y-auto p-3 space-y-3">
        {showForm && (
          <AddTaskDialog
            onCreate={async (name, dir, opts) => {
              await createTask(name, dir, opts);
              setShowForm(false);
            }}
            onCancel={() => setShowForm(false)}
          />
        )}

        {loading ? (
          <div className="text-center py-12 text-gray-500 text-sm">
            Loading...
          </div>
        ) : (
          <TaskStack
            tasks={tasks}
            onActivate={activateTask}
            onDelete={deleteTask}
            onFocusWindows={handleFocusWindows}
          />
        )}
      </main>

      {/* Footer status */}
      <footer className="px-4 py-2 border-t border-gray-800 text-xs text-gray-500 shrink-0">
        {tasks.length} task{tasks.length !== 1 ? "s" : ""} ·{" "}
        {tasks.filter((t) => t.isActive).length > 0
          ? `Active: ${tasks.find((t) => t.isActive)?.name}`
          : "No active task"}
      </footer>
    </div>
  );
}

export default App;
