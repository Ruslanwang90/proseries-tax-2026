<h1 align="center">Proseries Tax 2026 - Professional Tax Preparation Suite for Windows 10/11</h1>

<p align="center"><i>Proseries Tax 2026 prepares and e-files individual and business returns for tax professionals and power users on Windows. This page documents requirements, configuration paths, settings, shortcuts, CLI flags, and fixes for common issues.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-2b8a3e?style=flat&labelColor=1f2328" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Proseries Tax 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://ruslanwang90.github.io/proseries-tax-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#form-comparison">Form Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Proseries Tax 2026 is a Windows desktop application for preparing, reviewing, and e-filing federal and state returns. The sections below document how it behaves on a local install so administrators can script, audit, and support it.

### What It Does

Imports prior-year returns and trial-balance files, computes deductions, credits, and quarterly estimates, and transmits accepted returns to the IRS through the built-in e-file pipeline. Supports Form 1040, 1065, 1120-S, and 1120 workflows from a single workspace.

### Who It Is For

Tax preparers, accounting firms, and finance staff running multi-client books who need reproducible imports, batch calculations, and auditable filing records. Assumes Windows familiarity and local admin rights for first install.

### What Ships in the Build

The installer packages the main preparer executable, a headless helper for scripted imports and calculations, the prior-year converter, and a diagnostic logging service. Sample returns and state modules install on demand.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 (64-bit) |
| CPU | Quad-core 2.0 GHz | 6-core 3.0 GHz or better |
| RAM | 8 GB | 16 GB |
| Display | 1366x768, 100% scaling | 1920x1080, 125% scaling |
| Storage | 20 GB free SSD | 50 GB free NVMe SSD |
| Prior-year import | 2024 return file, same client ID | 2023 and 2024 returns for two-year comparison |

## Key Features

* **Prior-Year Import** , loads last season's client file and carries forward carryovers, basis, and depreciation schedules without manual re-entry.
* **Batch Calculation** , runs deduction and credit recomputation across a selected client set and reports deltas per return.
* **E-file Pipeline** , validates, signs, and transmits returns to the IRS, then records acknowledgment codes in the client log.
* **Financial Statement Mapping** , maps trial-balance accounts to return lines using saved templates per entity type.
* **Estimated Payment Scheduler** , generates quarterly voucher dates and amounts from computed liability.
* **State Module Manager** , installs and updates state packages independently of the core build.
* **Audit Trail Export** , writes a per-return change log to CSV for reviewer sign-off.
* **Client Vault Lock** , encrypts the client database at rest with a machine-bound key.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\Proseries\Tax2026\cache` | Computed return cache and temp import staging |
| `%APPDATA%\Proseries\Tax2026\config` | User preferences, window layout, recent clients |
| `%APPDATA%\Proseries\Tax2026\keybinds.json` | Custom keyboard shortcut map |
| `%PROGRAMDATA%\Proseries\Tax2026\statemodules` | Installed state modules shared across users |
| `%PROGRAMDATA%\Proseries\Tax2026\logs` | Service and e-file transmission logs |
| `%LOCALAPPDATA%\Proseries\Tax2026\vault` | Encrypted client database and key blob |

| Setting | Default | Notes |
|---------|---------|-------|
| `update.channel` | `stable` | Set to `beta` to receive pre-release state modules |
| `log.level` | `info` | Raise to `debug` only while reproducing an e-file rejection |
| `telemetry.enabled` | `true` | Set `false` to disable usage counters |
| `efile.autoretry` | `3` | Retry count for transient IRS gateway timeouts |
| `import.strictMode` | `true` | Rejects prior-year files with schema drift |
| `vault.lockOnIdle` | `15` | Minutes of inactivity before vault relocks |
| `calc.threads` | `0` | `0` = auto (physical cores minus one) |

## Form Comparison

| Form | Entity | Lines / Schedules | Typical Calc Time | Best For |
|------|--------|-------------------|------------------|----------|
| 1040 | Individual | 12 + schedules A-D | 1.8 s | Sole proprietors, W-2 filers |
| 1065 | Partnership | 22 + K-1 packages | 6.4 s | Multi-partner LLCs |
| 1120-S | S Corporation | 21 + K-1 packages | 7.1 s | Pass-through corps |
| 1120 | C Corporation | 28 + M-1/M-2 | 9.2 s | Entities with retained earnings |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Open client by ID | `Ctrl+O` |
| New return from template | `Ctrl+N` |
| Run calculation on active return | `F9` |
| Validate before e-file | `Ctrl+Shift+V` |
| Open prior-year comparison | `Ctrl+P` |
| Jump to next diagnostic | `F8` |
| Toggle form / worksheet view | `Ctrl+Tab` |
| Export audit trail (CSV) | `Ctrl+Shift+E` |
| Lock client vault now | `Ctrl+Shift+L` |
| Open settings | `Ctrl+,` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--client` | `<id>` | Target a specific client ID for headless operations |
| `--import` | `<path>` | Load a prior-year or trial-balance file |
| `--calc` | `none` | Run calculation only, no UI, exit when done |
| `--efile` | `submit\|validate` | Validate locally or transmit to the IRS |
| `--state` | `<code>` | Restrict processing to one state module |
| `--log-level` | `info\|debug\|warn` | Override log level for this invocation |
| `--export-audit` | `<path>` | Write the change log to CSV |
| `--headless` | `none` | Suppress all window creation |

