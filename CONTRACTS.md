# Simoder Alpha 0.4 Supported Contracts Matrix

This document and the machine-readable [`contracts-matrix.json`](contracts-matrix.json) define the canonical API/ABI surface for Simoder Alpha 0.4 (`SDK 0.4.0`), pinned to the approved upstream implementations:

- **Simoder** `0.4.0` at `1e89185c3338c9cc0c748e4a7085242506fe890a` (`alpha-v0.4.0`), where every build publishes semantic table v7 and the automation host is unconditional (no `game-automation` Cargo feature).
- **Simoder-Base** `alpha-v0.4.0` at `fe4c1bd4e522c960b9594009e7d5c7eb2c454ef8`, whose `mod.toml` reports version `0.4.0`.

Every entry specifies:
- **Version**: Semantic or schema contract version.
- **Owner**: Authoritative repository (`Simoder` for host-built tables, `Simoder-Base` for Base service-backed tables).
- **Status**: `supported` (implemented and verified) or `unavailable` (reserved in layout/schema, fails closed at runtime).

## 1. Standalone Luau Script VM (`simoder-luau-v1`)

Declarations: [`Luau/simoder.d.luau`](Luau/simoder.d.luau). The standalone Luau VM installs the frozen `simoder` global: `apiVersion`, `modId`, `log`, `time`, `hasCapability`, `props`, `symbols`, `settings`, `events`, `interfaces`, `proxy`, `renderer` and `uiActions`, plus the frozen global `api` object with `api.renderer` and `api.uiActions` (the same tables). It does not install `simoder.engine`, `simoder.hooks`, `simoder.assets` or `simoder.delayedCalls`; engine events/hooks are available through the Base `api` table, and the remaining members are JavaScript/TypeScript only.

| Contract Item | Version | Owner | Status | Declaration |
| --- | --- | --- | --- | --- |
| `simoder.apiVersion` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.modId` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.log` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.time` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.hasCapability` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.get` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.set` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.clear` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.apply` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.inspect` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.instances` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.clearFloat` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.getFloat` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.getInt32` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.getUInt32` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.getBool` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.getString` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.getKey` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.getVector2` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.getVector3` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.getVector4` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.getColorRgb` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.getColorRgba` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.setFloat` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.setInt32` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.setUInt32` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.setBool` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.setString` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.setKey` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.setVector2` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.setVector3` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.setVector4` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.setColorRgb` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.props.setColorRgba` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.symbols` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.symbols.version` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.symbols.resolve` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.symbols.describeTgi` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.symbols.describeProperty` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.symbols.list` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.symbols.buildings` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.symbols.resources` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.symbols.props` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.symbols.deposits` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.symbols.types` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.symbols.schema4` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.settings` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.settings.version` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.settings.get` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.settings.set` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.settings.patch` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.settings.reset` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.events` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.events.register` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.events.subscribe` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.events.unsubscribe` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.events.emit` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.interfaces` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.interfaces.register` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.interfaces.has` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.interfaces.get` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |
| `simoder.proxy` | `1.0.0` | `Simoder` | `supported` | `Luau/simoder.d.luau` |

## 2. Host-built Base Luau API (`api-luau-alpha-v1`)

Declarations: [`Luau/api.d.luau`](Luau/api.d.luau) (load with `Luau/simoder.d.luau`). The host builds this frozen `api` table and passes it to a Base-hosted Luau mod's `onEnable(api)`; standalone Luau and JavaScript/TypeScript VMs receive the same `api.renderer`/`api.uiActions` tables as a global `api` object (and `simoder.renderer`/`simoder.uiActions` aliases), and native modules receive the native equivalents `SdRendererApiV1`/`SdUiActionsApiV1` (`Native/host_ext.h`). `Luau/api.d.luau` owns the single global `api` declaration and `Luau/simoder.d.luau` owns the shared renderer/uiActions types; load both definition files together. Ownership is split: `api.assets`, `api.keybinds`, `api.uiActions`, `api.engine`, `api.hooks`, `api.time`, `api.renderer`, `api.settings`, `api.props` and `api.symbols` are host-built; `api.ui`, `api.interfaces`, `api.windows`, `api.devTools` and `api.i18n` are backed by Simoder-Base services and exposed by the host. The legacy `base` facade is not part of the Alpha 0.4 host surface and is retired from this profile. Base-hosted mod scripts remain Luau-only.

