//! Descriptor Manager - Lock-free descriptor allocation (VODKA)

use crate::device::Device;
use crate::stubs::*;
use anyhow::Result;
use d3d12::*;
use windows::Win32::Graphics::Direct3D12::{
    ID3D12Device10, ID3D12DescriptorHeap,
    D3D12_DESCRIPTOR_HEAP_TYPE, D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
    D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER, D3D12_DESCRIPTOR_HEAP_TYPE_RTV,
    D3D12_DESCRIPTOR_HEAP_TYPE_DSV,
    D3D12_DESCRIPTOR_HEAP_FLAGS, D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
    D3D12_DESCRIPTOR_HEAP_FLAG_NONE, D3D12_DESCRIPTOR_HEAP_DESC,
    D3D12_DESCRIPTOR_RANGE_TYPE_CBV, D3D12_DESCRIPTOR_RANGE_TYPE_SRV,
    D3D12_DESCRIPTOR_RANGE_TYPE_UAV, D3D12_DESCRIPTOR_RANGE_TYPE_SAMPLER,
    D3D12_DESCRIPTOR_RANGE_FLAG_DATA_STATIC, D3D12_DESCRIPTOR_RANGE_OFFSET_APPEND,
    D3D12_DESCRIPTOR_RANGE1,
    ID3D12GraphicsCommandList7,
};
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D::*;
use std::sync::{Arc, atomic::{AtomicU32, AtomicU64, Ordering}};
use std::collections::{VecDeque, HashMap};
use parking_lot::{Mutex, RwLock};
use crossbeam::queue::SegQueue;
use tracing::{debug, info};

/// Descriptor heap type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DescriptorHeapType {
    CbvSrvUav,
    Sampler,
    Rtv,
    Dsv,
}

impl From<DescriptorHeapType> for D3D12_DESCRIPTOR_HEAP_TYPE {
    fn from(t: DescriptorHeapType) -> Self {
        match t {
            DescriptorHeapType::CbvSrvUav => D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
            DescriptorHeapType::Sampler => D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
            DescriptorHeapType::Rtv => D3D12_DESCRIPTOR_HEAP_TYPE_RTV,
            DescriptorHeapType::Dsv => D3D12_DESCRIPTOR_HEAP_TYPE_DSV,
        }
    }
}

/// Descriptor heap sizes (VODKA: 1M CBV/SRV/UAV)
#[derive(Debug, Clone)]
pub struct DescriptorHeapSizes {
    pub cbv_srv_uav: usize,
    pub sampler: usize,
    pub rtv: usize,
    pub dsv: usize,
}

impl Default for DescriptorHeapSizes {
    fn default() -> Self {
        Self {
            cbv_srv_uav: 1_000_000,  // VODKA: 1M descriptors
            sampler: 2048,
            rtv: 1024,
            dsv: 1024,
        }
    }
}

/// Descriptor heap with lock-free allocation
struct DescriptorHeapInner {
    heap: ID3D12DescriptorHeap,
    heap_type: DescriptorHeapType,
    capacity: u32,
    descriptor_size: u32,
    cpu_start: D3D12_CPU_DESCRIPTOR_HANDLE,
    gpu_start: D3D12_GPU_DESCRIPTOR_HANDLE,
    
    // Lock-free free list (atomic index into free_indices)
    free_indices: Vec<AtomicU32>,
    free_head: AtomicU32,
    free_count: AtomicU32,
    
    // For frame-delayed free
    deferred_free: SegQueue<u32>,
}

impl DescriptorHeapInner {
    fn new(device: &Device, heap_type: DescriptorHeapType, capacity: u32) -> Result<Self> {
        let desc = D3D12_DESCRIPTOR_HEAP_DESC {
            Type: heap_type.into(),
            NumDescriptors: capacity,
            Flags: if matches!(heap_type, DescriptorHeapType::CbvSrvUav | DescriptorHeapType::Sampler) {
                D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE
            } else {
                D3D12_DESCRIPTOR_HEAP_FLAG_NONE
            },
            NodeMask: 1,
        };
        
        let mut heap: Option<ID3D12DescriptorHeap> = None;
        unsafe { device.device.CreateDescriptorHeap(&desc, &mut heap)? };
        let heap = heap.ok_or_else(|| anyhow::anyhow!("CreateDescriptorHeap returned None"))?;
        
        let descriptor_size = unsafe { device.device.GetDescriptorHandleIncrementSize(heap_type.into()) };
        let cpu_start = unsafe { heap.GetCPUDescriptorHandleForHeapStart() };
        let gpu_start = if matches!(heap_type, DescriptorHeapType::CbvSrvUav | DescriptorHeapType::Sampler) {
            unsafe { heap.GetGPUDescriptorHandleForHeapStart() }
        } else {
            D3D12_GPU_DESCRIPTOR_HANDLE { ptr: 0 }
        };
        
        // Initialize free list (all indices free)
        let mut free_indices = Vec::with_capacity(capacity as usize);
        for i in 0..capacity {
            free_indices.push(AtomicU32::new(i + 1)); // Next free index
        }
        // Last points to 0 (end marker)
        if capacity > 0 {
            free_indices[(capacity - 1) as usize].store(u32::MAX, Ordering::Relaxed);
        }
        
        Ok(Self {
            heap,
            heap_type,
            capacity,
            descriptor_size,
            cpu_start,
            gpu_start,
            free_indices,
            free_head: AtomicU32::new(0),
            free_count: AtomicU32::new(capacity),
            deferred_free: SegQueue::new(),
        })
    }

