<h1 align="center">Realflow 10 - GPU Fluid Simulation Software on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-ffa500?style=flat&labelColor=24292e" alt="Release v1.0"></p>

<p align="center"><i>Realflow 10 - fluid simulation software, GPU solver, foam particle controls, VFX simulation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Realflow 10 on Windows, reference page banner" width="100%"></p>

<h2 align="center">📀 Windows 10/11 Download</h2>

<p align="center">
  <a href="https://client-sdk30.github.io/realflow-10/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release
​
* Added GPU solver dispatch for Hybrido domains, cutting bake times on supported graphics cards.
* Fixed crashing when loading a mesh cache in the Alembic (.abc) export dialog with more than four sequences queued.
* Improved foam, spray and mist particle allocation so emitters no longer exhaust memory on long simulations.
* Removed the legacy 32-bit Daemons panel from the Simulation menu.
* Updated the bundled Python 2.7 runtime to the latest security patch for the scripting console.
​
## Recent releases

| Version | Date | Highlights |
|---|---|---|
| 10.5.3 | 2026-02-18 | GPU solve speedups, Alembic export crash fix, foam memory tuning |
| 10.5.2 | 2026-01-09 | Mist emitter controls, Python patch, Daemons panel deprecation |
| 10.5.1 | 2025-11-21 | Mesh cache stability, splash and foam preview refresh |
| 10.5.0 | 2025-10-07 | Hybrido GPU dispatch, new particle channels, UI cleanup |
| 10.4.6 | 2025-08-26 | Scene save fix, cache path handling, render daemon fixes |

## Core features

* Hybrido grid solver for large-scale liquid volumes in simulation domains.
* GPU-accelerated solving for supported particle and grid steps.
* Foam, spray and mist particle controls driven by emitter and daemon panels.
* Alembic (.abc) and OpenVDB export for scene and cache interchange.
* RealWave and object collision handling for rigid and soft interactions.
* Python scripting console for scene automation and batch simulation runs.
* RealFlow mesh cache pipeline for importing solved liquids into external renderers.
* Node-based Daemons and Emitters graph for scene organization.

## Migration from previous versions
​
Realflow 10 stores scenes in the new .flw10 format, so scenes saved in the prior major version must be resaved after opening. The 32-bit Daemons panel has been removed and its settings now live in the Simulation menu, and Python scripts that call the old 32-bit API will raise errors until updated. GPU solver settings default to off and must be enabled per domain.

Before upgrading on Windows, copy your project folders and the %APPDATA%\NextLimit\RealFlow folder to a backup location. Install Realflow 10, reopen each prior .flw scene to trigger the resave, then re-import custom scripts through the Scripting menu. Use the Settings export and import commands if you want to carry emitter presets across machines.

## FAQ

### Can I run Realflow 10 simulations on more than one GPU at once?
Yes. Enable the domain's GPU solver and select the devices in the solver settings; the solver distributes work across the selected cards.

### How do I get foam particles from an existing cache without re-baking?
Open the simulation's foam daemon, disable the re-bake flag, and point it at the cached Hybrido frame sequence so foam is rebuilt from the stored data.

### Which renderers accept Realflow 10 mesh caches directly?
Realflow 10 exports Alembic (.abc) and OpenVDB, so any renderer that reads those formats can load solved meshes; renderer plugins handle the rest.

### Can I automate a batch of simulations with a script?
Yes. The Python scripting console can open scenes, set emitter parameters, and trigger simulation runs from the command line with the scripting interpreter.

## Notes

Realflow is a product of Next Limit Technologies. Realflow, Hybrido, RealWave and the Next Limit name are trademarks of their respective owner. Windows 10 and Windows 11 are trademarks of Microsoft Corporation.

<!-- m:82f11c3a73 -->