| Contract Item | Version | Owner | Status | Declaration |
| --- | --- | --- | --- | --- |
| `api.assets` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.assets.image` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.assets.toon` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.keybinds` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.keybinds.register` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.uiActions` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.uiActions.version` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.uiActions.set` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.uiActions.get` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.engine` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.engine.version` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.engine.events` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.engine.subscribe` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.engine.unsubscribe` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.engine.registerRegionEnvironment` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.engine.activateRegionEnvironment` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.engine.clearRegionEnvironment` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.engine.getRegionEnvironment` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.version` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.install` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.pre` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.post` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.override` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.PreHook` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.PostHook` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.OverrideFunction` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.remove` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.list` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.inspect` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.targets` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.describe` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.isReady` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.read` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.write` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.ensure` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.getReturn` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.setReturn` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.GetReturn` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.getArg` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.setArg` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.GetArg` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.SetArg` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.block` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.Block` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.next` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.Next` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.getFunction` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.hooks.GetFunction` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.time` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.time.version` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.time.unixSeconds` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.time.monotonicSeconds` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.renderer` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.renderer.version` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.renderer.status` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.renderer.packs` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.renderer.programs` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.renderer.inspect` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.renderer.errors` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.renderer.select` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.renderer.reload` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.renderer.refresh` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.settings` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.settings.version` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.settings.get` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.settings.set` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.settings.patch` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.settings.reset` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.version` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.capabilities` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.get` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.inspect` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.instances` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.set` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.clear` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.apply` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.clearFloat` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.getFloat` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.getInt32` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.getUInt32` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.getBool` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.getString` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.getKey` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.getVector2` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.getVector3` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.getVector4` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.getColorRgb` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.getColorRgba` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.setFloat` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.setInt32` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.setUInt32` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.setBool` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.setString` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.setKey` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.setVector2` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.setVector3` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.setVector4` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.setColorRgb` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.props.setColorRgba` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.symbols` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.symbols.version` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.symbols.resolve` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.symbols.describeTgi` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.symbols.describeProperty` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.symbols.list` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.symbols.buildings` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.symbols.resources` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.symbols.props` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.symbols.deposits` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.symbols.types` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.symbols.schema4` | `0.4.0-alpha` | `Simoder` | `supported` | `Luau/api.d.luau` |
| `api.ui` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.ui.kit` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.ui.register` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.ui.update` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.ui.remove` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.ui.observeViews` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.ui.listConflicts` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.ui.listGameLayouts` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.interfaces` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.interfaces.export` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.interfaces.isAvailable` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.interfaces.isInstalled` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.interfaces.isEnabled` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.interfaces.get` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.interfaces.whenAvailable` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.interfaces.onModRevoked` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.windows` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.windows.session` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.windows.supportsFrame` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.windows.open` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.windows.close` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.windows.invokeDevUi` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.windows.isOpen` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.windows.wasOpenBeforeReload` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.devTools` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.devTools.register` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.devTools.unregister` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.i18n` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.i18n.t` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.i18n.locale` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |
| `api.i18n.onLocaleChanged` | `0.4.0-alpha` | `Simoder-Base` | `supported` | `Luau/api.d.luau` |

## 3. JavaScript / QuickJS ES2020 Script VM (`js-ts-beta-v1`)

Declarations: [`TypeScript/simoder.d.ts`](TypeScript/simoder.d.ts). The shared QuickJS script VM installs the frozen `simoder` global with `assets`, `delayedCalls`, `engine`, `events`, `interfaces`, `proxy`, `hooks`, `symbols`, `props` and `settings`. Base's TSX/JSX UI runtime types live in Simoder-Base (`ui/jsx-runtime.d.ts`), not in this package.

| Contract Item | Version | Owner | Status | Declaration |
| --- | --- | --- | --- | --- |
| `js.simoder.apiVersion` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.modId` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.log` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.time` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hasCapability` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.assets` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.assets.image` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.assets.toon` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.delayedCalls` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.delayedCalls.add` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.delayedCalls.remove` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.engine` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.engine.version` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.engine.events` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.engine.subscribe` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.engine.unsubscribe` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.events` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.events.register` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.events.subscribe` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.events.unsubscribe` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.events.emit` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.interfaces` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.interfaces.register` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.interfaces.has` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.interfaces.get` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.proxy` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.version` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.targets` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.describe` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.isReady` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.pre` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.post` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.override` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.PreHook` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.PostHook` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.OverrideFunction` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.remove` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.list` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.inspect` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.getReturn` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.setReturn` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.GetReturn` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.getArg` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.setArg` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.GetArg` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.SetArg` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.block` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.Block` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.next` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.Next` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.getFunction` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.hooks.GetFunction` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.symbols` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.symbols.version` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.symbols.resolve` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.symbols.describeTgi` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.symbols.describeProperty` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.symbols.list` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.symbols.buildings` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.symbols.resources` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.symbols.props` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.symbols.deposits` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.symbols.types` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.symbols.schema4` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.get` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.set` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.clear` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.apply` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.inspect` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.instances` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.clearFloat` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.getFloat` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.getInt32` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.getUInt32` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.getBool` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.getString` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.getKey` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.getVector2` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.getVector3` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.getVector4` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.getColorRgb` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.getColorRgba` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.setFloat` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.setInt32` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.setUInt32` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.setBool` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.setString` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.setKey` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.setVector2` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.setVector3` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.setVector4` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.setColorRgb` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.props.setColorRgba` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.settings` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.settings.version` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.settings.get` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.settings.set` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.settings.patch` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |
| `js.simoder.settings.reset` | `1.0.0` | `Simoder` | `supported` | `TypeScript/simoder.d.ts` |

