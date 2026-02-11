import { useState } from "react";

interface Props {
  onCreate: (
    name: string,
    workingDirectory: string,
    opts?: {
      description?: string;
      branchPattern?: string;
      windowTitlePatterns?: string[];
    }
  ) => Promise<void>;
  onCancel: () => void;
}

export function AddTaskDialog({ onCreate, onCancel }: Props) {
  const [name, setName] = useState("");
  const [workingDirectory, setWorkingDirectory] = useState("");
  const [description, setDescription] = useState("");
  const [branchPattern, setBranchPattern] = useState("");
  const [windowPatterns, setWindowPatterns] = useState("");
  const [submitting, setSubmitting] = useState(false);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!name.trim() || !workingDirectory.trim()) return;

    setSubmitting(true);
    try {
      await onCreate(name.trim(), workingDirectory.trim(), {
        description: description.trim() || undefined,
        branchPattern: branchPattern.trim() || undefined,
        windowTitlePatterns: windowPatterns
          .split(",")
          .map((s) => s.trim())
          .filter(Boolean),
      });
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <form
      onSubmit={handleSubmit}
      className="bg-gray-800 rounded-lg border border-gray-600 p-4 space-y-3"
    >
      <h3 className="text-sm font-semibold text-gray-200">New Task</h3>

      <div>
        <label className="block text-xs text-gray-400 mb-1">Name *</label>
        <input
          type="text"
          value={name}
          onChange={(e) => setName(e.target.value)}
          placeholder="Auth Redesign"
          className="w-full px-3 py-1.5 bg-gray-900 border border-gray-600 rounded text-sm text-gray-100 placeholder-gray-500 focus:border-blue-500 focus:outline-none"
          autoFocus
        />
      </div>

      <div>
        <label className="block text-xs text-gray-400 mb-1">
          Working Directory *
        </label>
        <input
          type="text"
          value={workingDirectory}
          onChange={(e) => setWorkingDirectory(e.target.value)}
          placeholder="/Users/you/project"
          className="w-full px-3 py-1.5 bg-gray-900 border border-gray-600 rounded text-sm text-gray-100 font-mono placeholder-gray-500 focus:border-blue-500 focus:outline-none"
        />
      </div>

      <div>
        <label className="block text-xs text-gray-400 mb-1">Description</label>
        <input
          type="text"
          value={description}
          onChange={(e) => setDescription(e.target.value)}
          placeholder="Redesigning the auth flow"
          className="w-full px-3 py-1.5 bg-gray-900 border border-gray-600 rounded text-sm text-gray-100 placeholder-gray-500 focus:border-blue-500 focus:outline-none"
        />
      </div>

      <div>
        <label className="block text-xs text-gray-400 mb-1">
          Branch Pattern
        </label>
        <input
          type="text"
          value={branchPattern}
          onChange={(e) => setBranchPattern(e.target.value)}
          placeholder="feat/auth*"
          className="w-full px-3 py-1.5 bg-gray-900 border border-gray-600 rounded text-sm text-gray-100 font-mono placeholder-gray-500 focus:border-blue-500 focus:outline-none"
        />
      </div>

      <div>
        <label className="block text-xs text-gray-400 mb-1">
          Window Title Patterns (comma-separated)
        </label>
        <input
          type="text"
          value={windowPatterns}
          onChange={(e) => setWindowPatterns(e.target.value)}
          placeholder="auth-redesign, VS Code - auth"
          className="w-full px-3 py-1.5 bg-gray-900 border border-gray-600 rounded text-sm text-gray-100 placeholder-gray-500 focus:border-blue-500 focus:outline-none"
        />
      </div>

      <div className="flex justify-end gap-2 pt-1">
        <button
          type="button"
          onClick={onCancel}
          className="px-3 py-1.5 text-xs text-gray-400 hover:text-gray-200 transition-colors"
        >
          Cancel
        </button>
        <button
          type="submit"
          disabled={!name.trim() || !workingDirectory.trim() || submitting}
          className="px-3 py-1.5 text-xs bg-blue-600 text-white rounded hover:bg-blue-500 disabled:opacity-40 disabled:cursor-not-allowed transition-colors"
        >
          {submitting ? "Creating..." : "Create Task"}
        </button>
      </div>
    </form>
  );
}
