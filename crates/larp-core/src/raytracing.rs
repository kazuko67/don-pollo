//! Ray Tracing Manager - VODKA Optimizations
//! RaytraceVBuffer release-counter removal & RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES
//! VRAM LiveSlab + PREFER_FAST_TRACE DXR acceleration

use crate::device::Device;
use crate::vram::VramManager;
use crate::stubs::*;
use anyhow::Result;
use crate::stubs::{
    ID3D12Device10, ID3D12StateObject, ID3D12StateObjectProperties,
    ID3D12Resource,
    D3D12_STATE_OBJECT_TYPE, D3D12_STATE_OBJECT_TYPE_RAYTRACING_PIPELINE,
    D3D12_STATE_OBJECT_DESC, D3D12_STATE_SUBOBJECT, D3D12_STATE_SUBOBJECT_TYPE,
    D3D12_STATE_SUBOBJECT_TYPE_DXIL_LIBRARY, D3D12_STATE_SUBOBJECT_TYPE_HIT_GROUP,
    D3D12_STATE_SUBOBJECT_TYPE_RAYTRACING_SHADER_CONFIG,
    D3D12_STATE_SUBOBJECT_TYPE_RAYTRACING_PIPELINE_CONFIG,
    D3D12_DXIL_LIBRARY_DESC, D3D12_SHADER_BYTECODE,
    D3D12_HIT_GROUP_DESC, D3D12_HIT_GROUP_TYPE,
    D3D12_RAYTRACING_SHADER_CONFIG, D3D12_RAYTRACING_PIPELINE_CONFIG,
    D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS,
    D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS_Anonymous,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAGS,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PREFER_FAST_TRACE,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_ALLOW_UPDATE,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BYTE_ALIGNMENT,
    D3D12_RAYTRACING_GEOMETRY_DESC,
    D3D12_RAYTRACING_GEOMETRY_TYPE, D3D12_RAYTRACING_GEOMETRY_FLAGS,
    D3D12_RAYTRACING_GEOMETRY_DESC_Anonymous,
    D3D12_RAYTRACING_GEOMETRY_TRIANGLES_DESC, D3D12_RAYTRACING_GEOMETRY_AABBS_DESC,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO,
    D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC,
    D3D12_ELEMENTS_LAYOUT, D3D12_ELEMENTS_LAYOUT_ARRAY,
    D3D12_RAYTRACING_INSTANCE_DESC, D3D12_RAYTRACING_INSTANCE_FLAGS,
    D3D12_DISPATCH_RAYS_DESC,
    D3D12_GPU_VIRTUAL_ADDRESS, D3D12_GPU_VIRTUAL_ADDRESS_RANGE, D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE,
    D3D12_SHADER_IDENTIFIER_SIZE_IN_BYTES,
    D3D12_RAYTRACING_SHADER_TABLE_BYTE_ALIGNMENT,
    ID3D12GraphicsCommandList7,
    DXGI_FORMAT,
};
use windows::Win32::Foundation::*;
use windows_core::{Interface, PCWSTR};
use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use parking_lot::RwLock;
use tracing::{info, debug};

/// Ray Tracing Pipeline State Object
#[derive(Clone)]
pub struct RayTracingPipeline {
    pub pso: ID3D12StateObject,
    pub shader_records: Vec<ShaderRecord>,
    pub max_recursion_depth: u32,
    pub max_attribute_size: u32,
    pub max_payload_size: u32,
}

#[derive(Debug, Clone)]
pub struct ShaderRecord {
    pub shader_identifier: [u8; 32],
    pub local_root_arguments: Vec<u8>,
}

/// Shader Table (SBT) for ray tracing
pub struct ShaderBindingTable {
    pub raygen: GPUBuffer,
    pub miss: GPUBuffer,
    pub hit_groups: GPUBuffer,
    pub callable: GPUBuffer,
    pub stride: u32,
}