## 4. Native Module Host ABI (`native-abi-v2`)

Declarations: [`Native/native.h`](Native/native.h), [`Native/native_ex.h`](Native/native_ex.h), [`Native/host_ext.h`](Native/host_ext.h), [`Native/hooks.h`](Native/hooks.h), [`Native/diagnostic_seams.h`](Native/diagnostic_seams.h) and [`Native/semantic_host.h`](Native/semantic_host.h).

| Contract Item | Version | Owner | Status | Declaration |
| --- | --- | --- | --- | --- |
| `SimoderModule_QueryV2` | `2.0.0` | `Simoder` | `supported` | `Native/native.h` |
| `SimoderModule_PrepareV2` | `2.0.0` | `Simoder` | `supported` | `Native/native.h` |
| `SimoderModule_AdmitV2` | `2.0.0` | `Simoder` | `supported` | `Native/native.h` |
| `SimoderModule_QuiesceV2` | `2.0.0` | `Simoder` | `supported` | `Native/native.h` |
| `SimoderModule_DrainV2` | `2.0.0` | `Simoder` | `supported` | `Native/native.h` |
| `SimoderModule_QueryV2Ex` | `2.1.0` | `Simoder` | `supported` | `Native/native_ex.h` |
| `SimoderModule_SetHostExtV2` | `2.0.0` | `Simoder` | `supported` | `Native/host_ext.h` |
| `SimoderModule_SetObservationApiV2` | `2.0.0` | `Simoder` | `supported` | `Native/host_ext.h` |
| `SimoderModule_SetSettingsApiV2` | `2.0.0` | `Simoder` | `supported` | `Native/host_ext.h` |
| `SimoderModule_SetToolApiV2` | `2.0.0` | `Simoder` | `supported` | `Native/host_ext.h` |
| `SimoderModule_SetRendererApiV1` | `2.0.0` | `Simoder` | `supported` | `Native/host_ext.h` |
| `SimoderModule_SetUiActionsApiV1` | `2.0.0` | `Simoder` | `supported` | `Native/host_ext.h` |
| `SdRendererApiV1.request` | `2.0.0` | `Simoder` | `supported` | `Native/host_ext.h` |
| `SdUiActionsApiV1.set` | `2.0.0` | `Simoder` | `supported` | `Native/host_ext.h` |
| `SdUiActionsApiV1.get` | `2.0.0` | `Simoder` | `supported` | `Native/host_ext.h` |
| `SdSettingsApiV2.get_settings` | `2.0.0` | `Simoder` | `supported` | `Native/host_ext.h` |
| `SdSettingsApiV2.set_settings` | `2.0.0` | `Simoder` | `supported` | `Native/host_ext.h` |
| `SdSettingsApiV2.patch_settings` | `2.0.0` | `Simoder` | `supported` | `Native/host_ext.h` |
| `SdSettingsApiV2.reset_settings` | `2.0.0` | `Simoder` | `supported` | `Native/host_ext.h` |
| `SimoderModule_SetHostHooksV1` | `2.0.0` | `Simoder` | `supported` | `Native/hooks.h` |
| `SimoderModule_SetDiagnosticSeamsV1` | `2.0.0` | `Simoder` | `supported` | `Native/diagnostic_seams.h` |
| `SdDiagnosticSeamsV1` | `2.0.0` | `Simoder` | `supported` | `Native/diagnostic_seams.h` |
| `SdDiagnosticSeamsV1.set_layer_overrides` | `2.0.0` | `Simoder` | `supported` | `Native/diagnostic_seams.h` |
| `SdDiagnosticSeamsV1.clear_layer_overrides` | `2.0.0` | `Simoder` | `supported` | `Native/diagnostic_seams.h` |
| `SdDiagnosticSeamsV1.layer_overrides` | `2.0.0` | `Simoder` | `supported` | `Native/diagnostic_seams.h` |
| `SdDiagnosticSeamsV1.install_render_capture` | `2.0.0` | `Simoder` | `supported` | `Native/diagnostic_seams.h` |
| `SdDiagnosticSeamsV1.uninstall_render_capture` | `2.0.0` | `Simoder` | `supported` | `Native/diagnostic_seams.h` |
| `SdDiagnosticSeamsV1.render_capture` | `2.0.0` | `Simoder` | `supported` | `Native/diagnostic_seams.h` |
| `SdRenderCaptureSinkV1` | `2.0.0` | `Simoder` | `supported` | `Native/diagnostic_seams.h` |
| `SdRenderCaptureControlV1` | `2.0.0` | `Simoder` | `supported` | `Native/diagnostic_seams.h` |
| `SdRenderCaptureControlV1.read_surface` | `2.0.0` | `Simoder` | `supported` | `Native/diagnostic_seams.h` |
| `SdRenderCaptureControlV1.read_texture` | `2.0.0` | `Simoder` | `supported` | `Native/diagnostic_seams.h` |
| `SdRenderCaptureControlV1.release_surface` | `2.0.0` | `Simoder` | `supported` | `Native/diagnostic_seams.h` |
| `SdRenderCaptureControlV1.release_texture` | `2.0.0` | `Simoder` | `supported` | `Native/diagnostic_seams.h` |
| `SdSemanticHostApiV2` | `2.0.0` | `Simoder` | `supported` | `Native/semantic_host.h` |
| `SdSemanticHostApiV2.eval_ui_js` | `2.0.0` | `Simoder` | `supported` | `Native/semantic_host.h` |
| `SdSemanticHostApiV2.log_message` | `2.0.0` | `Simoder` | `supported` | `Native/semantic_host.h` |
| `SdSemanticHostApiV2.list_mod_tools` | `2.0.0` | `Simoder` | `supported` | `Native/semantic_host.h` |
| `SdSemanticHostApiV2.invoke_mod_tool` | `2.0.0` | `Simoder` | `supported` | `Native/semantic_host.h` |
| `SdSemanticHostApiV2.set_mod_enabled` | `2.0.0` | `Simoder` | `supported` | `Native/semantic_host.h` |
| `SdSemanticHostApiV2.runtime_snapshot` | `2.0.0` | `Simoder` | `supported` | `Native/semantic_host.h` |
| `SdSemanticHostApiV2.install_debug_tool_overlay` | `2.0.0` | `Simoder` | `supported` | `Native/semantic_host.h` |
| `SdSemanticHostApiV2.game_operation` | `2.0.0` | `Simoder` | `supported` | `Native/semantic_host.h` |
| `SdSemanticHostApiV2.scoped_game_operation` | `2.0.0` | `Simoder` | `supported` | `Native/semantic_host.h` |
| `SdGameOperationPermit` | `2.0.0` | `Simoder` | `supported` | `Native/semantic_host.h` |
| `SdHostApiV2.lifecycle` | `2.0.0` | `Simoder` | `supported` | `Native/native.h` |
| `SdHostApiV2.semantic` | `2.0.0` | `Simoder` | `supported` | `Native/native.h` |
| `SdHostApiV2.dispatch` | `2.0.0` | `Simoder` | `unavailable` | `Native/native.h` |
| `SdHostApiV2.credentials` | `2.0.0` | `Simoder` | `unavailable` | `Native/native.h` |

