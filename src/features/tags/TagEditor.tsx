import { useState } from "react";

interface TagEditorProps {
  tags: string[];
  onChange: (tags: string[]) => void;
}

function cleanTags(tags: string[]) {
  const seen = new Set<string>();
  return tags
    .map((tag) => tag.trim())
    .filter((tag) => tag.length > 0)
    .filter((tag) => {
      const key = tag.toLocaleLowerCase();
      if (seen.has(key)) {
        return false;
      }
      seen.add(key);
      return true;
    });
}

export function TagEditor({ tags, onChange }: TagEditorProps) {
  const [draft, setDraft] = useState("");

  function addTag() {
    const nextTags = cleanTags([...tags, draft]);
    onChange(nextTags);
    setDraft("");
  }

  function removeTag(tagToRemove: string) {
    onChange(tags.filter((tag) => tag !== tagToRemove));
  }

  return (
    <div className="tag-editor-panel">
      <div className="tag-list" aria-label="Current tags">
        {tags.length > 0 ? (
          tags.map((tag) => (
            <button
              className="tag-chip"
              key={tag}
              onClick={() => removeTag(tag)}
              type="button"
            >
              {tag}
            </button>
          ))
        ) : (
          <span className="muted">No tags</span>
        )}
      </div>
      <div className="tag-input-row">
        <input
          aria-label="Add tag"
          value={draft}
          onChange={(event) => setDraft(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              addTag();
            }
          }}
        />
        <button onClick={addTag} type="button">
          Add
        </button>
      </div>
    </div>
  );
}
