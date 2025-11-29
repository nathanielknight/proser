import { minimalSetup } from "codemirror"
import { EditorView, highlightActiveLine } from "@codemirror/view"
import {dracula} from '@ddietr/codemirror-themes/dracula'

// Hide the existing textarea
let textarea = document.querySelector('textarea');
textarea.style.display = "none";

const dimOtherLines = EditorView.baseTheme({
  ".cm-line:not(.cm-activeLine)": {
    opacity: "0.2",
  },
});

// Create a CodeMirror editor with the textarea's contents
let view = new EditorView({
    doc: textarea.value,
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
textarea.insertAdjacentElement("afterend", view.dom);

// When submitting the form, update the textarea with the editor's
// contents so that they're included with the form submission.
textarea.parentElement.onsubmit = function () {
    textarea.value = view.state.doc;
}