### Current host projection

The statuses above describe the current host projection, not the declaration's reserved layout. In `crates/simoder-d3d9/src/win32_native.rs` (`prepare_v2`) the host passes a non-NULL `lifecycle_api_ptr` (`SdLifecycleApi`: `snapshot`, `subscribe_current`, `unsubscribe`; see `native_host_ext.rs`) and a non-NULL `semantic_api_ptr` (`win32_semantic_abi.rs`; `SdSemanticHostApiV2` declared in `Native/semantic_host.h`, schema version 7 in every build; the automation host is always compiled, not a Cargo feature). The frozen baseline `Native/native.h` types the slot as `const SdSemanticApi *`; that reserved U2a candidate layout is not published by the current host. `dispatch_api_ptr` and `credential_api_ptr` are NULL. Runtime opt-in is the security boundary: game operations require a strict automation scope plus owner/client grant and consent; diagnostic capability lives in inert runtime-armed seams and the separate diagnostic mod, with no probe Cargo features.

The optional extension exports are resolved and delivered before `PrepareV2` in the order `SimoderModule_SetHostExtV2` → `SimoderModule_SetHostHooksV1` → `SimoderModule_SetDiagnosticSeamsV1` → `SimoderModule_SetObservationApiV2` → `SimoderModule_SetSettingsApiV2` → `SimoderModule_SetToolApiV2` → `SimoderModule_SetRendererApiV1` → `SimoderModule_SetUiActionsApiV1`: `SdHostExtV2` version 1 (attributed `log_message`, owner-scoped host-managed `query_mod_path`, shared vehicle-tick chain; `native_host_ext.rs`), `SdHostHooksV1` version 1 (owner-scoped native seam hooks and frame accessors; `hooks_native.rs`), `SdDiagnosticSeamsV1` version 1 (inert runtime-armed layer-scaling override mask and render-capture sink/readback control: `SdRenderCaptureSinkV1` with seven required surface callbacks plus the optional draw-capture pair and `332` x86 / `480` x64 layout handshake, and `SdRenderCaptureControlV1`; policy, selection, scheduling, encoding and output live in `Simoder-DevTools-Diagnostics`; `diagnostic_seams.rs`), `SdObservationApiV2` version 1 (owner-checked read-only observations; `native_observation.rs`), `SdSettingsApiV2` version 1 (strictly own-mod persisted settings: `get_settings`, `set_settings`, `patch_settings`, `reset_settings`; `native_settings.rs`) and `SdToolApiV2` version 1 (owner/generation-scoped native MCP tool registration with an in-flight drain guard; `native_mod_tools.rs`), `SdRendererApiV1` version 1 (owner-bound bounded-JSON renderer control shared with script `api.renderer`, gated by the manifest `renderer.shader` capability; `native_renderer.rs`) and `SdUiActionsApiV1` version 1 (generation-scoped generic UI action set/get; host never interprets action ids; `native_ui_actions.rs`). Each setter is optional independently; a non-`SD_OK` result from any delivered setter fails preparation and deactivates the owner.

