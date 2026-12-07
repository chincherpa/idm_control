# IDM Control (desktop)

Windows desktop app for an IDM Terra ML 6 Complete heat pump with an IDM Navigator 1.7, connected over Modbus TCP. Tauri v2 + Rust backend, React/TypeScript frontend, SQLite history.

## Develop

```bash
pnpm install
pnpm tauri dev          # app with HMR
pnpm vitest run         # frontend tests
pnpm exec tsc --noEmit

cd src-tauri
cargo test              # Rust tests; regenerates src/ipc/bindings/*.ts
cargo clippy --all-targets -- -D warnings
```

## Release

```bash
pnpm tauri build        # NSIS installer → src-tauri/target/release/bundle/nsis/
```

## Runtime files

| What | Where |
|---|---|
| Database | `%APPDATA%\de.idm-control.app\idm.sqlite3` |
| Config | `%APPDATA%\de.idm-control.app\config.json` |
| Log | `%LOCALAPPDATA%\de.idm-control.app\logs\` |

## Further reading

- Code architecture: [../wiki/README.md](../wiki/README.md)
- Device caveats and commands against the real device: [../CLAUDE.md](../CLAUDE.md)
