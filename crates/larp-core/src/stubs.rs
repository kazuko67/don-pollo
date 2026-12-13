//! Stub types for missing D3D12/DXGI types in windows 0.58
//! These are placeholder definitions to allow compilation.

// ===== Primitive types =====
pub type HANDLE = *mut std::ffi::c_void;
pub type HWND = *mut std::ffi::c_void;
pub type HMODULE = *mut std::ffi::c_void;

// ===== Constants =====

// D3D12_COMMAND_LIST_TYPE
pub const D3D12_COMMAND_LIST_TYPE_DIRECT: i32 = 0;
pub const D3D12_COMMAND_LIST_TYPE_BUNDLE: i32 = 1;
pub const D3D12_COMMAND_LIST_TYPE_COMPUTE: i32 = 2;
pub const D3D12_COMMAND_LIST_TYPE_COPY: i32 = 3;

// D3D12_COMMAND_QUEUE_PRIORITY
pub const D3D12_COMMAND_QUEUE_PRIORITY_NORMAL: i32 = 0;

// D3D12_COMMAND_QUEUE_FLAGS
pub const D3D12_COMMAND_QUEUE_FLAG_NONE: i32 = 0;

// D3D12_FENCE_FLAGS
pub const D3D12_FENCE_FLAG_NONE: i32 = 0;
pub const D3D12_FENCE_FLAG_SHARED: i32 = 1;

// D3D12_DESCRIPTOR_HEAP_TYPE
pub const D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV: i32 = 0;
pub const D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER: i32 = 1;
pub const D3D12_DESCRIPTOR_HEAP_TYPE_RTV: i32 = 2;
pub const D3D12_DESCRIPTOR_HEAP_TYPE_DSV: i32 = 3;

// D3D12_DESCRIPTOR_HEAP_FLAGS
pub const D3D12_DESCRIPTOR_HEAP_FLAG_NONE: i32 = 0;
pub const D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE: i32 = 1;

// D3D12_QUERY_HEAP_TYPE
pub const D3D12_QUERY_HEAP_TYPE_OCCLUSION: i32 = 0;
pub const D3D12_QUERY_HEAP_TYPE_TIMESTAMP: i32 = 1;
pub const D3D12_QUERY_HEAP_TYPE_PIPELINE_STATISTICS: i32 = 2;

// D3D12_HEAP_TYPE
pub const D3D12_HEAP_TYPE_DEFAULT: i32 = 1;
pub const D3D12_HEAP_TYPE_UPLOAD: i32 = 2;
pub const D3D12_HEAP_TYPE_READBACK: i32 = 3;

// D3D12_HEAP_FLAGS
pub const D3D12_HEAP_FLAG_NONE: i32 = 0;
pub const D3D12_HEAP_FLAG_ALLOW_ALL_BUFFERS_AND_TEXTURES: i32 = 1;
pub const D3D12_HEAP_FLAG_ALLOW_ONLY_RTAS: i32 = 1 << 5;
pub const D3D12_HEAP_FLAG_ALLOW_DISPLAY: i32 = 1 << 6;
pub const D3D12_HEAP_FLAG_ALLOW_ONLY_NON_RT_DS_TEXTURES: i32 = 1 << 7;

// D3D12_CPU_PAGE_PROPERTY
pub const D3D12_CPU_PAGE_PROPERTY_UNKNOWN: i32 = 0;

// D3D12_MEMORY_POOL
pub const D3D12_MEMORY_POOL_UNKNOWN: i32 = 0;

// D3D12_RESOURCE_DIMENSION
pub const D3D12_RESOURCE_DIMENSION_UNKNOWN: i32 = 0;
pub const D3D12_RESOURCE_DIMENSION_BUFFER: i32 = 1;
pub const D3D12_RESOURCE_DIMENSION_TEXTURE1D: i32 = 2;
pub const D3D12_RESOURCE_DIMENSION_TEXTURE2D: i32 = 3;
pub const D3D12_RESOURCE_DIMENSION_TEXTURE3D: i32 = 4;

// D3D12_TEXTURE_LAYOUT
pub const D3D12_TEXTURE_LAYOUT_UNKNOWN: i32 = 0;
pub const D3D12_TEXTURE_LAYOUT_ROW_MAJOR: i32 = 1;

// D3D12_RESOURCE_FLAGS
pub const D3D12_RESOURCE_FLAG_NONE: i32 = 0;
pub const D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET: i32 = 1 << 0;
pub const D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL: i32 = 1 << 1;
pub const D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS: i32 = 1 << 2;
pub const D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE: i32 = 1 << 3;
pub const D3D12_RESOURCE_FLAG_ALLOW_CROSS_ADAPTER: i32 = 1 << 4;
pub const D3D12_RESOURCE_FLAG_ALLOW_SIMULTANEOUS_ACCESS: i32 = 1 << 5;
pub const D3D12_RESOURCE_FLAG_VIDEO_DECODE_REFERENCE_ONLY: i32 = 1 << 6;