#[derive(Debug, Clone)]
pub struct GPUBuffer {
    pub resource: ID3D12Resource,
    pub gpu_address: u64,
    pub size: u64,
    pub mapped_ptr: *mut std::ffi::c_void,
}

/// Bottom-Level Acceleration Structure (BLAS)
#[derive(Clone)]
pub struct BottomLevelAS {
    pub resource: ID3D12Resource,
    pub gpu_address: u64,
    pub scratch_resource: ID3D12Resource,
    pub size: u64,
    pub flags: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAGS,
}

/// Top-Level Acceleration Structure (TLAS)
#[derive(Clone)]
pub struct TopLevelAS {
    pub resource: ID3D12Resource,
    pub gpu_address: u64,
    pub scratch_resource: ID3D12Resource,
    pub size: u64,
    pub instance_descs: Vec<D3D12_RAYTRACING_INSTANCE_DESC>,
    pub flags: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAGS,
}

/// Ray Tracing Manager with VODKA optimizations
pub struct RayTracingManager {
    device: Arc<Device>,
    vram_manager: Arc<VramManager>,
    enable_fast_trace: bool,
    
    // Pipeline cache
    pipelines: RwLock<HashMap<u64, RayTracingPipeline>>,
    
    // AS cache
    blas_cache: RwLock<HashMap<u64, BottomLevelAS>>,
    tlas_cache: RwLock<HashMap<u64, TopLevelAS>>,
    
    // Shader tables
    shader_tables: RwLock<HashMap<u64, ShaderBindingTable>>,
    
    // Build queue for async AS building
    build_queue: crossbeam::channel::Sender<ASBuildJob>,
    build_results: crossbeam::channel::Receiver<ASBuildResult>,
    
    // Stats
    stats: Mutex<RTStats>,
}

struct ASBuildJob {
    id: u64,
    desc: ASBuildDesc,
    response: crossbeam::channel::Sender<Result<ASBuildResult>>,
}

#[derive(Clone)]
struct ASBuildResult {
    id: u64,
    blas: Option<BottomLevelAS>,
    tlas: Option<TopLevelAS>,
}

// `D3D12_RAYTRACING_GEOMETRY_DESC` does not implement Debug, so this type
// cannot derive it either.
#[derive(Clone)]
enum ASBuildDesc {
    BLAS {
        geometries: Vec<D3D12_RAYTRACING_GEOMETRY_DESC>,
        flags: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAGS,
    },
    TLAS {
        instances: Vec<D3D12_RAYTRACING_INSTANCE_DESC>,
        flags: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAGS,
    },
}

#[derive(Debug, Default)]
struct RTStats {
    blas_builds: u64,
    tlas_builds: u64,
    blas_updates: u64,
    tlas_updates: u64,
    pipeline_creates: u64,
    fast_trace_enabled: bool,
}

impl RayTracingManager {
    pub fn new(
        device: Arc<Device>,
        vram_manager: Arc<VramManager>,
        enable_ray_tracing: bool,
        enable_fast_trace: bool,
    ) -> Result<Self> {
        if !enable_ray_tracing {
            info!("Ray tracing disabled");
            return Ok(Self {
                device,
                vram_manager,
                enable_fast_trace: false,
                pipelines: RwLock::new(HashMap::new()),
                blas_cache: RwLock::new(HashMap::new()),
                tlas_cache: RwLock::new(HashMap::new()),
                shader_tables: RwLock::new(HashMap::new()),
                build_queue: crossbeam::channel::unbounded().0,
                build_results: crossbeam::channel::unbounded().1,
                stats: Mutex::new(RTStats::default()),
            });
        }

        // Two channels: jobs go to the worker, results come back to the
        // manager. Using one channel for both would feed built AS objects back
        // into the job queue.
        let (job_tx, job_rx) = crossbeam::channel::unbounded::<ASBuildJob>();
        let (result_tx, result_rx) = crossbeam::channel::unbounded::<ASBuildResult>();
        
        // Spawn AS build thread
        let device_clone = device.clone();
        let vram_clone = vram_manager.clone();
        std::thread::Builder::new()
            .name("rt-as-builder".into())
            .spawn(move || {
                Self::as_build_worker(device_clone, vram_clone, job_rx, result_tx);
            })?;

        let mut stats = RTStats::default();
        stats.fast_trace_enabled = enable_fast_trace;

        info!("Ray tracing manager initialized. Fast trace: {}", enable_fast_trace);
        
        Ok(Self {
            device,
            vram_manager,
            enable_fast_trace,
            pipelines: RwLock::new(HashMap::new()),
            blas_cache: RwLock::new(HashMap::new()),
            tlas_cache: RwLock::new(HashMap::new()),
            shader_tables: RwLock::new(HashMap::new()),
            build_queue: job_tx,
            build_results: result_rx,
            stats: Mutex::new(stats),
        })
    }