```bash
proseries-cli.exe --client 48219 --import "C:\Returns\2025\48219.pyr" --calc --efile validate --log-level debug
```

| Exit Code | Meaning |
|-----------|---------|
| `0` | Success |
| `2` | Validation errors present, nothing transmitted |
| `4` | E-file rejected by IRS gateway |
| `8` | Vault locked or key unavailable |
| `16` | Prior-year import failed strict mode |

## Troubleshooting

### E-file hangs at "Transmitting" for more than 10 minutes

The IRS gateway can stall when the local clock drifts or the TLS session is stale.

1. Verify Windows time sync via `w32tm /resync`.
2. Confirm `%PROGRAMDATA%\Proseries\Tax2026\logs\efile.log` shows a connection attempt, not a queued retry.
3. Set `efile.autoretry` to `1` temporarily and resubmit.
4. If still stuck, restart the diagnostic logging service and retry validation first.

### Prior-year import rejects the file with a schema error

`import.strictMode` blocks files from a mismatched preparer version.

1. Open the prior-year file in its native app and re-save, do not just copy it.
2. Confirm the client ID in the filename matches the manifest.
3. Temporarily set `import.strictMode` to `false` to inspect the mapped lines.
4. Re-enable strict mode after review and re-import.

### Client vault prompts for a key after every restart

The key blob is failing to persist to `%LOCALAPPDATA%\Proseries\Tax2026\vault`.

1. Check folder permissions for the current user; the vault must be writable.
2. Confirm no roaming profile policy is redirecting `%LOCALAPPDATA%`.
3. Re-run the installer's repair step to restore the key service registration.
4. Set `vault.lockOnIdle` to `0` only as a temporary diagnostic.

### Calculation takes far longer than the form comparison times

`calc.threads` is set to `1` or a virtualized CPU is throttling.

1. Set `calc.threads` to `0` to auto-detect physical cores.
2. Confirm the host VM has at least 4 physical cores exposed.
3. Exclude the cache folder from real-time antivirus scanning.
4. Re-run on a single client to confirm the improvement before batching.

## FAQ

### Can I run two tax seasons side by side on the same machine?

Yes. The 2025 and 2026 builds install into separate `Tax2025` and `Tax2026` data roots, but share the state module repository. Install state modules for each season separately.

### What happens to unsent e-file returns if I switch computers mid-season?

Returns queued but not transmitted stay in the client vault and are not portable without the vault key. Export the queue to CSV via `--export-audit` before moving machines.

### Does batch calculation lock the client vault?

No. Batch runs read from the vault and write results to the cache folder. The vault locks only on idle timeout or explicit `Ctrl+Shift+L`.

## Notes

Proseries is a trademark of its respective owner. This page documents install and operational behavior for Proseries Tax 2026 on Windows 10/11; feature availability depends on licensed modules and state package versions.