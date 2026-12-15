# Shader translation

Don Pollo translates Xbox Series shader containers into host shaders with the
`larp-shader` crate (in-repo, GPL-3.0-or-later).

## What a console shader is

An Xbox shader is a standard DXBC container with Xbox additions:

- The `DXIL` part carries LLVM bitcode plus an `XDAT` table indexing extra
  blobs (`xbop` compiler options, zlib-compressed GFX10 machine code...).
- The bitcode may use console-only intrinsics, so the GFX10 code is translated
  in general instead of recompiling the bitcode.

## Pipeline

1. `dxbc::Container::parse` validates the header (magic, total size, parts).
2. `dxil::DxilProgram` reads the DXIL part and the Xbox extras.
3. `gfx10` decodes the GFX10 program, `ir` builds the intermediate form,
   `resource`/`structure`/`bvh` model descriptors and ray tracing.
4. `emit` lowers the IR to host DXIL, including the ABI planner, wave
   handling, mesh shader bounds, ray queries, post-FX and per-hash rules.
5. `emit::translate(container)` returns a `HostShader` with the DXIL blob and
   the root bindings the host must provide.

## CLI

```powershell
# Scan a game folder, translate every embedded shader container
don-pollo.exe prepare-shaders "C:\Games\MyGame"

# Also scan files with unknown extensions (pipeline libraries)
don-pollo.exe prepare-shaders "C:\Games\MyGame" --pipelines
```

Shaders are found at any offset inside a file (pipeline libraries pack many
containers back to back). Translations are written to
`%LOCALAPPDATA%\DonPollo\cache\shaders\<digest>.dxil` with a `manifest.txt`
listing stage, size and origin of each one.

## Tests

- `cargo test -p larp-shader`: translator suites (IR, lowering, allocation
  bounds, fog tiles, scalar SCC, shadow atlas, source completeness).
- `cargo test -p don-pollo`: DXBC container discovery (embedded, back to back,
  truncated, implausible size).

## Credits

The translator descends from the `larp-shader` crate of the VODKA project
(GPL-3.0-or-later), itself part of the LarpCity lineage. See
[`CREDITS.md`](../CREDITS.md).
