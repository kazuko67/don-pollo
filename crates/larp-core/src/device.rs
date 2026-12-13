//! D3D12 Device abstraction

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D::*;
use anyhow::Result;
use std::sync::Arc;
use tracing::info;

pub struct Device {
    pub device: ID3D12Device10,
    pub dxgi_factory: IDXGIFactory7,
    pub adapter: IDXGIAdapter4,
    pub feature_level: D3D_FEATURE_LEVEL,
    pub options: DeviceOptions,
}

#[derive(Debug, Clone)]
pub struct DeviceOptions {
    pub enable_debug_layer: bool,
    pub enable_gpu_validation: bool,
    pub shader_model: u32,
    pub wave_lane_count: u32,
    pub resource_binding_tier: u32,
    pub ray_tracing_tier: u32,
}

impl Device {
    pub async fn new(config: &crate::CoreConfig) -> Result<Arc<Self>> {
        let enable_debug = config.enable_ray_tracing && cfg!(debug_assertions);
        
        let dxgi_factory: IDXGIFactory7 = unsafe {
            CreateDXGIFactory2(
                if enable_debug { DXGI_CREATE_FACTORY_DEBUG } else { DXGI_CREATE_FACTORY_FLAGS(0) }
            )?
        };
        
        let adapter = Self::select_adapter(&dxgi_factory)?;
        let feature_level = D3D_FEATURE_LEVEL_12_2;
        
        let mut device: Option<ID3D12Device10> = None;
        unsafe { 
            D3D12CreateDevice(
                &adapter, 
                feature_level, 
                &mut device
            )? 
        };
        let device = device.ok_or_else(|| anyhow::anyhow!("D3D12CreateDevice returned None"))?;
        
        // Use default feature options for now (simplified to compile)
        let options = DeviceOptions {
            enable_debug_layer: cfg!(debug_assertions),
            enable_gpu_validation: false,
            shader_model: 66,
            wave_lane_count: 32,
            resource_binding_tier: 3,
            ray_tracing_tier: 1,
        };
        
        info!("D3D12 Device created");
        
        Ok(Arc::new(Self {
            device,
            dxgi_factory,
            adapter,
            feature_level,
            options,
        }))
    }

    fn select_adapter(factory: &IDXGIFactory7) -> Result<IDXGIAdapter4> {
        let mut best_adapter = None;
        let mut best_score = 0;
        
        for i in 0.. {
            let mut adapter: Option<IDXGIAdapter4> = None;
            let hr = unsafe { 
                factory.EnumAdapterByGpuPreference(
                    i, 
                    DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE, 
                    &mut adapter
                ) 
            };
            if hr.is_err() { break; }
            let adapter = adapter.ok_or_else(|| anyhow::anyhow!("EnumAdapterByGpuPreference returned None"))?;
            
            let desc = unsafe { adapter.GetDesc3()? };
            if desc.Flags & DXGI_ADAPTER_FLAG3_SOFTWARE.0 != 0 {
                continue;
            }
            
            let score = desc.DedicatedVideoMemory;
            if score > best_score {
                best_score = score;
                best_adapter = Some(adapter);
            }
        }
        
        best_adapter.ok_or_else(|| anyhow::anyhow!("No suitable GPU adapter found"))
    }
}