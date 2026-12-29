---
'tauri-utils': patch:perf
---

Avoid heap-allocating a lowercase suffix `String` and bypass `Display` formatting in `MimeType` URI parsing.
