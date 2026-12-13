//! Command Queue & Submission - Lock-free hot paths (VODKA style)

use crate::device::Device;
use crate::vram::VramManager;
use crate::descriptor::DescriptorManager;
use crate::stubs::*;
use anyhow::Result;
use d3d12::*;

// Import everything from stubs
use super::stubs::*;

// Only import from windows what's actually available
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject, INFINITE};
use windows_core::Interface;
use std::sync::{Arc, Mutex, atomic::{AtomicU64, Ordering}};
use std::collections::VecDeque;
use parking_lot::{Mutex as ParkingMutex, RwLock};
use crossbeam::queue::SegQueue;
use tracing::{debug, trace};
use bytemuck::{Pod, Zeroable};

/// Frame context for recording commands
#[derive(Clone)]
pub struct FrameContext {
    pub frame_index: u64,
    pub command_allocator: ID3D12CommandAllocator,
    pub graphics_list: ID3D12GraphicsCommandList7,
    pub compute_list: ID3D12GraphicsCommandList7,
    pub copy_list: ID3D12GraphicsCommandList7,
    pub descriptor_heaps: DescriptorHeapSet,
    pub dynamic_buffers: DynamicBufferArena,
    pub barrier_batch: BarrierBatch,
    pub queries: QueryPool,
    pub timestamp: u64,
}

/// Descriptor heaps for a frame
#[derive(Clone)]
pub struct DescriptorHeapSet {
    pub cbv_srv_uav: ID3D12DescriptorHeap,
    pub sampler: ID3D12DescriptorHeap,
    pub rtv: ID3D12DescriptorHeap,
    pub dsv: ID3D12DescriptorHeap,
}

/// Dynamic buffer arena for per-frame data
#[derive(Clone)]
pub struct DynamicBufferArena {
    pub buffer: ID3D12Resource,
    pub offset: std::sync::atomic::AtomicU64,
    pub size: usize,
    pub mapped_ptr: *mut std::ffi::c_void,
}

/// Barrier batching for efficient resource transitions
pub struct BarrierBatch {
    barriers: Vec<D3D12_RESOURCE_BARRIER>,
    flush_threshold: usize,
}

impl BarrierBatch {
    pub fn new() -> Self {
        Self {
            barriers: Vec::with_capacity(64),
            flush_threshold: 16,
        }
    }

    pub fn add_transition(
        &mut self,
        resource: &ID3D12Resource,
        before: D3D12_RESOURCE_STATES,
        after: D3D12_RESOURCE_STATES,
        subresource: u32,
    ) {
        self.barriers.push(D3D12_RESOURCE_BARRIER {
            Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
            Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
            Anonymous: D3D12_RESOURCE_BARRIER_Anonymous {
                Transition: D3D12_RESOURCE_TRANSITION_BARRIER {
                    pResource: Some(resource.clone()),
                    StateBefore: before,
                    StateAfter: after,
                    Subresource: subresource,
                },
            },
        });
    }

    pub fn add_uav_barrier(&mut self, resource: &ID3D12Resource) {
        self.barriers.push(D3D12_RESOURCE_BARRIER {
            Type: D3D12_RESOURCE_BARRIER_TYPE_UAV,
            Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
            Anonymous: D3D12_RESOURCE_BARRIER_Anonymous {
                UAV: D3D12_RESOURCE_UAV_BARRIER {
                    pResource: Some(resource.clone()),
                },
            },
        });
    }

    pub fn add_aliasing_barrier(&mut self, before: Option<&ID3D12Resource>, after: &ID3D12Resource) {
        self.barriers.push(D3D12_RESOURCE_BARRIER {
            Type: D3D12_RESOURCE_BARRIER_TYPE_ALIASING,
            Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
            Anonymous: D3D12_RESOURCE_BARRIER_Anonymous {
                Aliasing: D3D12_RESOURCE_ALIASING_BARRIER {
                    pResourceBefore: before.cloned(),
                    pResourceAfter: Some(after.clone()),
                },
            },
        });
    }

