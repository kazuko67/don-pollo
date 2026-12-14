//! D3D12 / DXGI type facade.
//!
//! The `windows` crate (0.58) already ships the complete, ABI-correct D3D12
//! and DXGI API surface: COM interfaces (`ID3D12Device10`, `ID3D12Resource`,
//! ...), descriptors (`D3D12_HEAP_DESC`, `D3D12_RESOURCE_DESC`, ...) and the
//! enum-like newtypes plus their constants (`D3D12_HEAP_TYPE_DEFAULT`, ...).
//!
//! Engine modules import this module as their single D3D12/DXGI prelude so
//! there is exactly one definition of every type in the crate. Never declare
//! hand-written look-alike structs or `i32` aliases here: they would not match
//! the COM ABI and would silently corrupt descriptors passed to the driver.

pub use windows::Win32::Graphics::Direct3D12::*;
pub use windows::Win32::Graphics::Dxgi::Common::*;

// `windows` names anonymous union members with a numeric suffix (`_0`).
// The engine sources use the C header spelling (`_Anonymous`); alias them so
// both names refer to the same union type.
/// GPU virtual address (64-bit). `windows` uses raw `u64` in descriptors but
/// does not export the D3D12 alias, so define it here.
pub type D3D12_GPU_VIRTUAL_ADDRESS = u64;

pub type D3D12_RESOURCE_BARRIER_Anonymous = D3D12_RESOURCE_BARRIER_0;
pub type D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS_Anonymous =
    D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS_0;
pub type D3D12_RAYTRACING_GEOMETRY_DESC_Anonymous = D3D12_RAYTRACING_GEOMETRY_DESC_0;
