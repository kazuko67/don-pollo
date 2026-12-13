//! VRAM Manager - LiveSlab Allocator (VODKA)
//! Size-segregated heaps, PREFER_FAST_TRACE, lock-free hot paths

use crate::device::Device;
use crate::stubs::*;
use anyhow::Result;
use d3d12::*;

// Only import types that actually exist in windows 0.58
use windows::Win32::Graphics::Direct3D12::{
    ID3D12Device10, ID3D12Heap, ID3D12Resource, ID3D12CommandQueue,
    ID3D12CommandAllocator, ID3D12GraphicsCommandList7, ID3D12CommandList,
    ID3D12DescriptorHeap, ID3D12Fence, ID3D12QueryHeap,
    ID3D12StateObject, ID3D12StateObjectProperties,
    D3D12_HEAP_TYPE, D3D12_HEAP_FLAGS, D3D12_CPU_PAGE_PROPERTY,
    D3D12_MEMORY_POOL, D3D12_RESOURCE_DIMENSION, D3D12_TEXTURE_LAYOUT,
    D3D12_RESOURCE_FLAGS, D3D12_RESOURCE_STATES,
    D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT,
    D3D12_HEAP_FLAG_ALLOW_ALL_BUFFERS_AND_TEXTURES,
    D3D12_HEAP_FLAG_ALLOW_ONLY_RTAS, D3D12_HEAP_FLAG_ALLOW_DISPLAY,
    D3D12_HEAP_FLAG_ALLOW_ONLY_NON_RT_DS_TEXTURES,
    D3D12_COMMAND_LIST_TYPE, D3D12_COMMAND_QUEUE_PRIORITY_NORMAL,
    D3D12_COMMAND_QUEUE_FLAGS, D3D12_COMMAND_QUEUE_DESC,
    D3D12_COMMAND_ALLOCATOR_DESC,
    D3D12_FENCE_FLAG_NONE, D3D12_FENCE_FLAG_SHARED,
    D3D12_DESCRIPTOR_HEAP_TYPE, D3D12_DESCRIPTOR_HEAP_FLAGS,
    D3D12_DESCRIPTOR_HEAP_DESC,
    D3D12_QUERY_HEAP_TYPE, D3D12_QUERY_HEAP_DESC,
    D3D12_SHADER_BYTECODE, D3D12_EXPORT_DESC, D3D12_EXPORT_FLAGS,
    D3D12_HIT_GROUP_TYPE, D3D12_HIT_GROUP_DESC,
    D3D12_RAYTRACING_SHADER_CONFIG, D3D12_RAYTRACING_PIPELINE_CONFIG,
    D3D12_STATE_OBJECT_TYPE, D3D12_STATE_OBJECT_DESC, D3D12_STATE_SUBOBJECT, D3D12_STATE_SUBOBJECT_TYPE,
    D3D12_DXIL_LIBRARY_DESC,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAGS,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BYTE_ALIGNMENT,
    D3D12_RAYTRACING_INSTANCE_FLAGS,
    D3D12_ELEMENTS_LAYOUT,
    D3D12_GPU_VIRTUAL_ADDRESS, D3D12_GPU_VIRTUAL_ADDRESS_AND_STRIDE,
    D3D12_GPU_VIRTUAL_ADDRESS_RANGE, D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE,
    D3D12_DISPATCH_RAYS_DESC,
    D3D12_RESOURCE_BARRIER_TYPE, D3D12_RESOURCE_BARRIER_FLAGS,
    D3D12_RESOURCE_BARRIER, D3D12_RESOURCE_BARRIER_Anonymous,
    D3D12_RESOURCE_TRANSITION_BARRIER, D3D12_RESOURCE_UAV_BARRIER, D3D12_RESOURCE_ALIASING_BARRIER,
    D3D12_SHADER_IDENTIFIER_SIZE_IN_BYTES,
    D3D12_RAYTRACING_SHADER_TABLE_BYTE_ALIGNMENT,
    ID3D12GraphicsCommandList7,
};
use windows::Win32::Graphics::Dxgi::{DXGI_FORMAT, DXGI_FORMAT_UNKNOWN, DXGI_SAMPLE_DESC};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject, WAIT_OBJECT_0, INFINITE};
use windows_core::Interface;
use std::sync::{Arc, atomic::{AtomicU64, AtomicUsize, Ordering}};
use std::collections::HashMap;
use parking_lot::{Mutex, RwLock};
use tracing::{info, debug, warn};

