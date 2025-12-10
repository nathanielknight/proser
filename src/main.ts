import { minimalSetup } from "codemirror"
import { EditorView, highlightActiveLine } from "@codemirror/view"
import {dracula} from '@ddietr/codemirror-themes/dracula'
import { open, save } from "@tauri-apps/plugin-dialog"
import { readTextFile, writeTextFile } from "@tauri-apps/plugin-fs"

// Track the currently opened file path
let currentFilePath: string | undefined = undefined;

// Track whether the file has unsaved changes
let isDirty: boolean = false;

// Plugin for in-editor styling.
const dimOtherLines = EditorView.baseTheme({
  ".cm-line:not(.cm-activeLine)": {
    opacity: "0.4",
  },
});

// Status indicator element
let statusIndicator: HTMLDivElement;

// Word count indicator element
let wordCountIndicator: HTMLDivElement;

// Update the status indicator UI
function updateStatusIndicator() {
  if (!statusIndicator) return;

  if (isDirty) {
    statusIndicator.textContent = "●";
    statusIndicator.title = "Unsaved changes";
    statusIndicator.style.color = "#ff5555";
  } else {
    statusIndicator.textContent = "";
    statusIndicator.title = "All changes saved";
  }
}

// Count words in text
function countWords(text: string): number {
  const trimmed = text.trim();
  if (trimmed === "") return 0;
  return trimmed.split(/\s+/).length;
}

// Update the word count display
function updateWordCount() {
  if (!wordCountIndicator) return;

  const text = view.state.doc.toString();
  const wordCount = countWords(text);
  wordCountIndicator.textContent = `${wordCount} words`;
}

// Set dirty status and update indicator
function setDirty(dirty: boolean) {
  isDirty = dirty;
  updateStatusIndicator();
}

// Extension to track document changes
const trackChanges = EditorView.updateListener.of((update) => {
  if (update.docChanged) {
    setDirty(true);
    updateWordCount();
  }
});

const INITIAL = `Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat.

Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum.
`;


let view = new EditorView({
    doc: INITIAL,
    extensions: [
        EditorView.lineWrapping,
        minimalSetup,
        dracula,
        highlightActiveLine(),
        dimOtherLines,
        trackChanges,
    ],
});

const setEditorContent = (content: string): void => {
  view.dispatch({
    changes: {
      from: 0,
      to: view.state.doc.length,
      insert: content
    }
  });
}

// File operation functions
async function saveFile() {
  const content = view.state.doc.toString();

  if (!currentFilePath) {
    // No file path set, prompt user to choose location
    const filePath = await save({
      filters: [{
        name: 'Text Files',
        extensions: ['txt', 'md', '*']
      }]
    });

    if (!filePath) return; // User cancelled
    currentFilePath = filePath;
  }

  await writeTextFile(currentFilePath, content);
  setDirty(false);
}

async function saveFileAs() {
  const content = view.state.doc.toString();

  const filePath = await save({
    filters: [{
      name: 'Text Files',
      extensions: ['txt', 'md', '*']
    }]
  });

  if (!filePath) return; // User cancelled

  currentFilePath = filePath;
  await writeTextFile(currentFilePath, content);
  setDirty(false);
}

async function openFile() {
  const filePath = await open({
    multiple: false,
    filters: [{
      name: 'Text Files',
      extensions: ['txt', 'md', '*']
    }]
  });

  if (!filePath) return; // User cancelled

  const content = await readTextFile(filePath as string);
  currentFilePath = filePath as string;

  // Replace editor content
  setEditorContent(content);
  setDirty(false);
}

window.addEventListener("DOMContentLoaded", () => {
  console.log("initializing");
  // Insert the editor into the document
  document.getElementById("editor")!.insertAdjacentElement("afterbegin", view.dom);

  // Create and add status indicator
  statusIndicator = document.createElement("div");
  statusIndicator.style.position = "fixed";
  statusIndicator.style.top = "10px";
  statusIndicator.style.right = "10px";
  statusIndicator.style.fontSize = "20px";
  statusIndicator.style.zIndex = "1000";
  statusIndicator.style.userSelect = "none";
  statusIndicator.style.cursor = "default";
  document.body.appendChild(statusIndicator);
  updateStatusIndicator();

  // Create and add word count indicator
  wordCountIndicator = document.createElement("div");
  wordCountIndicator.style.position = "fixed";
  wordCountIndicator.style.top = "10px";
  wordCountIndicator.style.left = "10px";
  wordCountIndicator.style.fontSize = "14px";
  wordCountIndicator.style.opacity = "0.6";
  wordCountIndicator.style.zIndex = "1000";
  wordCountIndicator.style.userSelect = "none";
  wordCountIndicator.style.cursor = "default";
  document.body.appendChild(wordCountIndicator);
  updateWordCount();

  // Add keyboard shortcuts for file operations
  window.addEventListener("keydown", (e) => {
    // Check for Command key (macOS) or Ctrl key (Windows/Linux)
    if (e.metaKey || e.ctrlKey) {
      if (e.key === 's' && e.shiftKey) {
        // Command+Shift+S: Save As
        e.preventDefault();
        saveFileAs();
      } else if (e.key === 's') {
        // Command+S: Save
        e.preventDefault();
        saveFile();
      } else if (e.key === 'o') {
        // Command+O: Open
        e.preventDefault();
        openFile();
      }
    }
  });
});