    /// Lock-free allocate (returns descriptor index)
    fn allocate(&self) -> Option<u32> {
        let mut head = self.free_head.load(Ordering::Acquire);
        
        loop {
            if head == u32::MAX {
                return None; // Out of space
            }
            
            let next = self.free_indices[head as usize].load(Ordering::Relaxed);
            
            // Try to CAS the head
            match self.free_head.compare_exchange_weak(
                head,
                next,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => {
                    self.free_count.fetch_sub(1, Ordering::Relaxed);
                    return Some(head);
                }
                Err(new_head) => {
                    head = new_head;
                }
            }
        }
    }

    /// Lock-free free (deferred by frame)
    fn free(&self, index: u32) {
        self.deferred_free.push(index);
    }

    /// Process deferred frees (call once per frame)
    fn process_deferred(&self) {
        while let Some(index) = self.deferred_free.pop() {
            // Add back to free list
            let mut head = self.free_head.load(Ordering::Acquire);
            loop {
                self.free_indices[index as usize].store(head, Ordering::Relaxed);
                match self.free_head.compare_exchange_weak(
                    head,
                    index,
                    Ordering::AcqRel,
                    Ordering::Acquire,
                ) {
                    Ok(_) => {
                        self.free_count.fetch_add(1, Ordering::Relaxed);
                        break;
                    }
                    Err(new_head) => head = new_head,
                }
            }
        }
    }

    fn cpu_handle(&self, index: u32) -> D3D12_CPU_DESCRIPTOR_HANDLE {
        D3D12_CPU_DESCRIPTOR_HANDLE {
            ptr: self.cpu_start.ptr + (index as usize * self.descriptor_size as usize),
        }
    }

    fn gpu_handle(&self, index: u32) -> D3D12_GPU_DESCRIPTOR_HANDLE {
        D3D12_GPU_DESCRIPTOR_HANDLE {
            ptr: self.gpu_start.ptr + (index as u64 * self.descriptor_size as u64),
        }
    }
}

/// Descriptor handle for use in root signatures
#[derive(Debug, Clone, Copy)]
pub struct DescriptorHandle {
    pub heap_type: DescriptorHeapType,
    pub index: u32,
    pub cpu_handle: D3D12_CPU_DESCRIPTOR_HANDLE,
    pub gpu_handle: D3D12_GPU_DESCRIPTOR_HANDLE,
}

/// Descriptor Manager - manages all descriptor heaps
pub struct DescriptorManager {
    device: Arc<Device>,
    heaps: RwLock<HashMap<DescriptorHeapType, Vec<Arc<DescriptorHeapInner>>>>,
    sizes: DescriptorHeapSizes,
    
    // Per-frame transient allocators (for dynamic descriptors)
    transient_allocators: RwLock<HashMap<DescriptorHeapType, TransientAllocator>>,
    
    // Stats
    stats: Mutex<DescriptorStats>,
}

struct TransientAllocator {
    current_heap: usize,
    offset: u32,
    allocations_this_frame: u32,
}

#[derive(Debug, Default)]
struct DescriptorStats {
    total_allocated: HashMap<DescriptorHeapType, u64>,
    total_freed: HashMap<DescriptorHeapType, u64>,
    heap_count: HashMap<DescriptorHeapType, usize>,
    peak_usage: HashMap<DescriptorHeapType, u32>,
}