/// VRAM Budget presets per console
const VRAM_BUDGETS: [(crate::SeriesPreset, usize, usize); 2] = [
    (crate::SeriesPreset::SeriesS, 6_000, 8_192),   // (target, max)
    (crate::SeriesPreset::SeriesX, 10_000, 16_384),
];

/// Heap type categories
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HeapType {
    Default,        // DEFAULT heap (textures, buffers, RTAS)
    Upload,         // UPLOAD heap (CPU->GPU)
    Readback,       // READBACK heap (GPU->CPU)
    RayTracing,     // DEFAULT with RTAS flags
    Sampler,        // SAMPLER heap
}

/// Allocation classification for tracking
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AllocationClass {
    Texture,
    Buffer,
    RTAS,           // Ray Tracing Acceleration Structure
    RTScratch,      // RT Scratch Buffer
    Pipeline,       // Pipeline State Objects
    Descriptor,     // Descriptor Heaps
    Transient,      // Per-frame transient allocations
    SBT,            // Shader Binding Table
}

/// LiveSlab - VODKA's slab allocator for VRAM
struct LiveSlab {
    heap: ID3D12Heap,
    resource: ID3D12Resource,  // Placed resource
    size: usize,
    used: AtomicUsize,
    allocations: Mutex<Vec<SlabAllocation>>,
    heap_type: HeapType,
    // For lock-free allocation tracking
    free_list: Mutex<Vec<(usize, usize)>>, // (offset, size)
}

struct SlabAllocation {
    offset: usize,
    size: usize,
    alignment: usize,
    class: AllocationClass,
    name: String,
    frame_freed: u64, // For delayed reuse
}

/// Size-segregated heap sizes (VODKA)
const SIZE_CLASSES: [usize; 8] = [
    64 * 1024,       // 64 KB
    256 * 1024,      // 256 KB
    1024 * 1024,     // 1 MB
    4 * 1024 * 1024, // 4 MB
    16 * 1024 * 1024, // 16 MB
    64 * 1024 * 1024, // 64 MB
    256 * 1024 * 1024, // 256 MB
    1024 * 1024 * 1024, // 1 GB (for large textures)
];

/// VRAM Manager with LiveSlab allocator
pub struct VramManager {
    device: Arc<Device>,
    budget_mb: usize,
    max_mb: usize,
    preset: crate::SeriesPreset,
    
    // LiveSlabs per heap type and size class
    slabs: RwLock<HashMap<(HeapType, usize), Vec<Arc<LiveSlab>>>>,
    
    // Direct large allocations (>256MB)
    large_allocs: RwLock<HashMap<u64, LargeAllocation>>,
    
    // Placement allocator for placed resources (VODKA placed-view)
    placed_heaps: RwLock<Vec<PlacedHeap>>,
    
    // Stream budget tracking (for streaming textures)
    stream_budget_mb: AtomicUsize,
    stream_used_mb: AtomicUsize,
    
    // Stats
    stats: Mutex<VramStats>,
    
    // Allocation ID generator
    next_id: AtomicU64,
    
    // Frame counter for delayed free
    current_frame: AtomicU64,
}

struct LargeAllocation {
    heap: ID3D12Heap,
    resource: ID3D12Resource,
    size: usize,
    class: AllocationClass,
    name: String,
}

struct PlacedHeap {
    heap: ID3D12Heap,
    size: usize,
    used: AtomicUsize,
    // For placed resources - shape ring (VODKA)
    shapes: Mutex<HashMap<u64, PlacedShape>>,
}

struct PlacedShape {
    resource: ID3D12Resource,
    offset: usize,
    size: usize,
    frame_last_used: u64,
}

