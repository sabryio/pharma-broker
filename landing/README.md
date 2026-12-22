# PharmaBridge landing page

Two builds of one page, one per language:

- `index.html` — Arabic (RTL). This is the default: it sells to pharmacy owners in Egypt, and the board they use is Arabic.
- `en.html` — English.

Serve the folder over HTTP (`python3 -m http.server` here) rather than opening the files directly; the pages load `assets/` and `shots/` by relative path and the kit's scripts are ES modules, which do not run from `file://`.

## Screenshots: which are current

The five captures in `shots/` came from the app as it stood in mid-December 2026 and may predate later UI changes: the board in Arabic, the board in English, the board in dark mode, and the groups screen in Arabic and English. The page markup, layout and copy are current.

Re-shoot them from the app when it is current, keeping the same file names and crops. The two groups screenshots are small by design, so a capture that is mostly empty chrome will read thin in that section.

No customer names or phone numbers appear in any capture. A verification section that would have needed them was dropped rather than shipped masked.

`plan.md` holds the build record: what is built, the accepted divergences from the kit's checker with their reasons, the standing rules (Modern Standard Arabic, ar-EG figures), and the stated type deviation.