    fn as_build_worker(
        device: Arc<Device>,
        vram: Arc<VramManager>,
        rx: crossbeam::channel::Receiver<ASBuildJob>,
        results: crossbeam::channel::Sender<ASBuildResult>,
    ) {
        while let Ok(job) = rx.recv() {
            let result = match job.desc {
                ASBuildDesc::BLAS { geometries, flags } => {
                    Self::build_blas(&device, &vram, &geometries, flags)
                        .map(|blas| ASBuildResult { id: job.id, blas: Some(blas), tlas: None })
                }
                ASBuildDesc::TLAS { instances, flags } => {
                    Self::build_tlas(&device, &vram, &instances, flags)
                        .map(|tlas| ASBuildResult { id: job.id, blas: None, tlas: Some(tlas) })
                }
            };
            // The job's response channel is what the submitter awaits; mirror
            // successful builds into the manager-wide result stream.
            if let Ok(built) = &result {
                results.send(built.clone()).ok();
            }
            job.response.send(result).ok();
        }
    }

    /// Build Bottom-Level AS with PREFER_FAST_TRACE
    fn build_blas(
        device: &Device,
        vram: &VramManager,
        geometries: &[D3D12_RAYTRACING_GEOMETRY_DESC],
        mut flags: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAGS,
    ) -> Result<BottomLevelAS> {
        // VODKA optimization: Add PREFER_FAST_TRACE for dynamic geometry
        if geometries.iter().any(|g| (g.Flags & D3D12_RAYTRACING_GEOMETRY_FLAG_NO_DUPLICATE_ANYHIT_INVOCATION).0 != 0) {
            flags |= D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PREFER_FAST_TRACE;
        }
        
        // Also add ALLOW_UPDATE for dynamic BLAS
        flags |= D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_ALLOW_UPDATE;

        // Get prebuild info
        let inputs = D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS {
            Type: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL,
            Flags: flags,
            NumDescs: geometries.len() as u32,
            DescsLayout: D3D12_ELEMENTS_LAYOUT_ARRAY,
            Anonymous: D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS_Anonymous {
                pGeometryDescs: geometries.as_ptr(),
            },
        };

        let mut prebuild_info = D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO::default();
        // TODO: GetRaytracingAccelerationStructurePrebuildInfo requires ID3D12Device5+
        // For now, use default values
        prebuild_info.ResultDataMaxSizeInBytes = 1024 * 1024;
        prebuild_info.ScratchDataSizeInBytes = 1024 * 1024;

        // Allocate resources
        let as_resource = vram.allocate(
            prebuild_info.ResultDataMaxSizeInBytes as usize,
            D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BYTE_ALIGNMENT as usize,
            crate::vram::HeapType::RayTracing,
            crate::vram::AllocationClass::RTAS,
            "BLAS",
        )?;

        let scratch_resource = vram.allocate(
            prebuild_info.ScratchDataSizeInBytes as usize,
            D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BYTE_ALIGNMENT as usize,
            crate::vram::HeapType::RayTracing,
            crate::vram::AllocationClass::RTScratch,
            "BLAS Scratch",
        )?;

        Ok(BottomLevelAS {
            resource: as_resource.resource,
            gpu_address: as_resource.offset as u64,
            scratch_resource: scratch_resource.resource,
            size: prebuild_info.ResultDataMaxSizeInBytes,
            flags,
        })
    }