impl DescriptorManager {
    pub fn new(device: Arc<Device>, sizes: DescriptorHeapSizes) -> Result<Self> {
        info!("Descriptor Manager initialized: CBV/SRV/UAV={}, Sampler={}, RTV={}, DSV={}", 
            sizes.cbv_srv_uav, sizes.sampler, sizes.rtv, sizes.dsv);
        
        let mut heaps = HashMap::new();
        
        // Create initial heaps
        let initial_heaps = vec![
            (DescriptorHeapType::CbvSrvUav, sizes.cbv_srv_uav),
            (DescriptorHeapType::Sampler, sizes.sampler),
            (DescriptorHeapType::Rtv, sizes.rtv),
            (DescriptorHeapType::Dsv, sizes.dsv),
        ];
        
        for (heap_type, size) in initial_heaps {
            if size > 0 {
                let heap = Arc::new(DescriptorHeapInner::new(&device, heap_type, size as u32)?);
                heaps.insert(heap_type, vec![heap]);
            }
        }
        
        Ok(Self {
            device,
            heaps: RwLock::new(heaps),
            sizes,
            transient_allocators: RwLock::new(HashMap::new()),
            stats: Mutex::new(DescriptorStats::default()),
        })
    }

    /// Allocate a permanent descriptor (persists across frames)
    pub fn allocate_permanent(&self, heap_type: DescriptorHeapType) -> Result<DescriptorHandle> {
        // Try existing heaps
        {
            let heaps = self.heaps.read();
            if let Some(heap_vec) = heaps.get(&heap_type) {
                for heap in heap_vec {
                    if let Some(index) = heap.allocate() {
                        let handle = DescriptorHandle {
                            heap_type,
                            index,
                            cpu_handle: heap.cpu_handle(index),
                            gpu_handle: heap.gpu_handle(index),
                        };
                        self.stats.lock().unwrap().total_allocated
                            .entry(heap_type).and_modify(|c| *c += 1).or_insert(1);
                        return Ok(handle);
                    }
                }
            }
        }
        
        // Need new heap - grow
        self.grow_heap(heap_type)?;
        
        // Retry
        self.allocate_permanent(heap_type)
    }

    /// Allocate transient descriptors (valid for current frame only)
    pub fn allocate_transient(&self, heap_type: DescriptorHeapType, count: u32) -> Result<Vec<DescriptorHandle>> {
        let mut transients = self.transient_allocators.write();
        let allocator = transients.entry(heap_type).or_insert(TransientAllocator {
            current_heap: 0,
            offset: 0,
            allocations_this_frame: 0,
        });
        
        let heaps = self.heaps.read();
        let heap_vec = heaps.get(&heap_type)
            .ok_or_else(|| anyhow::anyhow!("No heap for type {:?}", heap_type))?;
        
        let heap = &heap_vec[allocator.current_heap];
        let available = heap.capacity - allocator.offset;
        
        if count > available {
            // Need new heap
            drop(heaps);
            self.grow_heap(heap_type)?;
            return self.allocate_transient(heap_type, count);
        }
        
        let start = allocator.offset;
        allocator.offset += count;
        allocator.allocations_this_frame += count;
        
        let mut handles = Vec::with_capacity(count as usize);
        for i in 0..count {
            let index = start + i;
            handles.push(DescriptorHandle {
                heap_type,
                index,
                cpu_handle: heap.cpu_handle(index),
                gpu_handle: heap.gpu_handle(index),
            });
        }
        
        Ok(handles)
    }

    /// Reset transient allocators (call at frame start)
    pub fn reset_transient(&self) {
        let mut transients = self.transient_allocators.write();
        for allocator in transients.values_mut() {
            allocator.offset = 0;
            allocator.allocations_this_frame = 0;
        }
    }

    /// Free permanent descriptor (deferred)
    pub fn free_permanent(&self, handle: DescriptorHandle) {
        let heaps = self.heaps.read();
        if let Some(heap_vec) = heaps.get(&handle.heap_type) {
            if let Some(heap) = heap_vec.first() {
                heap.free(handle.index);
                self.stats.lock().unwrap().total_freed
                    .entry(handle.heap_type).and_modify(|c| *c += 1).or_insert(1);
            }
        }
    }

    /// Process deferred frees (call once per frame)
    pub fn process_deferred_frees(&self) {
        let heaps = self.heaps.read();
        for heap_vec in heaps.values() {
            for heap in heap_vec {
                heap.process_deferred();
            }
        }
    }

    /// Get GPU descriptor handle for shader visible heaps
    pub fn get_gpu_handle(&self, handle: DescriptorHandle) -> D3D12_GPU_DESCRIPTOR_HANDLE {
        let heaps = self.heaps.read();
        if let Some(heap_vec) = heaps.get(&handle.heap_type) {
            if let Some(heap) = heap_vec.first() {
                return heap.gpu_handle(handle.index);
            }
        }
        D3D12_GPU_DESCRIPTOR_HANDLE { ptr: 0 }
    }