    pub fn flush(&mut self, list: &ID3D12GraphicsCommandList7) {
        if !self.barriers.is_empty() {
            unsafe {
                list.ResourceBarrier(&self.barriers);
            }
            self.barriers.clear();
        }
    }

    pub fn maybe_flush(&mut self, list: &ID3D12GraphicsCommandList7) {
        if self.barriers.len() >= self.flush_threshold {
            self.flush(list);
        }
    }
}

/// Query pool for timestamp/occlusion queries
#[derive(Clone)]
pub struct QueryPool {
    pub heap: ID3D12QueryHeap,
    pub readback: ID3D12Resource,
    pub count: u32,
    pub next: u32,
}

impl QueryPool {
    pub fn new(device: &ID3D12Device10, count: u32, query_type: D3D12_QUERY_HEAP_TYPE) -> Result<Self> {
        let heap_desc = D3D12_QUERY_HEAP_DESC {
            Type: query_type,
            Count: count,
            NodeMask: 0,
        };
        let mut heap: Option<ID3D12QueryHeap> = None;
        unsafe { device.CreateQueryHeap(&heap_desc, &mut heap)? };
        let heap = heap.ok_or_else(|| anyhow::anyhow!("CreateQueryHeap returned None"))?;

        let readback_desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Alignment: 0,
            Width: (count * 8) as u64,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            Format: DXGI_FORMAT_UNKNOWN,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            Flags: D3D12_RESOURCE_FLAG_NONE,
        };

        let props = D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_READBACK,
            CPUPageProperty: D3D12_CPU_PAGE_PROPERTY_UNKNOWN,
            MemoryPoolPreference: D3D12_MEMORY_POOL_UNKNOWN,
            CreationNodeMask: 1,
            VisibleNodeMask: 1,
        };

        let mut readback: Option<ID3D12Resource> = None;
        unsafe {
            device.CreateCommittedResource(
                &props,
                D3D12_HEAP_FLAG_NONE,
                &readback_desc,
                D3D12_RESOURCE_STATE_COPY_DEST,
                None,
                &mut readback,
            )?
        };
        let readback = readback.ok_or_else(|| anyhow::anyhow!("CreateCommittedResource returned None"))?;

        Ok(Self { heap, readback, count, next: 0 })
    }

    pub fn alloc(&mut self) -> u32 {
        let idx = self.next;
        self.next = (self.next + 1) % self.count;
        idx
    }

    pub fn resolve(&self, list: &ID3D12GraphicsCommandList7, start: u32, count: u32) {
        unsafe {
            list.ResolveQueryData(&self.heap, D3D12_QUERY_TYPE_TIMESTAMP, start, count, &self.readback, (start * 8) as u64);
        }
    }
}

/// Command queue with split submission (VODKA sendprep)
pub struct CommandQueue {
    device: Arc<Device>,
    direct_queue: ID3D12CommandQueue,
    compute_queue: ID3D12CommandQueue,
    copy_queue: ID3D12CommandQueue,
    
    // Frame contexts (triple buffered)
    frames: [ParkingMutex<Option<FrameContext>>; 3],
    current_frame: AtomicU64,
    
    // Fences for synchronization
    frame_fences: [ID3D12Fence; 3],
    fence_values: [AtomicU64; 3],
    fence_event: HANDLE,
    
    // Split submission queues
    prep_queue: SegQueue<PrepWork>,
    submit_queue: SegQueue<SubmitWork>,
    
    // GPU timeline
    gpu_timeline: AtomicU64,
}

struct PrepWork {
    frame_index: u64,
    work: Box<dyn FnOnce(&FrameContext) + Send + Sync>,
}

struct SubmitWork {
    frame_index: u64,
    lists: Vec<ID3D12CommandList>,
    signal_fence: u64,
    wait_fences: Vec<(ID3D12Fence, u64)>,
}