`SdSettingsApiV2` takes no `modId` argument: every callback resolves `(mod_id, data_root)` only from the registered active owner, so a module can read or mutate only its own settings document. `get_settings` writes a UTF-8 JSON object with `SD_BUFFER_SMALL`/required length on a short buffer; `set_settings` replaces the document; `patch_settings` applies a merge patch where JSON `null` removes a key; `reset_settings` removes the document. Documents are bounded to 64 KiB; a deactivated or drained owner returns `SD_STALE` without touching persisted state.

`query_mod_path` validates the active owner and the path kind only; it does not verify that the returned path exists or canonicalize it (`config` is `<data_root>/config`, which the host does not create; `mod dir` is the DLL's parent directory, not necessarily the package root).

`SimoderModule_QueryV2Ex` is probed after the required `QueryV2` and its ABI 2.1 descriptor validated (`abi_major = 2`, `abi_minor <= 1`, `min_host_minor <= 1`, `feature_bits = 0`); it negotiates no ABI 2.1 feature, so it is supported for negotiation only (see `Native/compatibility.md`). The host does not probe `QueryV3`.

Native admission requires the mandatory `simoder.base` module: the host passes readiness (`base_ready` + `SdLifecycleState::Ready`) only after Base validation, and `AdmitV2` returns `SD_NOT_READY` when `base_ready` is false or the host lifecycle is not `Ready` (including `Starting` before Base validation and `Stopped` after a successful shutdown). With a valid Base, admission can still fail on registration/trust/SHA (`Denied`/`Invalid`), budgets (`RestartRequired`), a non-drained generation for the same `mod_id` (`Conflict`), descriptor/`QueryV2`/`PrepareV2` failures, or the module's own `AdmitV2` result.

The native exports resolved by this host revision are the five required lifecycle calls (`QueryV2`, `PrepareV2`, `AdmitV2`, `QuiesceV2`, `DrainV2`) plus the optional `QueryV2Ex`, `SetHostExtV2`, `SetHostHooksV1`, `SetDiagnosticSeamsV1`, `SetObservationApiV2`, `SetSettingsApiV2`, `SetToolApiV2`, `SetRendererApiV1` and `SetUiActionsApiV1` extensions; `QueryV3` is not probed. ABI v2 module entry points run while the host runtime holds its `native_host` mutex (the loader/manager locks are not held); a callback must not call back into host admission/revocation/shutdown.

The cleanup path is retry-aware: a failed admission whose `QuiesceV2`/`DrainV2` returns `SD_BUSY` is queued and retried before the next admission and at shutdown (leaving the failed generation `Stopping` and a re-prepare of the same `mod_id` `Conflict` until it drains); `revokeNative` returns an error on `SD_BUSY`/other drain results and keeps the owner for a user retry rather than recording `denied`; shutdown retries queued cleanup and re-queues `SD_BUSY` owners, setting host `Stopped` only when an owner's drain returns `SD_OK` (zero admitted owners never mark `Stopped` through that path).

**`SdHostApiV2.lifecycle` conformance (C08).** The matrix status `supported` covers the full published table and the `Native/abi_v1.h` C08 lifecycle contract (admission, in-flight tracking, self/callback `SD_BUSY`, outside-thread drain, owner-deactivation cleanup). The separate `Native/conformance.md` C08/BASE007 row also names ordered-transition sequencing and an overflow mailbox; those items remain open design work and are not implemented or tested by this host revision. `snapshot` reports the global host epoch/sequence/revision counters, lifecycle state and readiness flags. `subscribe_current` registers a per-owner subscription (max 64; the 65th returns `SD_RESOURCE_LIMIT`), publishes the handle before delivering the current state synchronously, and returns `SD_STALE` (clearing the out handle) if a concurrent unsubscribe or owner deactivation closed admission before the initial snapshot could run. `unsubscribe` issued from inside a lifecycle callback on the calling thread (self-unsubscribe included) returns `SD_BUSY` without closing admission; an `unsubscribe` from another thread closes admission and waits for in-flight callbacks before returning `SD_OK`, so no callback for that subscription runs afterwards. Owner deactivation closes admission, drains in-flight callbacks and removes that owner's subscriptions; removed or stale handles return `SD_STALE`.

## Contract synchronization and verification

Declaration sources of truth:

- **Native ABI** — `Native/native.h` and `Native/identity.json` are generated by `Native/generate.py` from the inputs in `identity.json`; `Native/host_ext.h`, `Native/hooks.h`, `Native/diagnostic_seams.h` and `Native/semantic_host.h` are hand-maintained additive declarations and are not part of the frozen baseline digest (they are pinned by `sdk-manifest.json`). Adding `SdSettingsApiV2`, `SdRendererApiV1`, `SdUiActionsApiV1`, `SdDiagnosticSeamsV1` or `SdSemanticHostApiV2` does not change `SD_CONTRACT_SHA256_HEX` or the ABI 2.0/2.1 fixtures.
- **Standalone script APIs** — `Luau/simoder.d.luau` and `TypeScript/simoder.d.ts` mirror the host builders in Simoder (`crates/simoder-scripting/src/vm/` and `crates/simoder-d3d9/src/base_bridge/`). The canonical-symbol declaration blocks (dictionary v2) are generated by `simoder_formats::symbol_dictionary::render_luau_declarations` / `render_typescript_declarations`; regenerate those blocks from the pinned Simoder revision and keep the surrounding declarations aligned with the host builders.
- **Base-hosted `api`** — `Luau/api.d.luau` mirrors `BaseRuntimeHost::build_mod_api_table` in Simoder (`crates/simoder-d3d9/src/base_bridge/mod.rs`) plus the Simoder-Base services it binds (`ui-manager`, `window-manager`, `mod-interfaces`, `dev-tools`, `i18n`).
- **Manifest** — `sdk-manifest.json` pins the SHA-256 of every declared contract artifact and the SDK/upstream provenance. After any content change, recompute the `files` hashes and run the verifier.

The offline verifier (`crates/simoder-sdk-verifier`) checks:

1. every `sdk-manifest.json` file hash and `Native/identity.json` input/digest;
2. the matrix schema, SDK version `0.4.0`, pinned repository slugs, pin revisions and every declaration path;
3. Base `mod.toml` version against the matrix pin when `SIMODER_BASE_ROOT` points at a checkout;
4. when `SIMODER_ROOT` points at a checkout: the host-built `api` top-level members and host-builder method sets, standalone Luau/JS `simoder` members and JS `simoder.hooks` members against the declarations, the production semantic table v7 projection (with no `game-automation` Cargo feature) and `SdSemanticHostApiV2` field parity against `Native/semantic_host.h`, and the symbol dictionary version (v2);
5. negative tests for missing 0.4 members in the parsed declaration sets.

When an optional environment variable is unset or empty, the corresponding test prints an explicit `SKIP:` reason and returns; a set but invalid path fails. These checks read source and declarations; they do not execute the host API builder or Base services, and no game qualification is implied. See `Luau/BASE_API.md` for the runtime contract.