// D3D12_RESOURCE_STATES
pub const D3D12_RESOURCE_STATE_COMMON: i32 = 0;
pub const D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER: i32 = 1;
pub const D3D12_RESOURCE_STATE_INDEX_BUFFER: i32 = 2;
pub const D3D12_RESOURCE_STATE_RENDER_TARGET: i32 = 4;
pub const D3D12_RESOURCE_STATE_UNORDERED_ACCESS: i32 = 8;
pub const D3D12_RESOURCE_STATE_DEPTH_WRITE: i32 = 16;
pub const D3D12_RESOURCE_STATE_DEPTH_READ: i32 = 32;
pub const D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE: i32 = 64;
pub const D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE: i32 = 128;
pub const D3D12_RESOURCE_STATE_STREAM_OUT: i32 = 256;
pub const D3D12_RESOURCE_STATE_INDIRECT_ARGUMENT: i32 = 512;
pub const D3D12_RESOURCE_STATE_COPY_DEST: i32 = 1024;
pub const D3D12_RESOURCE_STATE_COPY_SOURCE: i32 = 2048;
pub const D3D12_RESOURCE_STATE_GENERIC_READ: i32 = 4096;
pub const D3D12_RESOURCE_STATE_PRESENT: i32 = 8192;
pub const D3D12_RESOURCE_STATE_GENERIC_READ: i32 = 4096;

// D3D12_BLEND
pub const D3D12_BLEND_ZERO: i32 = 1;
pub const D3D12_BLEND_ONE: i32 = 2;
pub const D3D12_BLEND_SRC_COLOR: i32 = 3;
pub const D3D12_BLEND_INV_SRC_COLOR: i32 = 4;
pub const D3D12_BLEND_SRC_ALPHA: i32 = 5;
pub const D3D12_BLEND_INV_SRC_ALPHA: i32 = 6;
pub const D3D12_BLEND_DEST_ALPHA: i32 = 7;
pub const D3D12_BLEND_INV_DEST_ALPHA: i32 = 8;
pub const D3D12_BLEND_DEST_COLOR: i32 = 9;
pub const D3D12_BLEND_INV_DEST_COLOR: i32 = 10;
pub const D3D12_BLEND_SRC_ALPHA_SAT: i32 = 11;
pub const D3D12_BLEND_BLEND_FACTOR: i32 = 14;
pub const D3D12_BLEND_INV_BLEND_FACTOR: i32 = 15;
pub const D3D12_BLEND_SRC1_COLOR: i32 = 16;
pub const D3D12_BLEND_INV_SRC1_COLOR: i32 = 17;
pub const D3D12_BLEND_SRC1_ALPHA: i32 = 18;
pub const D3D12_BLEND_INV_SRC1_ALPHA: i32 = 19;

// D3D12_BLEND_OP
pub const D3D12_BLEND_OP_ADD: i32 = 1;
pub const D3D12_BLEND_OP_SUBTRACT: i32 = 2;
pub const D3D12_BLEND_OP_REV_SUBTRACT: i32 = 3;
pub const D3D12_BLEND_OP_MIN: i32 = 4;
pub const D3D12_BLEND_OP_MAX: i32 = 5;

// D3D12_LOGIC_OP
pub const D3D12_LOGIC_OP_CLEAR: i32 = 0;
pub const D3D12_LOGIC_OP_SET: i32 = 1;
pub const D3D12_LOGIC_OP_COPY: i32 = 2;
pub const D3D12_LOGIC_OP_COPY_INVERTED: i32 = 3;
pub const D3D12_LOGIC_OP_NOOP: i32 = 4;
pub const D3D12_LOGIC_OP_INVERT: i32 = 5;
pub const D3D12_LOGIC_OP_AND: i32 = 6;
pub const D3D12_LOGIC_OP_NAND: i32 = 7;
pub const D3D12_LOGIC_OP_OR: i32 = 8;
pub const D3D12_LOGIC_OP_NOR: i32 = 9;
pub const D3D12_LOGIC_OP_XOR: i32 = 10;
pub const D3D12_LOGIC_OP_EQUIV: i32 = 11;
pub const D3D12_LOGIC_OP_AND_REVERSE: i32 = 12;
pub const D3D12_LOGIC_OP_AND_INVERTED: i32 = 13;
pub const D3D12_LOGIC_OP_OR_REVERSE: i32 = 14;
pub const D3D12_LOGIC_OP_OR_INVERTED: i32 = 15;

// D3D12_FILL_MODE
pub const D3D12_FILL_MODE_WIREFRAME: i32 = 2;
pub const D3D12_FILL_MODE_SOLID: i32 = 3;

// D3D12_CULL_MODE
pub const D3D12_CULL_MODE_NONE: i32 = 1;
pub const D3D12_CULL_MODE_FRONT: i32 = 2;
pub const D3D12_CULL_MODE_BACK: i32 = 3;

// D3D12_CONSERVATIVE_RASTERIZATION_MODE
pub const D3D12_CONSERVATIVE_RASTERIZATION_MODE_OFF: i32 = 0;
pub const D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON: i32 = 1;

// D3D12_DEPTH_WRITE_MASK
pub const D3D12_DEPTH_WRITE_MASK_ZERO: i32 = 0;
pub const D3D12_DEPTH_WRITE_MASK_ALL: i32 = 1;