impl CommandQueue {
    pub fn new(device: Arc<Device>) -> Result<Self> {
        // Create direct queue
        let direct_desc = D3D12_COMMAND_QUEUE_DESC {
            Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
            Priority: D3D12_COMMAND_QUEUE_PRIORITY_NORMAL,
            Flags: D3D12_COMMAND_QUEUE_FLAG_NONE,
            NodeMask: 1,
        };
        let mut direct_queue: Option<ID3D12CommandQueue> = None;
        unsafe { device.device.CreateCommandQueue(&direct_desc, &mut direct_queue)? };
        let direct_queue = direct_queue.ok_or_else(|| anyhow::anyhow!("CreateCommandQueue returned None"))?;

        // Create compute queue
        let compute_desc = D3D12_COMMAND_QUEUE_DESC {
            Type: D3D12_COMMAND_LIST_TYPE_COMPUTE,
            Priority: D3D12_COMMAND_QUEUE_PRIORITY_NORMAL,
            Flags: D3D12_COMMAND_QUEUE_FLAG_NONE,
            NodeMask: 1,
        };
        let mut compute_queue: Option<ID3D12CommandQueue> = None;
        unsafe { device.device.CreateCommandQueue(&compute_desc, &mut compute_queue)? };
        let compute_queue = compute_queue.ok_or_else(|| anyhow::anyhow!("CreateCommandQueue returned None"))?;

        // Create copy queue
        let copy_desc = D3D12_COMMAND_QUEUE_DESC {
            Type: D3D12_COMMAND_LIST_TYPE_COPY,
            Priority: D3D12_COMMAND_QUEUE_PRIORITY_NORMAL,
            Flags: D3D12_COMMAND_QUEUE_FLAG_NONE,
            NodeMask: 1,
        };
        let mut copy_queue: Option<ID3D12CommandQueue> = None;
        unsafe { device.device.CreateCommandQueue(&copy_desc, &mut copy_queue)? };
        let copy_queue = copy_queue.ok_or_else(|| anyhow::anyhow!("CreateCommandQueue returned None"))?;

        // Create fences
        let mut frame_fences = [
            unsafe { device.device.CreateFence(0, D3D12_FENCE_FLAG_NONE)? }.unwrap(),
            unsafe { device.device.CreateFence(0, D3D12_FENCE_FLAG_NONE)? }.unwrap(),
            unsafe { device.device.CreateFence(0, D3D12_FENCE_FLAG_NONE)? }.unwrap(),
        ];
        
        let fence_event = unsafe { CreateEventW(None, false, false, None)? };

        Ok(Self {
            device,
            direct_queue,
            compute_queue,
            copy_queue,
            frames: [
                ParkingMutex::new(None),
                ParkingMutex::new(None),
                ParkingMutex::new(None),
            ],
            current_frame: AtomicU64::new(0),
            frame_fences,
            fence_values: [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)],
            fence_event,
            prep_queue: SegQueue::new(),
            submit_queue: SegQueue::new(),
            gpu_timeline: AtomicU64::new(0),
        })
    }

    pub fn begin_frame(&self) -> FrameContext {
        let frame_index = self.current_frame.fetch_add(1, Ordering::Relaxed);
        let slot = (frame_index % 3) as usize;
        
        // Wait for this frame's fence
        self.wait_for_fence(slot, frame_index);
        
        // Create or reuse frame context
        let mut frame_guard = self.frames[slot].lock();
        let mut ctx = if let Some(mut ctx) = frame_guard.take() {
            // Reset allocators and lists
            self.reset_frame_context(&mut ctx);
            ctx
        } else {
            self.create_frame_context(frame_index)
        };
        
        *frame_guard = Some(ctx.clone());
        ctx
    }

    fn create_frame_context(&self, frame_index: u64) -> FrameContext {
        let allocator_desc = D3D12_COMMAND_ALLOCATOR_DESC {
            Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
        };
        
        let mut command_allocator: Option<ID3D12CommandAllocator> = None;
        unsafe { self.device.device.CreateCommandAllocator(&allocator_desc, &mut command_allocator) }.unwrap();
        let command_allocator = command_allocator.unwrap();
        
        let mut graphics_list: Option<ID3D12GraphicsCommandList7> = None;
        unsafe { 
            self.device.device.CreateCommandList(
                0,
                D3D12_COMMAND_LIST_TYPE_DIRECT,
                &command_allocator,
                None,
                &mut graphics_list,
            )
        }.unwrap();
        let graphics_list = graphics_list.unwrap();
        
        let mut compute_list: Option<ID3D12GraphicsCommandList7> = None;
        unsafe { 
            self.device.device.CreateCommandList(
                0,
                D3D12_COMMAND_LIST_TYPE_COMPUTE,
                &command_allocator,
                None,
                &mut compute_list,
            )
        }.unwrap();
        let compute_list = compute_list.unwrap();
        
        let mut copy_list: Option<ID3D12GraphicsCommandList7> = None;
        unsafe { 
            self.device.device.CreateCommandList(
                0,
                D3D12_COMMAND_LIST_TYPE_COPY,
                &command_allocator,
                None,
                &mut copy_list,
            )
        }.unwrap();
        let copy_list = copy_list.unwrap();
        
        // Create descriptor heaps for this frame
        let descriptor_heaps = self.create_descriptor_heaps();
        
        // Create dynamic buffer arena
        let dynamic_buffers = self.create_dynamic_arena();
        
        // Create query pool
        let queries = QueryPool::new(&self.device.device, 1024, D3D12_QUERY_HEAP_TYPE_TIMESTAMP).unwrap();
        
        FrameContext {
            frame_index,
            command_allocator,
            graphics_list,
            compute_list,
            copy_list,
            descriptor_heaps,
            dynamic_buffers,
            barrier_batch: BarrierBatch::new(),
            queries,
            timestamp: 0,
        }
    }

    fn create_descriptor_heaps(&self) -> DescriptorHeapSet {
        // Create CBV/SRV/UAV heap
        let cbv_srv_uav_desc = D3D12_DESCRIPTOR_HEAP_DESC {
            Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
            NumDescriptors: 1024,
            Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
            NodeMask: 1,
        };
        let mut cbv_srv_uav: Option<ID3D12DescriptorHeap> = None;
        unsafe { self.device.device.CreateDescriptorHeap(&cbv_srv_uav_desc, &mut cbv_srv_uav) }.unwrap();
        
        // Create sampler heap
        let sampler_desc = D3D12_DESCRIPTOR_HEAP_DESC {
            Type: D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
            NumDescriptors: 256,
            Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
            NodeMask: 1,
        };
        let mut sampler: Option<ID3D12DescriptorHeap> = None;
        unsafe { self.device.device.CreateDescriptorHeap(&sampler_desc, &mut sampler) }.unwrap();
        
        // Create RTV heap
        let rtv_desc = D3D12_DESCRIPTOR_HEAP_DESC {
            Type: D3D12_DESCRIPTOR_HEAP_TYPE_RTV,
            NumDescriptors: 64,
            Flags: D3D12_DESCRIPTOR_HEAP_FLAG_NONE,
            NodeMask: 1,
        };
        let mut rtv: Option<ID3D12DescriptorHeap> = None;
        unsafe { self.device.device.CreateDescriptorHeap(&rtv_desc, &mut rtv) }.unwrap();
        
        // Create DSV heap
        let dsv_desc = D3D12_DESCRIPTOR_HEAP_DESC {
            Type: D3D12_DESCRIPTOR_HEAP_TYPE_DSV,
            NumDescriptors: 64,
            Flags: D3D12_DESCRIPTOR_HEAP_FLAG_NONE,
            NodeMask: 1,
        };
        let mut dsv: Option<ID3D12DescriptorHeap> = None;
        unsafe { self.device.device.CreateDescriptorHeap(&dsv_desc, &mut dsv) }.unwrap();
        
        DescriptorHeapSet {
            cbv_srv_uav: cbv_srv_uav.unwrap(),
            sampler: sampler.unwrap(),
            rtv: rtv.unwrap(),
            dsv: dsv.unwrap(),
        }
    }

    fn create_dynamic_arena(&self) -> DynamicBufferArena {
        let size = 64 * 1024 * 1024; // 64 MB
        let desc = D3D12_RESOURCE_DESC {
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

        let props = D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_UPLOAD,
            CPUPageProperty: D3D12_CPU_PAGE_PROPERTY_UNKNOWN,
            MemoryPoolPreference: D3D12_MEMORY_POOL_UNKNOWN,
            CreationNodeMask: 1,
            VisibleNodeMask: 1,
        };

        let mut buffer: Option<ID3D12Resource> = None;
        unsafe {
            self.device.device.CreateCommittedResource(
                &props,
                D3D12_HEAP_FLAG_NONE,
                &desc,
                D3D12_RESOURCE_STATE_GENERIC_READ,
                None,
                &mut buffer,
            )
        }.unwrap();
        let buffer = buffer.unwrap();

        let mapped_ptr = unsafe {
            let mut ptr = std::ptr::null_mut();
            buffer.Map(0, None, Some(&mut ptr)).unwrap();
            ptr
        };

        DynamicBufferArena {
            buffer,
            offset: std::sync::atomic::AtomicU64::new(0),
            size,
            mapped_ptr,
        }
    }

    fn reset_frame_context(&self, ctx: &mut FrameContext) {
        unsafe {
            ctx.command_allocator.Reset().ok();
            ctx.graphics_list.Reset(&ctx.command_allocator, None).ok();
            ctx.compute_list.Reset(&ctx.command_allocator, None).ok();
            ctx.copy_list.Reset(&ctx.command_allocator, None).ok();
        }
        ctx.dynamic_buffers.offset.store(0, Ordering::Relaxed);
        ctx.barrier_batch.barriers.clear();
        ctx.queries.next = 0;
    }

    fn wait_for_fence(&self, slot: usize, frame_index: u64) {
        let fence = &self.frame_fences[slot];
        let value = self.fence_values[slot].load(Ordering::Acquire);
        if value > 0 {
            unsafe {
                if fence.GetCompletedValue() < value {
                    fence.SetEventOnCompletion(value, self.fence_event).ok();
                    WaitForSingleObject(self.fence_event, INFINITE);
                }
            }
        }
    }

    pub fn end_frame(&self, ctx: FrameContext) -> Result<()> {
        let frame_index = ctx.frame_index;
        let slot = (frame_index % 3) as usize;
        
        // Close command lists
        unsafe {
            ctx.graphics_list.Close()?;
            ctx.compute_list.Close()?;
            ctx.copy_list.Close()?;
        }
        
        // Execute command lists - need to convert to ID3D12CommandList
        let graphics_list: ID3D12CommandList = ctx.graphics_list.cast()?;
        let compute_list: ID3D12CommandList = ctx.compute_list.cast()?;
        let copy_list: ID3D12CommandList = ctx.copy_list.cast()?;
        
        let lists = [Some(graphics_list), Some(compute_list), Some(copy_list)];
        
        unsafe {
            self.direct_queue.ExecuteCommandLists(&lists[..1]);
            self.compute_queue.ExecuteCommandLists(&lists[1..2]);
            self.copy_queue.ExecuteCommandLists(&lists[2..3]);
        }
        
        // Signal fence
        let fence_value = frame_index + 1;
        unsafe {
            self.direct_queue.Signal(&self.frame_fences[slot], fence_value)?;
        }
        self.fence_values[slot].store(fence_value, Ordering::Release);
        
        // Update GPU timeline
        self.gpu_timeline.store(frame_index, Ordering::Release);
        
        // Return frame context to pool
        let mut frame_guard = self.frames[slot].lock();
        *frame_guard = Some(ctx);
        
        Ok(())
    }

    /// Submit prep work (runs on prep thread - VODKA sendprep)
    pub fn submit_prep(&self, frame_index: u64, work: Box<dyn FnOnce(&FrameContext) + Send + Sync>) {
        self.prep_queue.push(PrepWork { frame_index, work });
    }

    /// Process prep queue (call from prep thread)
    pub fn process_prep_queue(&self) {
        while let Some(work) = self.prep_queue.pop() {
            let slot = (work.frame_index % 3) as usize;
            if let Some(ctx) = self.frames[slot].lock().as_ref() {
                (work.work)(ctx);
            }
        }
    }

    pub fn direct_queue(&self) -> &ID3D12CommandQueue { &self.direct_queue }
    pub fn compute_queue(&self) -> &ID3D12CommandQueue { &self.compute_queue }
    pub fn copy_queue(&self) -> &ID3D12CommandQueue { &self.copy_queue }
    pub fn current_frame_index(&self) -> u64 { self.current_frame.load(Ordering::Relaxed) }
    pub fn gpu_timeline(&self) -> u64 { self.gpu_timeline.load(Ordering::Acquire) }
}