#[derive(Debug, Default, Clone)]
pub struct VramStats {
    pub total_budget_mb: usize,
    pub used_mb: usize,
    pub peak_mb: usize,
    pub heap_counts: HashMap<HeapType, usize>,
    pub allocation_counts: HashMap<AllocationClass, usize>,
    pub slab_count: usize,
    pub placement_count: usize,
    pub stream_budget_mb: usize,
    pub stream_used_mb: usize,
}

impl VramManager {
    pub fn new(device: Arc<Device>, budget_mb: usize, preset: crate::SeriesPreset) -> Result<Self> {
        let (target, max) = VRAM_BUDGETS.iter()
            .find(|(p, _, _)| *p == preset)
            .copied()
            .unwrap_or((6000, 8192));
        
        let budget = budget_mb.clamp(target, max);
        
        info!("VRAM Manager initialized: budget={}MB, preset={:?}", budget, preset);
        
        Ok(Self {
            device,
            budget_mb: budget,
            max_mb: max,
            preset,
            slabs: RwLock::new(HashMap::new()),
            large_allocs: RwLock::new(HashMap::new()),
            placed_heaps: RwLock::new(Vec::new()),
            stream_budget_mb: AtomicUsize::new(0),
            stream_used_mb: AtomicUsize::new(0),
            stats: Mutex::new(VramStats {
                total_budget_mb: budget,
                ..Default::default()
            }),
            next_id: AtomicU64::new(1),
            current_frame: AtomicU64::new(0),
        })
    }

    /// Allocate VRAM using LiveSlab strategy (VODKA)
    /// Returns placed resource offset for zero-overhead binding
    pub fn allocate(
        &self,
        size: usize,
        alignment: usize,
        heap_type: HeapType,
        class: AllocationClass,
        name: &str,
    ) -> Result<AllocationHandle> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        
        // Round size to alignment
        let aligned_size = (size + alignment - 1) & !(alignment - 1);
        
        // Try LiveSlab first (for sizes <= 256MB)
        if aligned_size <= SIZE_CLASSES[5] { // <= 64MB
            if let Some(handle) = self.allocate_from_slab(aligned_size, alignment, heap_type, class, name, id)? {
                return Ok(handle);
            }
        }
        
        // Try placed heap (for resources that need specific placement)
        if let Some(handle) = self.allocate_placed(aligned_size, alignment, heap_type, class, name, id)? {
            return Ok(handle);
        }
        