// D3D12_COMPARISON_FUNC
pub const D3D12_COMPARISON_FUNC_NEVER: i32 = 1;
pub const D3D12_COMPARISON_FUNC_LESS: i32 = 2;
pub const D3D12_COMPARISON_FUNC_EQUAL: i32 = 3;
pub const D3D12_COMPARISON_FUNC_LESS_EQUAL: i32 = 4;
pub const D3D12_COMPARISON_FUNC_GREATER: i32 = 5;
pub const D3D12_COMPARISON_FUNC_NOT_EQUAL: i32 = 6;
pub const D3D12_COMPARISON_FUNC_GREATER_EQUAL: i32 = 7;
pub const D3D12_COMPARISON_FUNC_ALWAYS: i32 = 8;

// D3D12_STENCIL_OP
pub const D3D12_STENCIL_OP_KEEP: i32 = 1;
pub const D3D12_STENCIL_OP_ZERO: i32 = 2;
pub const D3D12_STENCIL_OP_REPLACE: i32 = 3;
pub const D3D12_STENCIL_OP_INCR_SAT: i32 = 4;
pub const D3D12_STENCIL_OP_DECR_SAT: i32 = 5;
pub const D3D12_STENCIL_OP_INVERT: i32 = 6;
pub const D3D12_STENCIL_OP_INCR: i32 = 7;
pub const D3D12_STENCIL_OP_DECR: i32 = 8;

// D3D12_RAYTRACING_GEOMETRY_FLAGS
pub const D3D12_RAYTRACING_GEOMETRY_FLAG_NONE: i32 = 0;
pub const D3D12_RAYTRACING_GEOMETRY_FLAG_NO_DUPLICATE_ANYHIT_INVOCATION: i32 = 1 << 0;

// D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE
pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL: i32 = 0;
pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL: i32 = 1;

// D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAGS
pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_NONE: i32 = 0;
pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PREFER_FAST_TRACE: i32 = 1 << 4;
pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_ALLOW_UPDATE: i32 = 1 << 5;

// D3D12_ELEMENTS_LAYOUT
pub const D3D12_ELEMENTS_LAYOUT_ARRAY: i32 = 0;

// D3D12_STATE_OBJECT_TYPE
pub const D3D12_STATE_OBJECT_TYPE_COLLECTION: i32 = 0;
pub const D3D12_STATE_OBJECT_TYPE_RAYTRACING_PIPELINE: i32 = 1;

// D3D12_STATE_SUBOBJECT_TYPE
pub const D3D12_STATE_SUBOBJECT_TYPE_DXIL_LIBRARY: i32 = 0;
pub const D3D12_STATE_SUBOBJECT_TYPE_HIT_GROUP: i32 = 1;
pub const D3D12_STATE_SUBOBJECT_TYPE_RAYTRACING_SHADER_CONFIG: i32 = 2;
pub const D3D12_STATE_SUBOBJECT_TYPE_RAYTRACING_PIPELINE_CONFIG: i32 = 3;

// D3D12_HIT_GROUP_TYPE
pub const D3D12_HIT_GROUP_TYPE_TRIANGLES: i32 = 0;
pub const D3D12_HIT_GROUP_TYPE_PROCEDURAL_PRIMITIVE: i32 = 1;

// D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BYTE_ALIGNMENT
pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BYTE_ALIGNMENT: u64 = 256;

// D3D12_SHADER_IDENTIFIER_SIZE_IN_BYTES
pub const D3D12_SHADER_IDENTIFIER_SIZE_IN_BYTES: u32 = 32;

// D3D12_RAYTRACING_SHADER_TABLE_BYTE_ALIGNMENT
pub const D3D12_RAYTRACING_SHADER_TABLE_BYTE_ALIGNMENT: u64 = 64;

// D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT
pub const D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT: u64 = 65536;

// D3D12_HEAP_FLAGS
pub type D3D12_HEAP_FLAGS = i32;
pub type D3D12_HEAP_TYPE = i32;
pub type D3D12_CPU_PAGE_PROPERTY = i32;
pub type D3D12_MEMORY_POOL = i32;
pub type D3D12_RESOURCE_DIMENSION = i32;
pub type D3D12_TEXTURE_LAYOUT = i32;
pub type D3D12_RESOURCE_FLAGS = i32;
pub type D3D12_RESOURCE_STATES = i32;
pub type D3D12_BLEND = i32;
pub type D3D12_BLEND_OP = i32;
pub type D3D12_LOGIC_OP = i32;
pub type D3D12_FILL_MODE = i32;
pub type D3D12_CULL_MODE = i32;
pub type D3D12_CONSERVATIVE_RASTERIZATION_MODE = i32;
pub type D3D12_DEPTH_WRITE_MASK = i32;
pub type D3D12_COMPARISON_FUNC = i32;
pub type D3D12_STENCIL_OP = i32;
pub type D3D12_RAYTRACING_GEOMETRY_FLAGS = i32;
pub type D3D12_RAYTRACING_GEOMETRY_TYPE = i32;
pub type D3D12_RAYTRACING_GEOMETRY_FLAGS = i32;
pub type D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE = i32;
pub type D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAGS = i32;
pub type D3D12_ELEMENTS_LAYOUT = i32;
pub type D3D12_STATE_OBJECT_TYPE = i32;
pub type D3D12_STATE_SUBOBJECT_TYPE = i32;
pub type D3D12_HIT_GROUP_TYPE = i32;