    /// Get CPU descriptor handle
    pub fn get_cpu_handle(&self, handle: DescriptorHandle) -> D3D12_CPU_DESCRIPTOR_HANDLE {
        let heaps = self.heaps.read();
        if let Some(heap_vec) = heaps.get(&handle.heap_type) {
            if let Some(heap) = heap_vec.first() {
                return heap.cpu_handle(handle.index);
            }
        }
        D3D12_CPU_DESCRIPTOR_HANDLE { ptr: 0 }
    }

    fn grow_heap(&self, heap_type: DescriptorHeapType) -> Result<()> {
        let new_size = match heap_type {
            DescriptorHeapType::CbvSrvUav => self.sizes.cbv_srv_uav,
            DescriptorHeapType::Sampler => self.sizes.sampler,
            DescriptorHeapType::Rtv => self.sizes.rtv,
            DescriptorHeapType::Dsv => self.sizes.dsv,
        };
        
        let heap = Arc::new(DescriptorHeapInner::new(&self.device, heap_type, new_size as u32)?);
        self.heaps.write().entry(heap_type).or_default().push(heap);
        
        self.stats.lock().unwrap().heap_count
            .entry(heap_type).and_modify(|c| *c += 1).or_insert(1);
        
        info!("Grew {:?} descriptor heap (new size: {})", heap_type, new_size);
        Ok(())
    }

    pub fn stats(&self) -> DescriptorStats {
        self.stats.lock().unwrap().clone()
    }
}

/// Descriptor table builder for root signature binding
pub struct DescriptorTableBuilder {
    handles: Vec<DescriptorHandle>,
    ranges: Vec<D3D12_DESCRIPTOR_RANGE1>,
}

impl DescriptorTableBuilder {
    pub fn new() -> Self {
        Self {
            handles: Vec::new(),
            ranges: Vec::new(),
        }
    }

    pub fn add_cbv(&mut self, handle: DescriptorHandle, register: u32, space: u32) -> &mut Self {
        self.handles.push(handle);
        self.ranges.push(D3D12_DESCRIPTOR_RANGE1 {
            RangeType: D3D12_DESCRIPTOR_RANGE_TYPE_CBV,
            NumDescriptors: 1,
            BaseShaderRegister: register,
            RegisterSpace: space,
            Flags: D3D12_DESCRIPTOR_RANGE_FLAG_DATA_STATIC,
            OffsetInDescriptorsFromTableStart: D3D12_DESCRIPTOR_RANGE_OFFSET_APPEND,
        });
        self
    }

    pub fn add_srv(&mut self, handle: DescriptorHandle, register: u32, space: u32) -> &mut Self {
        self.handles.push(handle);
        self.ranges.push(D3D12_DESCRIPTOR_RANGE1 {
            RangeType: D3D12_DESCRIPTOR_RANGE_TYPE_SRV,
            NumDescriptors: 1,
            BaseShaderRegister: register,
            RegisterSpace: space,
            Flags: D3D12_DESCRIPTOR_RANGE_FLAG_DATA_STATIC,
            OffsetInDescriptorsFromTableStart: D3D12_DESCRIPTOR_RANGE_OFFSET_APPEND,
        });
        self
    }

    pub fn add_uav(&mut self, handle: DescriptorHandle, register: u32, space: u32) -> &mut Self {
        self.handles.push(handle);
        self.ranges.push(D3D12_DESCRIPTOR_RANGE1 {
            RangeType: D3D12_DESCRIPTOR_RANGE_TYPE_UAV,
            NumDescriptors: 1,
            BaseShaderRegister: register,
            RegisterSpace: space,
            Flags: D3D12_DESCRIPTOR_RANGE_FLAG_DATA_STATIC,
            OffsetInDescriptorsFromTableStart: D3D12_DESCRIPTOR_RANGE_OFFSET_APPEND,
        });
        self
    }

    pub fn add_sampler(&mut self, handle: DescriptorHandle, register: u32, space: u32) -> &mut Self {
        self.handles.push(handle);
        self.ranges.push(D3D12_DESCRIPTOR_RANGE1 {
            RangeType: D3D12_DESCRIPTOR_RANGE_TYPE_SAMPLER,
            NumDescriptors: 1,
            BaseShaderRegister: register,
            RegisterSpace: space,
            Flags: D3D12_DESCRIPTOR_RANGE_FLAG_DATA_STATIC,
            OffsetInDescriptorsFromTableStart: D3D12_DESCRIPTOR_RANGE_OFFSET_APPEND,
        });
        self
    }

    pub fn build(&self) -> (Vec<DescriptorHandle>, Vec<D3D12_DESCRIPTOR_RANGE1>) {
        (self.handles.clone(), self.ranges.clone())
    }
}