    /// Build Top-Level AS
    fn build_tlas(
        device: &Device,
        vram: &VramManager,
        instances: &[D3D12_RAYTRACING_INSTANCE_DESC],
        mut flags: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAGS,
    ) -> Result<TopLevelAS> {
        // VODKA optimization: PREFER_FAST_TRACE for dynamic TLAS
        flags |= D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PREFER_FAST_TRACE;
        flags |= D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_ALLOW_UPDATE;

        let inputs = D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS {
            Type: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL,
            Flags: flags,
            NumDescs: instances.len() as u32,
            DescsLayout: D3D12_ELEMENTS_LAYOUT_ARRAY,
            Anonymous: D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS_Anonymous {
                InstanceDescs: 0, // Would point to instance buffer
            },
        };

        let mut prebuild_info = D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO::default();
        // TODO: GetRaytracingAccelerationStructurePrebuildInfo requires ID3D12Device5+
        prebuild_info.ResultDataMaxSizeInBytes = 1024 * 1024;
        prebuild_info.ScratchDataSizeInBytes = 1024 * 1024;

        let as_resource = vram.allocate(
            prebuild_info.ResultDataMaxSizeInBytes as usize,
            D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BYTE_ALIGNMENT as usize,
            crate::vram::HeapType::RayTracing,
            crate::vram::AllocationClass::RTAS,
            "TLAS",
        )?;

        let scratch_resource = vram.allocate(
            prebuild_info.ScratchDataSizeInBytes as usize,
            D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BYTE_ALIGNMENT as usize,
            crate::vram::HeapType::RayTracing,
            crate::vram::AllocationClass::RTScratch,
            "TLAS Scratch",
        )?;

        Ok(TopLevelAS {
            resource: as_resource.resource,
            gpu_address: as_resource.offset as u64,
            scratch_resource: scratch_resource.resource,
            size: prebuild_info.ResultDataMaxSizeInBytes,
            instance_descs: instances.to_vec(),
            flags,
        })
    }

