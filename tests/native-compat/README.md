# Native compatibility fixtures

Immutable DLL fixtures for the native module compatibility matrix. Each binary
is built once from a pinned SDK commit and is never edited in place. Adding a new
SDK version means adding a new directory and a new `fixtures.json` entry.

## Corpus

| id | SDK commit | ABI | Exports | Purpose |
|---|---|---|---|---|
| `v2.0` | `e01a66e` | 2.0 | five baseline `V2` exports | old SDK / baseline compatibility |
| `v2.1` | `86dc5aa` | 2.1 | baseline + `QueryV2Ex` | additive negotiation; baseline fallback |

Both fixtures were built for `i686-pc-windows-msvc`, release profile, from
`examples/minimal-native`:

```powershell
# v2.0 (detached worktree of e01a66e)
git worktree add --detach "$env:TEMP\sdk-v20" e01a66e
cargo build --locked --release -p simoder-native-minimal --target i686-pc-windows-msvc

# v2.1 (SDK main with additive QueryV2Ex)
cargo build --locked --release -p simoder-native-minimal --target i686-pc-windows-msvc
```

The resulting DLLs are stored under `fixtures/v2.0/` and `fixtures/v2.1/`.
`fixtures.json` pins the SHA-256 and byte length; tests must reject a mismatch.

## Rules

- Do not rebuild or overwrite an existing fixture. Add `v2.2`, `v3.0`, etc.
- A fixture must be a real PE32 DLL with the declared exports, not a stub.
- `v2.1` must keep `SimoderModule_QueryV2` as well as `QueryV2Ex` so an old host
  can run it in baseline mode.
- The contract digest stays `00c98e...` while ABI 2.x is additive.
- Host integration tests live in the host repository; the SDK test validates the
  manifest, hashes, sizes and export declarations.