        // Fallback: dedicated heap for large allocations
        self.allocate_large(aligned_size, alignment, heap_type, class, name, id)
    }

    /// Allocate from size-segregated LiveSlab
    fn allocate_from_slab(
        &self,
        size: usize,
        alignment: usize,
        heap_type: HeapType,
        class: AllocationClass,
        name: &str,
        id: u64,
    ) -> Result<Option<AllocationHandle>> {
        // Find appropriate size class
        let size_class = SIZE_CLASSES.iter()
            .find(|&&s| s >= size)
            .copied()
            .unwrap_or(SIZE_CLASSES[5]);
        
        let key = (heap_type, size_class);
        let mut slabs = self.slabs.write();
        
        // Try existing slabs
        if let Some(slab_vec) = slabs.get_mut(&key) {
            for slab in slab_vec.iter() {
                if let Some(offset) = slab.try_allocate(size, alignment, class, name, id) {
                    let frame = self.current_frame.load(Ordering::Relaxed);
                    return Ok(Some(AllocationHandle {
                        id,
                        slab_type: SlabType::LiveSlab(key),
                        slab_index: slab_vec.iter().position(|s| Arc::ptr_eq(s, slab)).unwrap(),
                        offset,
                        size,
                        alignment,
                        class,
                        frame_allocated: frame,
                        heap: slab.heap.clone(),
                        resource: slab.resource.clone(),
                    }));
                }
            }
        }
        
        // Create new slab
        let slab = self.create_slab(size_class, heap_type)?;
        let offset = slab.try_allocate(size, alignment, class, name, id)
            .ok_or_else(|| anyhow::anyhow!("Failed to allocate from new slab"))?;
        let slab_heap = slab.heap.clone();
        let slab_resource = slab.resource.clone();
        
        let slab_index = slabs.entry(key).or_default().len();
        slabs.entry(key).or_default().push(Arc::new(slab));
        
        let frame = self.current_frame.load(Ordering::Relaxed);
        Ok(Some(AllocationHandle {
            id,
            slab_type: SlabType::LiveSlab(key),
            slab_index,
            offset,
            size,
            alignment,
            class,
            frame_allocated: frame,
            heap: slab_heap,
            resource: slab_resource,
        }))
    }

    /// Allocate using placed resource (VODKA placed-view shape ring)
    fn allocate_placed(
        &self,
        size: usize,
        alignment: usize,
        heap_type: HeapType,
        class: AllocationClass,
        name: &str,
        id: u64,
    ) -> Result<Option<AllocationHandle>> {
        let mut heaps = self.placed_heaps.write();
        
        // Try existing placed heaps
        for (idx, heap) in heaps.iter().enumerate() {
            if let Some(offset) = heap.try_place(size, alignment, id, name, class) {
                return Ok(Some(AllocationHandle {
                    id,
                    slab_type: SlabType::PlacedHeap(idx),
                    slab_index: 0,
                    offset,
                    size,
                    alignment,
                    class,
                    frame_allocated: self.current_frame.load(Ordering::Relaxed),
                    heap: heap.heap.clone(),
                    resource: ID3D12Resource::default(),
                }));
            }
        }
        
        // Create new placed heap (64MB chunks for placed resources)
        let heap_size = 64 * 1024 * 1024;
        let new_heap = self.create_placed_heap(heap_size, heap_type)?;
        let offset = new_heap.try_place(size, alignment, id, name, class)
            .ok_or_else(|| anyhow::anyhow!("Failed to place in new heap"))?;
        let new_heap_handle = new_heap.heap.clone();
        
        let idx = heaps.len();
        heaps.push(new_heap);
        
        Ok(Some(AllocationHandle {
            id,
            slab_type: SlabType::PlacedHeap(idx),
            slab_index: 0,
            offset,
            size,
            alignment,
            class,
            frame_allocated: self.current_frame.load(Ordering::Relaxed),
            heap: new_heap_handle,
            resource: ID3D12Resource::default(),
        }))
    }

    /// Allocate dedicated heap for large resources
    fn allocate_large(
        &self,
        size: usize,
        alignment: usize,
        heap_type: HeapType,
        class: AllocationClass,
        name: &str,
        id: u64,
    ) -> Result<AllocationHandle> {
        let heap = self.create_dedicated_heap(size, heap_type)?;
        
        // Create placed resource
        let resource = self.create_placed_resource(&heap, 0, size, heap_type)?;
        let handle_heap = heap.clone();
        let handle_resource = resource.clone();
        
        let alloc = LargeAllocation {
            heap,
            resource,
            size,
            class,
            name: name.to_string(),
        };
        
        self.large_allocs.write().insert(id, alloc);
        
        let frame = self.current_frame.load(Ordering::Relaxed);
        Ok(AllocationHandle {
            id,
            slab_type: SlabType::Large,
            slab_index: 0,
            offset: 0,
            size,
            alignment,
            class,
            frame_allocated: frame,
            heap: handle_heap,
            resource: handle_resource,
        })
    }

    fn create_slab(&self, size: usize, heap_type: HeapType) -> Result<LiveSlab> {
        let props = self.heap_properties(heap_type);
        let flags = self.heap_flags(heap_type);
        
        let desc = D3D12_HEAP_DESC {
            SizeInBytes: size as u64,
            Properties: props,
            Alignment: D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT,
            Flags: flags,
        };
        
        let mut heap: Option<ID3D12Heap> = None;
        unsafe { self.device.device.CreateHeap(&desc, &mut heap)? };
        let heap = heap.ok_or_else(|| anyhow::anyhow!("CreateHeap returned None"))?;
        
        // Create a single large placed resource for the entire slab
        // This avoids per-allocation resource creation overhead
        let resource_desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Alignment: 0,
            Width: size as u64,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            Format: DXGI_FORMAT_UNKNOWN,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            Flags: D3D12_RESOURCE_FLAG_NONE,
        };
        
        let mut resource: Option<ID3D12Resource> = None;
        unsafe {
            self.device.device.CreatePlacedResource(
                &heap,
                0,
                &resource_desc,
                D3D12_RESOURCE_STATE_COMMON,
                None,
                &mut resource,
            )?
        };
        let resource = resource.ok_or_else(|| anyhow::anyhow!("CreatePlacedResource returned None"))?;
        
        Ok(LiveSlab {
            heap,
            resource,
            size,
            used: AtomicUsize::new(0),
            allocations: Mutex::new(Vec::new()),
            heap_type,
            free_list: Mutex::new(vec![(0, size)]),
        })
    }

    fn create_placed_heap(&self, size: usize, heap_type: HeapType) -> Result<PlacedHeap> {
        let props = self.heap_properties(heap_type);
        let flags = self.heap_flags(heap_type) | D3D12_HEAP_FLAG_ALLOW_ALL_BUFFERS_AND_TEXTURES;
        
        let desc = D3D12_HEAP_DESC {
            SizeInBytes: size as u64,
            Properties: props,
            Alignment: D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT,
            Flags: flags,
        };
        
        let mut heap: Option<ID3D12Heap> = None;
        unsafe { self.device.device.CreateHeap(&desc, &mut heap)? };
        let heap = heap.ok_or_else(|| anyhow::anyhow!("CreateHeap returned None"))?;
        
        Ok(PlacedHeap {
            heap,
            size,
            used: AtomicUsize::new(0),
            shapes: Mutex::new(HashMap::new()),
        })
    }

    fn create_dedicated_heap(&self, size: usize, heap_type: HeapType) -> Result<ID3D12Heap> {
        let props = self.heap_properties(heap_type);
        let flags = self.heap_flags(heap_type);
        
        let desc = D3D12_HEAP_DESC {
            SizeInBytes: size as u64,
            Properties: props,
            Alignment: D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT,
            Flags: flags,
        };
        
        let mut heap: Option<ID3D12Heap> = None;
        unsafe { self.device.device.CreateHeap(&desc, &mut heap)? };
        heap.ok_or_else(|| anyhow::anyhow!("CreateHeap returned None"))
    }

    fn create_placed_resource(
        &self,
        heap: &ID3D12Heap,
        offset: usize,
        size: usize,
        heap_type: HeapType,
    ) -> Result<ID3D12Resource> {
        let (dimension, flags) = match heap_type {
            HeapType::RayTracing => (D3D12_RESOURCE_DIMENSION_BUFFER, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS),
            _ => (D3D12_RESOURCE_DIMENSION_BUFFER, D3D12_RESOURCE_FLAG_NONE),
        };
        
        let desc = D3D12_RESOURCE_DESC {
            Dimension: dimension,
            Alignment: 0,
            Width: size as u64,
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
                heap,
                offset as u64,
                &desc,
                D3D12_RESOURCE_STATE_COMMON,
                None,
                &mut resource,
            )?
        };
        resource.ok_or_else(|| anyhow::anyhow!("CreatePlacedResource returned None"))
    }

    fn heap_properties(&self, heap_type: HeapType) -> D3D12_HEAP_PROPERTIES {
        match heap_type {
            HeapType::Default | HeapType::RayTracing => D3D12_HEAP_PROPERTIES {
                Type: D3D12_HEAP_TYPE_DEFAULT,
                CPUPageProperty: D3D12_CPU_PAGE_PROPERTY_UNKNOWN,
                MemoryPoolPreference: D3D12_MEMORY_POOL_UNKNOWN,
                CreationNodeMask: 1,
                VisibleNodeMask: 1,
            },
            HeapType::Upload => D3D12_HEAP_PROPERTIES {
                Type: D3D12_HEAP_TYPE_UPLOAD,
                CPUPageProperty: D3D12_CPU_PAGE_PROPERTY_UNKNOWN,
                MemoryPoolPreference: D3D12_MEMORY_POOL_UNKNOWN,
                CreationNodeMask: 1,
                VisibleNodeMask: 1,
            },
            HeapType::Readback => D3D12_HEAP_PROPERTIES {
                Type: D3D12_HEAP_TYPE_READBACK,
                CPUPageProperty: D3D12_CPU_PAGE_PROPERTY_UNKNOWN,
                MemoryPoolPreference: D3D12_MEMORY_POOL_UNKNOWN,
                CreationNodeMask: 1,
                VisibleNodeMask: 1,
            },
            HeapType::Sampler => D3D12_HEAP_PROPERTIES {
                Type: D3D12_HEAP_TYPE_DEFAULT,
                CPUPageProperty: D3D12_CPU_PAGE_PROPERTY_UNKNOWN,
                MemoryPoolPreference: D3D12_MEMORY_POOL_UNKNOWN,
                CreationNodeMask: 1,
                VisibleNodeMask: 1,
            },
        }
    }

    fn heap_flags(&self, heap_type: HeapType) -> D3D12_HEAP_FLAGS {
        match heap_type {
            HeapType::RayTracing => D3D12_HEAP_FLAG_ALLOW_ONLY_RTAS | D3D12_HEAP_FLAG_ALLOW_DISPLAY,
            HeapType::Sampler => D3D12_HEAP_FLAG_ALLOW_ONLY_NON_RT_DS_TEXTURES,
            _ => D3D12_HEAP_FLAG_ALLOW_ALL_BUFFERS_AND_TEXTURES,
        }
    }

    /// Deallocate (delayed by 2 frames for safety)
    pub fn deallocate(&self, handle: AllocationHandle) {
        let current_frame = self.current_frame.load(Ordering::Relaxed);
        if current_frame.saturating_sub(handle.frame_allocated) < 2 {
            // Re-queue for later (simplified - would use a deferred queue)
            return;
        }
        
        match handle.slab_type {
            SlabType::LiveSlab(key) => {
                if let Some(slabs) = self.slabs.write().get_mut(&key) {
                    if let Some(slab) = slabs.get(handle.slab_index) {
                        slab.free(handle.offset, handle.size);
                    }
                }
            }
            SlabType::PlacedHeap(idx) => {
                if let Some(heap) = self.placed_heaps.write().get_mut(idx) {
                    heap.free(handle.offset, handle.size);
                }
            }
            SlabType::Large => {
                self.large_allocs.write().remove(&handle.id);
            }
        }
    }

    /// Advance frame counter
    pub fn next_frame(&self) {
        self.current_frame.fetch_add(1, Ordering::Relaxed);
    }

    /// Set streaming budget (from launcher auto-detect)
    pub fn set_stream_budget(&self, budget_mb: usize) {
        self.stream_budget_mb.store(budget_mb, Ordering::Release);
    }

    pub fn get_stream_budget(&self) -> usize {
        self.stream_budget_mb.load(Ordering::Acquire)
    }

    pub fn stats(&self) -> VramStats {
        let mut stats = self.stats.lock().unwrap().clone();
        stats.stream_budget_mb = self.stream_budget_mb.load(Ordering::Acquire);
        stats.stream_used_mb = self.stream_used_mb.load(Ordering::Acquire);
        
        // Calculate current usage
        let mut used = 0;
        let mut slab_count = 0;
        let mut heap_counts = HashMap::new();
        
        for ((heap_type, _), slabs) in self.slabs.read().iter() {
            for slab in slabs {
                used += slab.used.load(Ordering::Relaxed);
                slab_count += 1;
                *heap_counts.entry(*heap_type).or_default() += 1;
            }
        }
        
        for alloc in self.large_allocs.read().values() {
            used += alloc.size;
            *heap_counts.entry(HeapType::Default).or_default() += 1;
        }
        
        stats.used_mb = used / 1024 / 1024;
        stats.peak_mb = stats.peak_mb.max(stats.used_mb);
        stats.slab_count = slab_count;
        stats.heap_counts = heap_counts;
        
        stats
    }
}

