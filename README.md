# <img src="docs/assets/icon-concepts/icon3c-2-256.png" width="28" valign="middle"/> ToastBar

**A free, open-source alternative to Snipdo for Windows.**

ToastBar is a lightweight Windows tray app that pops up an AI-powered action bar whenever you select text, letting you translate, summarize, rewrite, search, or run any custom prompt in one click, right where you're working.

<p align="center">
  <a href="https://apps.microsoft.com/detail/9P70G14963BX"><img src="https://img.shields.io/badge/Microsoft%20Store-Get%20it%20Free-0078D4?style=flat-square" alt="Microsoft Store" /></a>
</p>

<p align="center">
  <img src="docs/assets/toastbar-demo.gif" alt="ToastBar action bar popping up above selected text in a text editor" width="560">
</p>

---

## How It Works

ToastBar watches your mouse and keyboard globally and shows a floating action bar above your cursor whenever text is selected.

| Trigger | How to activate |
|---------|----------------|
| **Mouse drag** | Click and drag to select text anywhere on screen. When you release the mouse button, ToastBar reads the selection and shows the action bar. |
| **Double-click** | Double-click a word in a text field. ToastBar detects the word selection and shows the action bar. |
| **Keyboard selection** | Select text with **Shift + arrow keys**, **Shift + Home/End/Page Up/Down**, or **Ctrl+A**. The bar appears as soon as you release the selection keys. |
| **Custom hotkey** | Press your configured shortcut (set in Settings) to trigger the bar for whatever text is currently selected. |
| **Long press** | Hold the left mouse button (300 ms or more) without dragging in a text field. The action bar appears with clipboard/paste actions available. |

Click any action button to run it. Dismiss with **Esc**, a **right-click**, a clipboard shortcut (**Ctrl+C/X/V**), or clicking outside the bar.

The triggers can be toggled one by one in Settings. Actions are filtered at runtime: LLM actions stay hidden until an API key is saved, and write actions (Paste/Cut/etc.) only appear in editable controls.

A **Trigger sensitivity** setting tunes how eagerly the bar appears across five levels (Minimum → Maximum): strict levels only pop up on confirmed selections in editable controls, while relaxed levels also react to focused text fields and a broader set of controls. At Relaxed and Maximum — and via the custom hotkey at any level — if an app does not expose its selection to Windows UIA, ToastBar falls back to a verified clipboard copy (Ctrl+C); terminals and password managers are always excluded.

---

## Why ToastBar?