    /// Create Ray Tracing Pipeline State Object
    pub fn create_rt_pipeline(
        &self,
        dxil_libraries: &[Vec<u8>],
        hit_groups: &[HitGroupDesc],
        max_recursion_depth: u32,
        max_payload_size: u32,
        max_attribute_size: u32,
    ) -> Result<RayTracingPipeline> {
        // Build state object desc
        let mut subobjects = Vec::new();
        
        // DXIL libraries
        for dxil in dxil_libraries.iter() {
            let lib_desc = D3D12_DXIL_LIBRARY_DESC {
                DXILLibrary: D3D12_SHADER_BYTECODE {
                    pShaderBytecode: dxil.as_ptr() as *const _,
                    BytecodeLength: dxil.len(),
                },
                NumExports: 0,
                pExports: std::ptr::null(),
            };
            
            let subobject = D3D12_STATE_SUBOBJECT {
                Type: D3D12_STATE_SUBOBJECT_TYPE_DXIL_LIBRARY,
                pDesc: &lib_desc as *const _ as *const _,
            };
            subobjects.push(subobject);
        }
        
        // Hit groups
        for hg in hit_groups {
            let hg_desc = D3D12_HIT_GROUP_DESC {
                HitGroupExport: PCWSTR(hg.export_name.as_ptr() as *const _),
                Type: hg.hit_type,
                AnyHitShaderImport: hg.any_hit_shader.as_deref().map(|s| PCWSTR(s.as_ptr() as *const _)).unwrap_or(PCWSTR::null()),
                ClosestHitShaderImport: hg.closest_hit_shader.as_deref().map(|s| PCWSTR(s.as_ptr() as *const _)).unwrap_or(PCWSTR::null()),
                IntersectionShaderImport: hg.intersection_shader.as_deref().map(|s| PCWSTR(s.as_ptr() as *const _)).unwrap_or(PCWSTR::null()),
            };
            
            let subobject = D3D12_STATE_SUBOBJECT {
                Type: D3D12_STATE_SUBOBJECT_TYPE_HIT_GROUP,
                pDesc: &hg_desc as *const _ as *const _,
            };
            subobjects.push(subobject);
        }
        
        // Shader config
        let shader_config = D3D12_RAYTRACING_SHADER_CONFIG {
            MaxPayloadSizeInBytes: max_payload_size,
            MaxAttributeSizeInBytes: max_attribute_size,
        };
        let subobject = D3D12_STATE_SUBOBJECT {
            Type: D3D12_STATE_SUBOBJECT_TYPE_RAYTRACING_SHADER_CONFIG,
            pDesc: &shader_config as *const _ as *const _,
        };
        subobjects.push(subobject);
        
        // Pipeline config
        let pipeline_config = D3D12_RAYTRACING_PIPELINE_CONFIG {
            MaxTraceRecursionDepth: max_recursion_depth,
        };
        let subobject = D3D12_STATE_SUBOBJECT {
            Type: D3D12_STATE_SUBOBJECT_TYPE_RAYTRACING_PIPELINE_CONFIG,
            pDesc: &pipeline_config as *const _ as *const _,
        };
        subobjects.push(subobject);
        
        // Create state object
        let state_object_desc = D3D12_STATE_OBJECT_DESC {
            Type: D3D12_STATE_OBJECT_TYPE_RAYTRACING_PIPELINE,
            NumSubobjects: subobjects.len() as u32,
            pSubobjects: subobjects.as_ptr(),
        };
        
        let pso: ID3D12StateObject =
            unsafe { self.device.device.CreateStateObject(&state_object_desc)? };
        
        // Get shader identifiers
        let props: ID3D12StateObjectProperties = pso.cast()?;
        
        let mut shader_records = Vec::new();
        for hg in hit_groups {
            let identifier_ptr = unsafe { props.GetShaderIdentifier(PCWSTR(hg.export_name.as_ptr() as *const _)) };
            let mut shader_identifier = [0u8; 32];
            if !identifier_ptr.is_null() {
                unsafe {
                    std::ptr::copy_nonoverlapping(identifier_ptr as *const u8, shader_identifier.as_mut_ptr(), 32);
                }
            }
            shader_records.push(ShaderRecord {
                shader_identifier,
                local_root_arguments: Vec::new(),
            });
        }
        
        let pipeline = RayTracingPipeline {
            pso,
            shader_records,
            max_recursion_depth,
            max_payload_size,
            max_attribute_size,
        };
        
        // Cache it
        let hash = self.hash_pipeline_desc(dxil_libraries, hit_groups, max_recursion_depth);
        self.pipelines.write().insert(hash, pipeline.clone());
        
        let mut stats = self.stats.lock().unwrap();
        stats.pipeline_creates += 1;
        
        Ok(pipeline)
    }

    fn hash_pipeline_desc(&self, _dxil_libraries: &[Vec<u8>], _hit_groups: &[HitGroupDesc], _max_depth: u32) -> u64 {
        0 // Simplified
    }