impl LiveSlab {
    fn try_allocate(
        &self,
        size: usize,
        alignment: usize,
        class: AllocationClass,
        name: &str,
        id: u64,
    ) -> Option<usize> {
        // Collect free list entries to avoid borrow issues
        let free_entries: Vec<(usize, usize, usize)> = {
            let free_list = self.free_list.lock();
            free_list.iter().enumerate().map(|(i, &(offset, free_size))| (i, offset, free_size)).collect()
        };
        
        for (i, offset, free_size) in free_entries {
            let aligned_offset = (offset + alignment - 1) & !(alignment - 1);
            let padding = aligned_offset.saturating_sub(offset);
            let total_size = padding + size;
            
            if free_size >= total_size {
                // Need to modify the free list - re-lock
                let mut free_list = self.free_list.lock();
                // Re-check the entry still exists and is valid
                if i < free_list.len() {
                    let (current_offset, current_free_size) = free_list[i];
                    if current_offset == offset && current_free_size == free_size {
                        let alloc_offset = aligned_offset;
                        
                        // Update free list
                        if padding > 0 {
                            // Keep padding as free
                            free_list[i] = (offset, padding);
                        } else {
                            free_list.remove(i);
                        }
                        
                        if current_free_size > total_size {
                            // Split remaining
                            free_list.insert(i, (alloc_offset + total_size, current_free_size - total_size));
                        }
                        
                        // Track allocation
                        self.allocations.lock().push(SlabAllocation {
                            offset: alloc_offset,
                            size,
                            alignment,
                            class,
                            name: name.to_string(),
                            frame_freed: 0,
                        });
                        
                        self.used.fetch_add(total_size, Ordering::Relaxed);
                        return Some(alloc_offset);
                    }
                }
            }
        }
        
        None
    }