/// Lock-free descriptor allocation (VODKA style)
pub struct DescriptorAllocator {
    heaps: RwLock<Vec<DescriptorHeap>>,
    free_slots: SegQueue<(usize, u32)>, // (heap_index, offset)
    descriptor_size: u32,
}

struct DescriptorHeap {
    heap: ID3D12DescriptorHeap,
    used: AtomicU64, // Bitmask of used slots
    capacity: u32,
}

impl DescriptorAllocator {
    pub fn new(device: &Device, heap_type: D3D12_DESCRIPTOR_HEAP_TYPE, capacity: u32) -> Result<Self> {
        let heap_desc = D3D12_DESCRIPTOR_HEAP_DESC {
            Type: heap_type,
            NumDescriptors: capacity,
            Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
            NodeMask: 1,
        };
        
        let mut heap: Option<ID3D12DescriptorHeap> = None;
        unsafe { device.device.CreateDescriptorHeap(&heap_desc, &mut heap)? };
        let heap = heap.ok_or_else(|| anyhow::anyhow!("CreateDescriptorHeap returned None"))?;
        let descriptor_size = unsafe { device.device.GetDescriptorHandleIncrementSize(heap_type) };
        
        // Initialize free slots
        let free_slots = SegQueue::new();
        for i in 0..capacity {
            free_slots.push((0, i));
        }
        
        Ok(Self {
            heaps: RwLock::new(vec![DescriptorHeap {
                heap,
                used: AtomicU64::new(0),
                capacity,
            }]),
            free_slots,
            descriptor_size,
        })
    }

