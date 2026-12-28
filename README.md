<p align="center"><img src="assets/logo-256.png" width="128" alt="DeskMoth logo: a moth whose body is a mouse pointer"></p>

# DeskMoth: a lightweight OpenAI Skydive alternative for Windows

**DeskMoth is a free, open-source AI desktop agent for Windows in a single file under 1 MB.** Press Ctrl+Space, type what you want, and it opens apps, clicks, types and scrolls for you. Written in Rust. No Electron, no installer.

[Bahasa Indonesia](#bahasa-indonesia)

> **Status: early alpha.** Command mode has been tested under Wine. AI mode has been tested against a mock server only, not yet against real providers. Expect bugs.

## Why DeskMoth

- **Tiny:** one `.exe`, about 0.7 MB
- **Useful without AI:** everyday commands run on your PC, with no account
- **Bring your own AI:** any OpenAI-compatible endpoint that accepts images, such as Gemini or a local model in Ollama
- **Asks first:** it is designed to ask before sending, deleting or paying
- **Esc stops it**

## Quick start

1. Download `deskmoth.exe` from [Releases](https://github.com/Corporationakht/deskmoth/releases) and open it.
2. Press **Ctrl+Space**.
3. Type `open downloads` and press Enter.

The file is not code-signed yet, so Windows SmartScreen may warn you.

## Commands that need no AI

| Type | What happens |
| --- | --- |
| `open downloads` / `open notepad` / `open youtube.com` | Opens a folder, app or site |
| `search pasta recipe` / `search lofi on youtube` | Searches the web |
| `type hello` / `press ctrl+s` | Types or presses keys in the previous window |
| `scroll down` / `volume up` / `mute` / `screenshot` | Does what it says |

Anything else goes to the AI you connect in **Settings**.

## Privacy and safety

- In AI mode, a screenshot of your main display is sent to the AI address you chose at every step. With a model on your own PC, it stays there.
- Your API key is encrypted with Windows DPAPI.
- The confirmation check relies on the AI's own judgement plus a list of words and shortcuts. It can miss things. Watch it work, and close banking and password windows first.

## Limits

Main display only. No voice, macOS or Linux yet.

## Build

```
cargo build --release --target x86_64-pc-windows-gnu
```

## Bahasa Indonesia

**DeskMoth adalah alternatif OpenAI Skydive yang ringan dan gratis untuk Windows.** Satu file di bawah 1 MB, tanpa install. Tekan Ctrl+Spasi, lalu ketik `buka downloads`, `cari resep soto`, atau `volume naik`. Tampilan otomatis berbahasa Indonesia kalau Windows kamu berbahasa Indonesia.

---

DeskMoth is an independent project and is not affiliated with OpenAI.
