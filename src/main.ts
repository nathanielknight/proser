import { minimalSetup } from "codemirror"
import { EditorView, highlightActiveLine } from "@codemirror/view"
import {dracula} from '@ddietr/codemirror-themes/dracula'

import { invoke } from "@tauri-apps/api/core";


// Plugin for in-editor styling.
const dimOtherLines = EditorView.baseTheme({
  ".cm-line:not(.cm-activeLine)": {
    opacity: "0.2",
  },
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
    ],
    lineWrapping: true,    
});

// Insert the editor into the document
document.getElementById("editor").insertAdjacentElement("afterbegin", view.dom);

window.addEventListener("DOMContentLoaded", () => {
  document.getElementById("editor").insertAdjacentElement("afterbegin", view.dom);
});
