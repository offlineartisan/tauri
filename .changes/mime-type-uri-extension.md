---
'tauri-utils': patch:bug
---

Fix `MimeType` URI extension parsing to ignore query strings and fragments and avoid matching dotless path segments or dotfiles as file extensions.