    pub fn allocate(&self) -> Result<DescriptorHandle> {
        if let Some((heap_idx, offset)) = self.free_slots.pop() {
            let heaps = self.heaps.read();
            let heap = &heaps[heap_idx];
            
            // Mark as used (lock-free bit operation)
            let mask = 1u64 << offset;
            heap.used.fetch_or(mask, Ordering::AcqRel);
            
            let cpu_handle = unsafe {
                heap.heap.GetCPUDescriptorHandleForHeapStart()
            };
            let gpu_handle = unsafe {
                heap.heap.GetGPUDescriptorHandleForHeapStart()
            };
            
            return Ok(DescriptorHandle {
                heap_index: heap_idx,
                offset,
                cpu_handle: D3D12_CPU_DESCRIPTOR_HANDLE { ptr: cpu_handle.ptr + (offset as usize * self.descriptor_size as usize) },
                gpu_handle: D3D12_GPU_DESCRIPTOR_HANDLE { ptr: gpu_handle.ptr + (offset as u64 * self.descriptor_size as u64) },
            });
        }
        
        // Need new heap - grow
        self.grow()?;
        self.allocate()
    }

    pub fn free(&self, handle: DescriptorHandle) {
        let heaps = self.heaps.read();
        let heap = &heaps[handle.heap_index];
        let mask = 1u64 << handle.offset;
        heap.used.fetch_and(!mask, Ordering::AcqRel);
        self.free_slots.push((handle.heap_index, handle.offset));
    }

    fn grow(&self) -> Result<()> {
        // Add new heap
        let capacity = 1024;
        let heap_desc = D3D12_DESCRIPTOR_HEAP_DESC {
            Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
            NumDescriptors: capacity,
            Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
            NodeMask: 1,
        };
        let mut heap: Option<ID3D12DescriptorHeap> = None;
        // Simplified - in reality would need device reference
        anyhow::bail!("DescriptorAllocator::grow not fully implemented")
    }
}

#[derive(Debug, Clone, Copy)]
pub struct DescriptorHandle {
    pub heap_index: usize,
    pub offset: u32,
    pub cpu_handle: D3D12_CPU_DESCRIPTOR_HANDLE,
    pub gpu_handle: D3D12_GPU_DESCRIPTOR_HANDLE,
}