    fn free(&self, offset: usize, size: usize) {
        let mut free_list = self.free_list.lock();
        let mut allocations = self.allocations.lock();
        
        // Remove from allocations
        allocations.retain(|a| a.offset != offset || a.size != size);
        
        // Add back to free list (merge adjacent if possible)
        free_list.push((offset, size));
        free_list.sort_by_key(|(o, _)| *o);
        
        // Merge adjacent
        let mut i = 0;
        while i + 1 < free_list.len() {
            let (o1, s1) = free_list[i];
            let (o2, s2) = free_list[i + 1];
            if o1 + s1 == o2 {
                free_list[i] = (o1, s1 + s2);
                free_list.remove(i + 1);
            } else {
                i += 1;
            }
        }
        
        self.used.fetch_sub(size, Ordering::Relaxed);
    }
}

impl PlacedHeap {
    fn try_place(&self, size: usize, alignment: usize, id: u64, name: &str, class: AllocationClass) -> Option<usize> {
        let mut shapes = self.shapes.lock();
        let used = self.used.load(Ordering::Relaxed);
        
        // Simple bump allocator for placed resources
        let aligned_offset = (used + alignment - 1) & !(alignment - 1);
        if aligned_offset + size <= self.size {
            self.used.store(aligned_offset + size, Ordering::Relaxed);
            
            // Create placed resource
            // This would be done by the caller with the returned offset
            shapes.insert(id, PlacedShape {
                resource: ID3D12Resource::default(), // Placeholder
                offset: aligned_offset,
                size,
                frame_last_used: 0,
            });
            
            return Some(aligned_offset);
        }
        
        None
    }

    fn free(&self, offset: usize, size: usize) {
        // For placed heaps, we typically don't free individual allocations
        // They're freed when the entire heap is reset
        // This is the VODKA shape ring approach
    }
}

/// Allocation handle returned to caller
#[derive(Debug)]
pub struct AllocationHandle {
    pub id: u64,
    slab_type: SlabType,
    slab_index: usize,
    pub offset: usize,
    pub size: usize,
    pub alignment: usize,
    pub class: AllocationClass,
    frame_allocated: u64,
    /// Heap backing this allocation (for placed-resource creation)
    pub heap: ID3D12Heap,
    /// Placed resource backing this allocation (when already created)
    pub resource: ID3D12Resource,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SlabType {
    LiveSlab((HeapType, usize)),
    PlacedHeap(usize),
    Large,
}