// ===== Enums/Structs =====

// DXGI_FORMAT
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DXGI_FORMAT {
    UNKNOWN = 0,
    R32G32B32A32_TYPELESS = 1,
    R32G32B32A32_FLOAT = 2,
    // ... more as needed
}
pub const DXGI_FORMAT_UNKNOWN: DXGI_FORMAT = DXGI_FORMAT::UNKNOWN;

// DXGI_SAMPLE_DESC
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DXGI_SAMPLE_DESC {
    pub Count: u32,
    pub Quality: u32,
}

// ===== Type aliases for COM interfaces =====
pub type ID3D12Device10 = *mut std::ffi::c_void;
pub type ID3D12Heap = *mut std::ffi::c_void;
pub type ID3D12Resource = *mut std::ffi::c_void;
pub type ID3D12CommandQueue = *mut std::ffi::c_void;
pub type ID3D12CommandAllocator = *mut std::ffi::c_void;
pub type ID3D12GraphicsCommandList7 = *mut std::ffi::c_void;
pub type ID3D12CommandList = *mut std::ffi::c_void;
pub type ID3D12DescriptorHeap = *mut std::ffi::c_void;
pub type ID3D12Fence = *mut std::ffi::c_void;
pub type ID3D12QueryHeap = *mut std::ffi::c_void;
pub type ID3D12StateObject = *mut std::ffi::c_void;
pub type ID3D12StateObjectProperties = *mut std::ffi::c_void;
pub type ID3D12PipelineState = *mut std::ffi::c_void;
pub type ID3D12CommandQueue = *mut std::ffi::c_void;
pub type ID3D12CommandList = *mut std::ffi::c_void;