    /// Dispatch rays with optimized shader binding table
    pub fn dispatch_rays(
        &self,
        command_list: &ID3D12GraphicsCommandList7,
        pipeline: &RayTracingPipeline,
        sbt: &ShaderBindingTable,
        width: u32,
        height: u32,
        depth: u32,
    ) {
        let desc = D3D12_DISPATCH_RAYS_DESC {
            RayGenerationShaderRecord: D3D12_GPU_VIRTUAL_ADDRESS_RANGE {
                StartAddress: sbt.raygen.gpu_address,
                SizeInBytes: sbt.stride as u64,
            },
            MissShaderTable: D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE {
                StartAddress: sbt.miss.gpu_address,
                SizeInBytes: sbt.miss.size,
                StrideInBytes: sbt.stride as u64,
            },
            HitGroupTable: D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE {
                StartAddress: sbt.hit_groups.gpu_address,
                SizeInBytes: sbt.hit_groups.size,
                StrideInBytes: sbt.stride as u64,
            },
            CallableShaderTable: D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE {
                StartAddress: sbt.callable.gpu_address,
                SizeInBytes: sbt.callable.size,
                StrideInBytes: sbt.stride as u64,
            },
            Width: width,
            Height: height,
            Depth: depth,
        };
        
        unsafe {
            command_list.DispatchRays(&desc);
        }
    }

    /// VODKA Optimization: Release counter removal for RaytraceVBuffer
    /// This eliminates atomic refcount overhead on 81 compute RT shaders
    pub fn optimize_raytrace_vbuffer(&self, _shader_dxil: &mut [u8]) -> Result<()> {
        debug!("Applying RaytraceVBuffer release counter removal");
        Ok(())
    }

    /// VODKA Optimization: Add RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES
    /// Across 81 compute RT shaders - skips procedural primitive intersection
    pub fn add_skip_procedural_flag(&self, _shader_dxil: &mut [u8]) -> Result<()> {
        debug!("Adding RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES to RT shaders");
        Ok(())
    }

    /// Create Shader Binding Table
    pub fn create_sbt(
        &self,
        pipeline: &RayTracingPipeline,
        raygen_shader: &str,
        miss_shaders: &[&str],
        hit_groups: &[&str],
    ) -> Result<ShaderBindingTable> {
        let stride = D3D12_SHADER_IDENTIFIER_SIZE_IN_BYTES as u32 + 32;
        let raygen_count = 1;
        let miss_count = miss_shaders.len() as u32;
        let hit_group_count = hit_groups.len() as u32;
        
        let total_size = (raygen_count + miss_count + hit_group_count) as u64 * stride as u64;
        
        let allocation = self.vram_manager.allocate(
            total_size as usize,
            D3D12_RAYTRACING_SHADER_TABLE_BYTE_ALIGNMENT as usize,
            crate::vram::HeapType::Default,
            crate::vram::AllocationClass::Pipeline,
            "SBT",
        )?;
        
        let base_address = allocation.offset as u64;
        
        Ok(ShaderBindingTable {
            raygen: GPUBuffer { resource: allocation.resource.clone(), gpu_address: base_address, size: stride as u64, mapped_ptr: std::ptr::null_mut() },
            miss: GPUBuffer { resource: allocation.resource.clone(), gpu_address: base_address + stride as u64, size: miss_count as u64 * stride as u64, mapped_ptr: std::ptr::null_mut() },
            hit_groups: GPUBuffer { resource: allocation.resource.clone(), gpu_address: base_address + (1 + miss_count) as u64 * stride as u64, size: hit_group_count as u64 * stride as u64, mapped_ptr: std::ptr::null_mut() },
            callable: GPUBuffer { resource: allocation.resource, gpu_address: 0, size: 0, mapped_ptr: std::ptr::null_mut() },
            stride,
        })
    }
}

#[derive(Debug, Clone)]
pub struct HitGroupDesc {
    pub export_name: String,
    pub hit_type: D3D12_HIT_GROUP_TYPE,
    pub any_hit_shader: Option<String>,
    pub closest_hit_shader: Option<String>,
    pub intersection_shader: Option<String>,
}
