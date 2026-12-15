<h1 align="center">Pixologic Zbrushcore 2025 - Digital Sculpting and 3D Modeling on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-2563eb?style=flat" alt="Version 2026"></p>
​
<p align="center"><i>Pixologic Zbrushcore 2025 - digital sculpting, DynaMesh, polypaint, SubTool layering</i></p>

<p align="center"><img src="./assets/cover.png" alt="Pixologic Zbrushcore 2025 on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 Quick Setup for Windows</h2>
​
<p align="center">
  <a href="https://fgray20.github.io/pixologic-zbrushcore-2025/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added DynaMesh resolution presets to the Geometry palette so remeshing at 128, 256, or 512 density no longer requires manual slider entry.
* Improved brush stroke interpolation on high density meshes, reducing lag during ZBrushCore sessions above 4 million polygons.
* Fixed a crash when saving a project with more than 60 SubTools to the ZPR format.
* Added OBJ export options for polypaint vertex colors, keeping color data readable in Blender and Substance Painter.
* Removed the legacy 32-bit helper process from the startup chain, trimming cold launch time by roughly two seconds.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2025.3.1 | 2025-11-18 | DynaMesh presets, polypaint OBJ export, SubTool save fix |
| 2025.3.0 | 2025-10-02 | Brush stroke interpolation rework, faster mesh loading |
| 2025.2.4 | 2025-08-21 | ZPR autosave interval setting, tablet pressure curve fixes |
| 2025.2.0 | 2025-06-09 | SubTool folder grouping, new bevel and trim brushes |
| 2025.1.2 | 2025-04-15 | First 2025 build, 64-bit only, refreshed tool palette |

## Core features

* Sculpt with a brush library covering standard, clay, trim, and move strokes.
* Remesh geometry with DynaMesh to rebuild topology at adjustable resolution.
* Paint color directly onto sculpt surfaces with polypaint and vertex color support.
* Organize complex models as stacked SubTools with independent visibility and merging.
* Import and export OBJ, STL, and ZPR project files for use with other art pipelines.
* Use symmetry, masking, and subdivision levels to refine forms at multiple detail scales.
* Run on 64-bit Windows 10 and Windows 11 with mouse or pressure sensitive tablet input.

## Migration from previous versions

The 2025 line is 64-bit only, so the 32-bit installer and its standalone helper service are gone. Projects saved in ZPR format open normally, but tool files using the old 32-bit-only brush plug-in are skipped on load and listed in a warning dialog. Keyboard shortcuts and interface palettes carry over, though the tool palette was reorganized, which moves a few brush entries to new submenus.

Before upgrading, copy your existing ZBrushCore folder from `Documents\ZBrushData2024` to a backup location and note any custom brush paths. Install 2025 over the old version, launch it once, then use Preferences > Restore Settings from Backup to bring across interface colors, hotkeys, and brush presets. Your tool and project files in `Documents\ZBrushCore` are left untouched.

## FAQ

### Do ZPR projects saved in earlier versions open in 2025?
Yes. ZPR projects and ZTL tool files open as expected, and only legacy 32-bit brush plug-ins are skipped with a warning.

### Can I keep the older 32-bit release installed alongside 2025?
Not reliably. Both versions share brush and settings folders, so uninstall the 32-bit build first or back up its data folder before installing.

### Which file formats handle polypaint color when exporting?
OBJ export writes vertex colors when the polypaint export option is enabled. STL exports geometry only and drops color data.

### Where does ZBrushCore 2025 store autosaves and quick saves?
Autosaves land in `Documents\ZBrushCore\QuickSave` by default, and the interval can be changed under Preferences > QuickSave.

## Notes

ZBrushCore is a trademark of Pixologic, a Maxon company. ZBrushCore 2025 is a separate product from full ZBrush, and files, brushes, and plugins are not interchangeable between the two.

<!-- m:a65c1d065b -->