// ===== D3D12_CPU_DESCRIPTOR_HANDLE and D3D12_GPU_DESCRIPTOR_HANDLE =====
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct D3D12_CPU_DESCRIPTOR_HANDLE {
    pub ptr: usize,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct D3D12_GPU_DESCRIPTOR_HANDLE {
    pub ptr: u64,
}

// ===== Structures =====

#[derive(Debug, Clone, Copy, Default)]
pub struct D3D12_RESOURCE_DESC {
    pub Dimension: D3D12_RESOURCE_DIMENSION,
    pub Alignment: u64,
    pub Width: u64,
    pub Height: u32,
    pub DepthOrArraySize: u16,
    pub MipLevels: u16,
    pub Format: DXGI_FORMAT,
    pub SampleDesc: DXGI_SAMPLE_DESC,
    pub Layout: D3D12_TEXTURE_LAYOUT,
    pub Flags: D3D12_RESOURCE_FLAGS,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct D3D12_HEAP_DESC {
    pub SizeInBytes: u64,
    pub Properties: D3D12_HEAP_PROPERTIES,
    pub Alignment: u64,
    pub Flags: D3D12_HEAP_FLAGS,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct D3D12_HEAP_PROPERTIES {
    pub Type: D3D12_HEAP_TYPE,
    pub CPUPageProperty: D3D12_CPU_PAGE_PROPERTY,
    pub MemoryPoolPreference: D3D12_MEMORY_POOL,
    pub CreationNodeMask: u32,
    pub VisibleNodeMask: u32,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct D3D12_CLEAR_VALUE {
    pub Format: DXGI_FORMAT,
    pub Color: [f32; 4],
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct D3D12_COMMAND_ALLOCATOR_DESC {
    pub Type: D3D12_COMMAND_LIST_TYPE,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct D3D12_COMMAND_QUEUE_DESC {
    pub Type: D3D12_COMMAND_LIST_TYPE,
    pub Priority: i32,
    pub Flags: D3D12_COMMAND_QUEUE_FLAGS,
    pub NodeMask: u32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct D3D12_DESCRIPTOR_HEAP_DESC {
    pub Type: D3D12_DESCRIPTOR_HEAP_TYPE,
    pub NumDescriptors: u32,
    pub Flags: D3D12_DESCRIPTOR_HEAP_FLAGS,
    pub NodeMask: u32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct D3D12_QUERY_HEAP_DESC {
    pub Type: D3D12_QUERY_HEAP_TYPE,
    pub Count: u32,
    pub NodeMask: u32,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct D3D12_RESOURCE_BARRIER {
    pub Type: D3D12_RESOURCE_BARRIER_TYPE,
    pub Flags: D3D12_RESOURCE_BARRIER_FLAGS,
    pub Anonymous: D3D12_RESOURCE_BARRIER_Anonymous,
}

#[derive(Debug, Clone, Copy, Default)]
pub union D3D12_RESOURCE_BARRIER_Anonymous {
    pub Transition: D3D12_RESOURCE_TRANSITION_BARRIER,
    pub UAV: D3D12_RESOURCE_UAV_BARRIER,
    pub Aliasing: D3D12_RESOURCE_ALIASING_BARRIER,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct D3D12_RESOURCE_TRANSITION_BARRIER {
    pub pResource: Option<ID3D12Resource>,
    pub StateBefore: D3D12_RESOURCE_STATES,
    pub StateAfter: D3D12_RESOURCE_STATES,
    pub Subresource: u32,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct D3D12_RESOURCE_UAV_BARRIER {
    pub pResource: Option<ID3D12Resource>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct D3D12_RESOURCE_ALIASING_BARRIER {
    pub pResourceBefore: Option<ID3D12Resource>,
    pub pResourceAfter: Option<ID3D12Resource>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS {
    pub Type: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE,
    pub Flags: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAGS,
    pub NumDescs: u32,
    pub DescsLayout: D3D12_ELEMENTS_LAYOUT,
    pub Anonymous: D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS_Anonymous,
}

#[derive(Debug, Clone, Copy, Default)]
pub union D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS_Anonymous {
    pub pGeometryDescs: *const D3D12_RAYTRACING_GEOMETRY_DESC,
    pub InstanceDescs: u64,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct D3D12_RAYTRACING_GEOMETRY_DESC {
    pub Type: D3D12_RAYTRACING_GEOMETRY_TYPE,
    pub Flags: D3D12_RAYTRACING_GEOMETRY_FLAGS,
    pub Anonymous: D3D12_RAYTRACING_GEOMETRY_DESC_Anonymous,
}

#[derive(Debug, Clone, Copy, Default)]
pub union D3D12_RAYTRACING_GEOMETRY_DESC_Anonymous {
    pub Triangles: D3D12_RAYTRACING_GEOMETRY_TRIANGLES_DESC,
    pub AABBs: D3D12_RAYTRACING_GEOMETRY_AABBS_DESC,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct D3D12_RAYTRACING_GEOMETRY_TRIANGLES_DESC {
    pub Transform3x4: u64,
    pub IndexFormat: DXGI_FORMAT,
    pub VertexFormat: DXGI_FORMAT,
    pub IndexCount: u32,
    pub VertexCount: u32,
    pub IndexBuffer: u64,
    pub VertexBuffer: D3D12_GPU_VIRTUAL_ADDRESS_AND_STRIDE,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct D3D12_RAYTRACING_GEOMETRY_AABBS_DESC {
    pub AABBCount: u32,
    pub AABBs: u64,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO {
    pub ResultDataMaxSizeInBytes: u64,
    pub ScratchDataSizeInBytes: u64,
    pub UpdateScratchDataSizeInBytes: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct D3D12_RAYTRACING_INSTANCE_DESC {
    pub Transform: [f32; 12],
    pub InstanceID: u32,
    pub InstanceMask: u32,
    pub InstanceContributionToHitGroupIndex: u32,
    pub Flags: D3D12_RAYTRACING_INSTANCE_FLAGS,
    pub AccelerationStructure: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC {
    pub Inputs: D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS,
    pub DestAccelerationStructureData: u64,
    pub ScratchAccelerationStructureData: u64,
    pub SourceAccelerationStructureData: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct D3D12_STATE_OBJECT_DESC {
    pub Type: D3D12_STATE_OBJECT_TYPE,
    pub NumSubobjects: u32,
    pub pSubobjects: *const D3D12_STATE_SUBOBJECT,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct D3D12_STATE_SUBOBJECT {
    pub Type: D3D12_STATE_SUBOBJECT_TYPE,
    pub pDesc: *const std::ffi::c_void,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct D3D12_DXIL_LIBRARY_DESC {
    pub DXILLibrary: D3D12_SHADER_BYTECODE,
    pub NumExports: u32,
    pub pExports: *const D3D12_EXPORT_DESC,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct D3D12_SHADER_BYTECODE {
    pub pShaderBytecode: *const std::ffi::c_void,
    pub BytecodeLength: usize,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct D3D12_EXPORT_DESC {
    pub Name: *const u16,
    pub ExportToRename: *const u16,
    pub Flags: D3D12_EXPORT_FLAGS,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct D3D12_HIT_GROUP_DESC {
    pub HitGroupExport: *const u16,
    pub Type: D3D12_HIT_GROUP_TYPE,
    pub AnyHitShaderImport: *const u16,
    pub ClosestHitShaderImport: *const u16,
    pub IntersectionShaderImport: *const u16,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct D3D12_RAYTRACING_SHADER_CONFIG {
    pub MaxPayloadSizeInBytes: u32,
    pub MaxAttributeSizeInBytes: u32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct D3D12_RAYTRACING_PIPELINE_CONFIG {
    pub MaxTraceRecursionDepth: u32,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct D3D12_GPU_VIRTUAL_ADDRESS_AND_STRIDE {
    pub StartAddress: u64,
    pub StrideInBytes: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct D3D12_GPU_VIRTUAL_ADDRESS_RANGE {
    pub StartAddress: u64,
    pub SizeInBytes: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE {
    pub StartAddress: u64,
    pub SizeInBytes: u64,
    pub StrideInBytes: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct D3D12_DISPATCH_RAYS_DESC {
    pub RayGenerationShaderRecord: D3D12_GPU_VIRTUAL_ADDRESS_RANGE,
    pub MissShaderTable: D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE,
    pub HitGroupTable: D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE,
    pub CallableShaderTable: D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE,
    pub Width: u32,
    pub Height: u32,
    pub Depth: u32,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct D3D12_RESOURCE_BARRIER {
    pub Type: D3D12_RESOURCE_BARRIER_TYPE,
    pub Flags: D3D12_RESOURCE_BARRIER_FLAGS,
    pub Anonymous: D3D12_RESOURCE_BARRIER_Anonymous,
}

#[derive(Debug, Clone, Copy, Default)]
pub union D3D12_RESOURCE_BARRIER_Anonymous {
    pub Transition: D3D12_RESOURCE_TRANSITION_BARRIER,
    pub UAV: D3D12_RESOURCE_UAV_BARRIER,
    pub Aliasing: D3D12_RESOURCE_ALIASING_BARRIER,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct D3D12_RESOURCE_TRANSITION_BARRIER {
    pub pResource: Option<ID3D12Resource>,
    pub StateBefore: D3D12_RESOURCE_STATES,
    pub StateAfter: D3D12_RESOURCE_STATES,
    pub Subresource: u32,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct D3D12_RESOURCE_UAV_BARRIER {
    pub pResource: Option<ID3D12Resource>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct D3D12_RESOURCE_ALIASING_BARRIER {
    pub pResourceBefore: Option<ID3D12Resource>,
    pub pResourceAfter: Option<ID3D12Resource>,
}

// ===== Additional type aliases =====
pub type D3D12_COMMAND_LIST_TYPE = i32;
pub type D3D12_COMMAND_QUEUE_PRIORITY = i32;
pub type D3D12_COMMAND_QUEUE_FLAGS = i32;
pub type D3D12_FENCE_FLAGS = i32;
pub type D3D12_DESCRIPTOR_HEAP_TYPE = i32;
pub type D3D12_DESCRIPTOR_HEAP_FLAGS = i32;
pub type D3D12_QUERY_HEAP_TYPE = i32;
pub type D3D12_COMMAND_LIST_TYPE = i32;
pub type D3D12_COMMAND_QUEUE_PRIORITY = i32;
pub type D3D12_COMMAND_QUEUE_FLAGS = i32;
pub type D3D12_FENCE_FLAGS = i32;
pub type D3D12_COMMAND_QUEUE_DESC = D3D12_COMMAND_QUEUE_DESC;
pub type D3D12_COMMAND_ALLOCATOR_DESC = D3D12_COMMAND_ALLOCATOR_DESC;
pub type D3D12_DESCRIPTOR_HEAP_TYPE = i32;
pub type D3D12_DESCRIPTOR_HEAP_FLAGS = i32;
pub type D3D12_DESCRIPTOR_HEAP_DESC = D3D12_DESCRIPTOR_HEAP_DESC;
pub type D3D12_QUERY_HEAP_TYPE = i32;
pub type D3D12_QUERY_HEAP_DESC = D3D12_QUERY_HEAP_DESC;
pub type D3D12_RESOURCE_BARRIER_TYPE = i32;
pub type D3D12_RESOURCE_BARRIER_FLAGS = i32;
pub type D3D12_RESOURCE_BARRIER = D3D12_RESOURCE_BARRIER;
pub type D3D12_RESOURCE_BARRIER_Anonymous = D3D12_RESOURCE_BARRIER_Anonymous;
pub type D3D12_RESOURCE_TRANSITION_BARRIER = D3D12_RESOURCE_TRANSITION_BARRIER;
pub type D3D12_RESOURCE_UAV_BARRIER = D3D12_RESOURCE_UAV_BARRIER;
pub type D3D12_RESOURCE_ALIASING_BARRIER = D3D12_RESOURCE_ALIASING_BARRIER;
pub type D3D12_RESOURCE_STATES = i32;
pub type D3D12_BLEND = i32;
pub type D3D12_BLEND_OP = i32;
pub type D3D12_LOGIC_OP = i32;
pub type D3D12_FILL_MODE = i32;
pub type D3D12_CULL_MODE = i32;
pub type D3D12_CONSERVATIVE_RASTERIZATION_MODE = i32;
pub type D3D12_DEPTH_WRITE_MASK = i32;
pub type D3D12_COMPARISON_FUNC = i32;
pub type D3D12_STENCIL_OP = i32;
pub type D3D12_RAYTRACING_GEOMETRY_FLAGS = i32;
pub type D3D12_RAYTRACING_GEOMETRY_TYPE = i32;
pub type D3D12_RAYTRACING_GEOMETRY_FLAGS = i32;
pub type D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE = i32;
pub type D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAGS = i32;
pub type D3D12_ELEMENTS_LAYOUT = i32;
pub type D3D12_STATE_OBJECT_TYPE = i32;
pub type D3D12_STATE_SUBOBJECT_TYPE = i32;
pub type D3D12_HIT_GROUP_TYPE = i32;
pub type D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BYTE_ALIGNMENT = u64;
pub type D3D12_SHADER_IDENTIFIER_SIZE_IN_BYTES = u32;
pub type D3D12_RAYTRACING_SHADER_TABLE_BYTE_ALIGNMENT = u64;
pub type D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT = u64;

// Windows types
pub type HANDLE = *mut std::ffi::c_void;
pub type HWND = *mut std::ffi::c_void;
pub type HMODULE = *mut std::ffi::c_void;
pub type ID3D12Device10 = *mut std::ffi::c_void;
pub type ID3D12Heap = *mut std::ffi::c_void;
pub type ID3D12Resource = *mut std::ffi::c_void;
pub type ID3D12CommandQueue = *mut std::ffi::c_void;
pub type ID3D12CommandAllocator = *mut std::ffi::c_void;
pub type ID3D12GraphicsCommandList7 = *mut std::ffi::c_void;
pub type ID3D12CommandList = *mut std::ffi::c_void;
pub type ID3D12DescriptorHeap = *mut std::ffi::c_void;
pub type ID3D12Fence = *mut std::ffi::c_void;
pub type ID3D12QueryHeap = *mut std::ffi::c_void;
pub type ID3D12StateObject = *mut std::ffi::c_void;
pub type ID3D12StateObjectProperties = *mut std::ffi::c_void;
pub type ID3D12PipelineState = *mut std::ffi::c_void;
pub type ID3D12CommandQueue = *mut std::ffi::c_void;
pub type ID3D12CommandList = *mut std::ffi::c_void;
pub type ID3D12DescriptorHeap = *mut std::ffi::c_void;
pub type ID3D12CommandAllocator = *mut std::ffi::c_void;
pub type ID3D12GraphicsCommandList7 = *mut std::ffi::c_void;
pub type ID3D12CommandList = *mut std::ffi::c_void;

// ===== D3D12_CPU_DESCRIPTOR_HANDLE and D3D12_GPU_DESCRIPTOR_HANDLE =====
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct D3D12_CPU_DESCRIPTOR_HANDLE {
    pub ptr: usize,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct D3D12_GPU_DESCRIPTOR_HANDLE {
    pub ptr: u64,
}

// ===== Windows API =====
pub type WAIT_OBJECT_0 = u32;
pub const WAIT_OBJECT_0: u32 = 0;
pub const INFINITE: u32 = 0xFFFFFFFF;

pub fn CreateEventW(lpEventAttributes: *mut std::ffi::c_void, bManualReset: bool, bInitialState: bool, lpName: *mut std::ffi::c_void) -> HANDLE {
    std::ptr::null_mut()
}

pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: u32) -> u32 {
    0
}

// Additional needed types
pub type ID3D12PipelineState = *mut std::ffi::c_void;
pub type ID3D12CommandQueue = *mut std::ffi::c_void;
pub type ID3D12CommandList = *mut std::ffi::c_void;
pub type ID3D12DescriptorHeap = *mut std::ffi::c_void;
pub type ID3D12CommandAllocator = *mut std::ffi::c_void;
pub type ID3D12GraphicsCommandList7 = *mut std::ffi::c_void;
pub type ID3D12CommandList = *mut std::ffi::c_void;
pub type ID3D12ShaderReflection = *mut std::ffi::c_void;
pub type D3D12_RESOURCE_BARRIER_TYPE = i32;
pub type D3D12_RESOURCE_BARRIER_FLAGS = i32;
pub type D3D12_RESOURCE_BARRIER = D3D12_RESOURCE_BARRIER;
pub type D3D12_RESOURCE_BARRIER_Anonymous = D3D12_RESOURCE_BARRIER_Anonymous;
pub type D3D12_RESOURCE_TRANSITION_BARRIER = D3D12_RESOURCE_TRANSITION_BARRIER;
pub type D3D12_RESOURCE_UAV_BARRIER = D3D12_RESOURCE_UAV_BARRIER;
pub type D3D12_RESOURCE_ALIASING_BARRIER = D3D12_RESOURCE_ALIASING_BARRIER;
pub type D3D12_RESOURCE_STATES = i32;
pub type D3D12_BLEND = i32;
pub type D3D12_BLEND_OP = i32;
pub type D3D12_LOGIC_OP = i32;
pub type D3D12_FILL_MODE = i32;
pub type D3D12_CULL_MODE = i32;
pub type D3D12_CONSERVATIVE_RASTERIZATION_MODE = i32;
pub type D3D12_DEPTH_WRITE_MASK = i32;
pub type D3D12_COMPARISON_FUNC = i32;
pub type D3D12_STENCIL_OP = i32;
pub type D3D12_RAYTRACING_GEOMETRY_FLAGS = i32;
pub type D3D12_RAYTRACING_GEOMETRY_TYPE = i32;
pub type D3D12_RAYTRACING_GEOMETRY_FLAGS = i32;
pub type D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE = i32;
pub type D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAGS = i32;
pub type D3D12_ELEMENTS_LAYOUT = i32;
pub type D3D12_STATE_OBJECT_TYPE = i32;
pub type D3D12_STATE_SUBOBJECT_TYPE = i32;
pub type D3D12_HIT_GROUP_TYPE = i32;
pub type D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BYTE_ALIGNMENT = u64;
pub type D3D12_SHADER_IDENTIFIER_SIZE_IN_BYTES = u32;
pub type D3D12_RAYTRACING_SHADER_TABLE_BYTE_ALIGNMENT = u64;
pub type D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT = u64;

// Windows types
pub type HANDLE = *mut std::ffi::c_void;
pub type HWND = *mut std::ffi::c_void;
pub type HMODULE = *mut std::ffi::c_void;

// Additional types
pub type D3D12_CPU_DESCRIPTOR_HANDLE = D3D12_CPU_DESCRIPTOR_HANDLE;
pub type D3D12_GPU_DESCRIPTOR_HANDLE = D3D12_GPU_DESCRIPTOR_HANDLE;
pub type D3D12_RESOURCE_STATES = i32;
pub type D3D12_BLEND = i32;
pub type D3D12_BLEND_OP = i32;
pub type D3D12_LOGIC_OP = i32;
pub type D3D12_FILL_MODE = i32;
pub type D3D12_CULL_MODE = i32;
pub type D3D12_CONSERVATIVE_RASTERIZATION_MODE = i32;
pub type D3D12_DEPTH_WRITE_MASK = i32;
pub type D3D12_COMPARISON_FUNC = i32;
pub type D3D12_STENCIL_OP = i32;
pub type D3D12_RAYTRACING_GEOMETRY_FLAGS = i32;
pub type D3D12_RAYTRACING_GEOMETRY_TYPE = i32;
pub type D3D12_RAYTRACING_GEOMETRY_FLAGS = i32;
pub type D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE = i32;
pub type D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAGS = i32;
pub type D3D12_ELEMENTS_LAYOUT = i32;
pub type D3D12_STATE_OBJECT_TYPE = i32;
pub type D3D12_STATE_SUBOBJECT_TYPE = i32;
pub type D3D12_HIT_GROUP_TYPE = i32;
pub type D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BYTE_ALIGNMENT = u64;
pub type D3D12_SHADER_IDENTIFIER_SIZE_IN_BYTES = u32;
pub type D3D12_RAYTRACING_SHADER_TABLE_BYTE_ALIGNMENT = u64;
pub type D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT = u64;

// Windows API
pub type ID3D12PipelineState = *mut std::ffi::c_void;
pub type ID3D12CommandQueue = *mut std::ffi::c_void;
pub type ID3D12CommandList = *mut std::ffi::c_void;
pub type ID3D12DescriptorHeap = *mut std::ffi::c_void;
pub type ID3D12CommandAllocator = *mut std::ffi::c_void;
pub type ID3D12GraphicsCommandList7 = *mut std::ffi::c_void;
pub type ID3D12CommandList = *mut std::ffi::c_void;
pub type ID3D12ShaderReflection = *mut std::ffi::c_void;

// More type aliases
pub type D3D12_RESOURCE_BARRIER_TYPE = i32;
pub type D3D12_RESOURCE_BARRIER_FLAGS = i32;
pub type D3D12_RESOURCE_BARRIER = D3D12_RESOURCE_BARRIER;
pub type D3D12_RESOURCE_BARRIER_Anonymous = D3D12_RESOURCE_BARRIER_Anonymous;
pub type D3D12_RESOURCE_TRANSITION_BARRIER = D3D12_RESOURCE_TRANSITION_BARRIER;
pub type D3D12_RESOURCE_UAV_BARRIER = D3D12_RESOURCE_UAV_BARRIER;
pub type D3D12_RESOURCE_ALIASING_BARRIER = D3D12_RESOURCE_ALIASING_BARRIER;

// GPU virtual address types
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct D3D12_GPU_VIRTUAL_ADDRESS_AND_STRIDE {
    pub StartAddress: u64,
    pub StrideInBytes: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct D3D12_GPU_VIRTUAL_ADDRESS_RANGE {
    pub StartAddress: u64,
    pub SizeInBytes: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE {
    pub StartAddress: u64,
    pub SizeInBytes: u64,
    pub StrideInBytes: u64,
}

// Additional structs
#[derive(Debug, Clone, Copy, Default)]
pub struct D3D12_RESOURCE_BARRIER {
    pub Type: D3D12_RESOURCE_BARRIER_TYPE,
    pub Flags: D3D12_RESOURCE_BARRIER_FLAGS,
    pub Anonymous: D3D12_RESOURCE_BARRIER_Anonymous,
}

#[derive(Debug, Clone, Copy, Default)]
pub union D3D12_RESOURCE_BARRIER_Anonymous {
    pub Transition: D3D12_RESOURCE_TRANSITION_BARRIER,
    pub UAV: D3D12_RESOURCE_UAV_BARRIER,
    pub Aliasing: D3D12_RESOURCE_ALIASING_BARRIER,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct D3D12_RESOURCE_TRANSITION_BARRIER {
    pub pResource: Option<ID3D12Resource>,
    pub StateBefore: D3D12_RESOURCE_STATES,
    pub StateAfter: D3D12_RESOURCE_STATES,
    pub Subresource: u32,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct D3D12_RESOURCE_UAV_BARRIER {
    pub pResource: Option<ID3D12Resource>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct D3D12_RESOURCE_ALIASING_BARRIER {
    pub pResourceBefore: Option<ID3D12Resource>,
    pub pResourceAfter: Option<ID3D12Resource>,
}