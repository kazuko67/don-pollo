//! Resource Management - Textures, Buffers, Views

use crate::device::Device;
use crate::vram::VramManager;
use crate::stubs::*;
use anyhow::Result;
use d3d12::*;
use windows::Win32::Graphics::Direct3D12::{
    ID3D12Resource, ID3D12Device10,
    D3D12_RESOURCE_STATES, D3D12_RESOURCE_FLAGS,
    D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT,
    D3D12_RESOURCE_DIMENSION_BUFFER, D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
    D3D12_RESOURCE_FLAG_NONE, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
    D3D12_RESOURCE_STATE_COMMON, D3D12_RESOURCE_STATE_GENERIC_READ,
    ID3D12GraphicsCommandList7,
};
use windows::Win32::Graphics::Dxgi::{DXGI_FORMAT, DXGI_FORMAT_UNKNOWN, DXGI_SAMPLE_DESC};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D::*;
use windows_core::Interface;
use std::sync::Arc;
use parking_lot::RwLock;
use std::collections::HashMap;

/// Texture resource with views
pub struct Texture {
    pub resource: ID3D12Resource,
    pub desc: D3D12_RESOURCE_DESC,
    pub srv_handle: Option<D3D12_CPU_DESCRIPTOR_HANDLE>,
    pub uav_handle: Option<D3D12_CPU_DESCRIPTOR_HANDLE>,
    pub rtv_handles: Vec<D3D12_CPU_DESCRIPTOR_HANDLE>,
    pub dsv_handle: Option<D3D12_CPU_DESCRIPTOR_HANDLE>,
    pub current_state: D3D12_RESOURCE_STATES,
}

/// Buffer resource with views
pub struct Buffer {
    pub resource: ID3D12Resource,
    pub desc: D3D12_RESOURCE_DESC,
    pub srv_handle: Option<D3D12_CPU_DESCRIPTOR_HANDLE>,
    pub uav_handle: Option<D3D12_CPU_DESCRIPTOR_HANDLE>,
    pub cbv_handle: Option<D3D12_CPU_DESCRIPTOR_HANDLE>,
    pub current_state: D3D12_RESOURCE_STATES,
}

/// Resource manager
pub struct ResourceManager {
    device: Arc<Device>,
    vram: Arc<VramManager>,
    textures: RwLock<HashMap<u64, Texture>>,
    buffers: RwLock<HashMap<u64, Buffer>>,
    next_id: std::sync::atomic::AtomicU64,
}

impl ResourceManager {
    pub fn new(device: Arc<Device>, vram: Arc<VramManager>) -> Self {
        Self {
            device,
            vram,
            textures: RwLock::new(HashMap::new()),
            buffers: RwLock::new(HashMap::new()),
            next_id: std::sync::atomic::AtomicU64::new(1),
        }
    }

    pub fn create_texture(
        &self,
        desc: D3D12_RESOURCE_DESC,
        initial_state: D3D12_RESOURCE_STATES,
        clear_value: Option<D3D12_CLEAR_VALUE>,
        name: &str,
    ) -> Result<Texture> {
        let allocation = self.vram.allocate(
            desc.Width as usize,
            D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT as usize,
            crate::vram::HeapType::Default,
            crate::vram::AllocationClass::Texture,
            name,
        )?;

        let mut resource: Option<ID3D12Resource> = None;
        unsafe {
            self.device.device.CreatePlacedResource(
                &allocation.heap,
                allocation.offset as u64,
                &desc,
                initial_state,
                clear_value.as_ref(),
                &mut resource,
            )?
        };
        let resource = resource.ok_or_else(|| anyhow::anyhow!("CreatePlacedResource returned None"))?;

        Ok(Texture {
            resource,
            desc,
            srv_handle: None,
            uav_handle: None,
            rtv_handles: Vec::new(),
            dsv_handle: None,
            current_state: initial_state,
        })
    }

    pub fn create_buffer(
        &self,
        size: u64,
        flags: D3D12_RESOURCE_FLAGS,
        initial_state: D3D12_RESOURCE_STATES,
        heap_type: crate::vram::HeapType,
        name: &str,
    ) -> Result<Buffer> {
        let allocation = self.vram.allocate(
            size as usize,
            D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT as usize,
            heap_type,
            crate::vram::AllocationClass::Buffer,
            name,
        )?;

        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Alignment: 0,
            Width: size,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            Format: DXGI_FORMAT_UNKNOWN,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            Flags: flags,
        };

        let mut resource: Option<ID3D12Resource> = None;
        unsafe {
            self.device.device.CreatePlacedResource(
                &allocation.heap,
                allocation.offset as u64,
                &desc,
                initial_state,
                None,
                &mut resource,
            )?
        };
        let resource = resource.ok_or_else(|| anyhow::anyhow!("CreatePlacedResource returned None"))?;

        Ok(Buffer {
            resource,
            desc,
            srv_handle: None,
            uav_handle: None,
            cbv_handle: None,
            current_state: initial_state,
        })
    }
}