[Snipdo](https://snipdo-app.com/) pioneered the idea of a floating toolbar on text selection, but it's **subscription-only**. ToastBar is the free, open-source answer:

| | ToastBar | Snipdo |
|---|---|---|
| Price | **Free** | Subscription |
| Source | **Open source** (MIT) | Closed |
| AI provider | **Any OpenAI-compatible API** | Proprietary |
| Custom prompts | **Unlimited** | Limited |
| Local models | **Yes** (Ollama, LM Studio, llama.cpp, vLLM) | No |
| Platform | Windows 10/11 | Windows |

---

## Features

- **Instant action bar** - select any text anywhere on Windows and get a floating pill menu above your cursor
- **Multiple trigger methods** - mouse drag, double-click, keyboard selection (Shift+arrows / Ctrl+A), long-press, or a custom hotkey
- **Adjustable trigger sensitivity** - five levels from Minimum (confirmed selections in editable fields only) to Maximum (a focused text element alone is enough)
- **AI actions** - Replace, Copy to clipboard, or Popup with AI-generated results
- **Processing indicator** - a small "Processing…" pill shows while an AI call is running
- **Utility actions** - Copy, Cut, Paste, key simulation, and Google Search without any AI calls
- **Keyboard-friendly** - works with Shift+arrow key selection and Ctrl+A; Paste/Cut automatically hidden in read-only contexts
- **Sound effects** - a short confirmation sound when actions complete (toggle in Settings)
- **Bring your own model** - ten built-in presets (OpenRouter including free models, OpenAI, Groq, Google Gemini, DeepSeek, Mistral, Ollama, LM Studio, llama.cpp, vLLM) or any custom OpenAI-compatible endpoint
- **Custom prompts** - add, edit, and reorder AI actions with your own templates using `{text}` as a placeholder
- **Quick actions** - toggleable clipboard/utility buttons on the bar (Copy, Cut, Paste, Select All, Search, Simulate Key)
- **Action packs** - import/export your action sets as a single JSON file
- **Themes and locales** - Dark / Light / System (follows Windows) themes with a lavender accent, and a localized UI in 10 languages
- **Custom hotkey** - configure any key combination (e.g. Ctrl+Shift+Space) in Settings to trigger the bar on demand
- **Privacy** - API keys encrypted with Windows DPAPI; fully offline with local models (Ollama / LM Studio / llama.cpp / vLLM)
- **Self-updating installer** - startup checks for new releases and can apply them silently (no restart prompt, no UAC)
- **Windows-managed startup** - packaged builds use Windows' own Startup Apps settings instead of the registry Run key (installer and portable builds use the HKCU Run key)

---

## Getting Started

### Requirements

- Windows 10 or 11 (x64)

### Download

- **Microsoft Store**: [Get it on Microsoft Store](https://apps.microsoft.com/detail/9P70G14963BX) - updates are handled automatically by the Store.
- **Installer**: Grab the latest release from the [Releases](https://github.com/CrowKing63/ToastBar/releases) page and run `ToastBar-<version>-Setup.exe` - installs per-user to `%LocalAppData%\ToastBar` with an uninstaller. The app checks for new releases on startup and can update itself silently (no restart prompt, no UAC).
- **Portable**: Extract the zip and run `ToastBar.exe` directly - no installation required. Settings (`settings.json`) are stored in the same folder as the executable, so deleting the folder removes the app and all of its settings.


### First-time Setup

1. Run `ToastBar.exe` - a tray icon appears in the bottom-right corner
2. Double-click the tray icon (or right-click -> **Settings**)
3. Choose your AI provider and enter your API key
4. Start selecting text anywhere on your desktop

#### Free option - no credit card required

Select **OpenRouter** as the provider and use `openrouter/free` as the model name. OpenRouter automatically routes to available free models at no cost.

---

## Configuration

### Providers

| Provider | Base URL | Notes |
|---|---|---|
| OpenRouter (default) | `https://openrouter.ai/api/v1` | Free tier available |
| OpenAI | `https://api.openai.com/v1` | Requires paid key |
| Groq | `https://api.groq.com/openai/v1` | |
| Google Gemini | `https://generativelanguage.googleapis.com/v1beta/openai/` | |
| DeepSeek | `https://api.deepseek.com/v1` | |
| Mistral | `https://api.mistral.ai/v1` | |
| Ollama (local) | `http://localhost:11434/v1` | No API key needed |
| LM Studio (local) | `http://localhost:1234/v1` | No API key needed |
| llama.cpp (local) | `http://localhost:8080/v1` | No API key needed |
| vLLM (local) | `http://localhost:8000/v1` | No API key needed |
| Any other | custom URL | Must be OpenAI-compatible |

### Action Types

| Output Mode | Description |
|---|---|
| `Replace` | AI result overwrites your selected text (Ctrl+V) |
| `Copy` | AI result is copied to clipboard |
| `Popup` | AI result shown in a floating window with configurable auto-close or manual close |
| `DirectCopy` | Copies selected text as-is - no AI |
| `Cut` | Cuts selected text - no AI |
| `Paste` | Pastes clipboard at cursor - no AI |
| `Browser` | Opens Google Search with selected text - no AI |
| `SimulateKey` | Presses a key at the cursor - key name set in the Prompt field (see below) - no AI |
| `SelectAll` | Selects all text in the focused control (Ctrl+A) - no AI |

#### SimulateKey - supported key names

Set **Output** to `SimulateKey` and put one of the following key names in the **Prompt** field:

| Prompt value | Key pressed |
|---|---|
| `Enter` or `Return` | Enter |
| `Space` | Space bar |
| `Delete` | Delete |
| `Backspace` | Backspace |
| `Escape` or `Esc` | Escape |
| `Tab` | Tab |

**Example - press Enter after selecting text:**

```text
Name:   Confirm
Prompt: Enter
Output: SimulateKey
```

### Custom Prompt Example

```text
Name: Fix English
Prompt: Correct grammar and make the following text sound natural and professional: {text}
Output: Replace
```

---

## Building from Source

```bash
git clone https://github.com/CrowKing63/ToastBar.git
cd ToastBar
cargo build --release
./target/release/ToastBar.exe
```

**Requirements:** Rust toolchain, Windows 10/11 x64

The app is a single Rust binary (egui/Win32) with no .NET runtime dependency. Run tests with `cargo test`.

On machines where MSVC's `msvcrt.lib` is not on `LIB`, export the VS 18 library directories before building:

```
export LIB="<MSVC>/lib/x64;<MSVC>/lib/onecore/x64"
```

### Modes

The same executable switches mode by argument:

- no argument: parent process — tray icon, global hooks, trigger classifier and action executor; `--restart` retries the single-instance lock for up to 5 s instead of exiting immediately (manual use)
- `--overlay`: transparent action-bar child, state passed via `--state <json>`, dismissed by writing to the `--dismiss <path>` flag file
- `--settings`: settings window child
- `--popup`: result popup child, state passed via `--state <json>`
- `--processing`: processing-pill child, state passed via `--state <json>`, dismissed via `--dismiss <path>`

The overlay child's exit code `100 + index` selects the action at visible position `index`; any other exit code just closes the bar.

### Packaging

```
powershell -ExecutionPolicy Bypass -File scripts/Build-Installer.ps1
powershell -ExecutionPolicy Bypass -File scripts/Build-Portable.ps1
```

The installer output is `dist/ToastBar-<version>-Setup.exe`; the portable zip is `dist/ToastBar-<version>-Portable.zip` and contains a single `ToastBar.exe` inside an `ToastBar-<version>\` wrapper folder. Installed settings live in `%APPDATA%/ToastBar/settings.json`; the portable build stores them beside the exe.


### Verification scripts

- `tools/phase1_e2e.py`: synthetic SendInput against Notepad, asserts trigger→overlay→Copy. It injects global input; run it only when you are at the desktop and ready to watch.
- `tools/check_comments.py`: comment-style linter for the repo's source files.

See `docs/rust-rewrite-spec.md` for the full design, decisions and verified results.

---

## Security / Antivirus False Positives

ToastBar releases are currently **unsigned**. No code-signing certificate is applied to the binaries. Some antivirus heuristics flag unsigned executables as suspicious, even when the code is entirely benign. (The previous `Update.exe` false positive from the Velopack auto-updater no longer applies — updates now run through the standard Inno installer.)

### What you can do

- **Verify the source**: You can inspect the full source code of ToastBar in this repository. Releases are built automatically by [GitHub Actions](.github/workflows/release.yml) from this source with no manual steps.
- **Allow the file** in your antivirus if it is flagged, then re-run the installer.

### Long-term fix

Code signing requires purchasing an OV or EV certificate ($100-$500/yr). This is on the roadmap. Once signed, AV false positives should disappear entirely.

---

## Contributing

Pull requests are welcome. For major changes, please open an issue first.

Areas where contributions are especially appreciated:

- **More default actions** - practical prompt templates for common tasks
- **UI improvements** - accessibility, animations, DPI edge cases
- **Localization** - translations for the Settings UI
- **Packaging** - winget manifest, code signing

---

## License

[MIT](LICENSE)

---

## Acknowledgements

Inspired by [Snipdo](https://snipdo-app.com/), which showed that a floating text-action toolbar on Windows is genuinely useful and that the market needs a free, open alternative.
