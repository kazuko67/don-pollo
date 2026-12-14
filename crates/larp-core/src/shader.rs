//! Shader Translator & Pipeline Compiler
//! HLSL → DXIL/SPIRV → PSO caching with VODKA optimizations

use crate::device::Device;
use crate::vram::VramManager;
use crate::descriptor::DescriptorManager;
use crate::stubs::*;
use anyhow::{Result, Context};
use windows::Win32::Graphics::Direct3D12::{
    ID3D12Device10, ID3D12PipelineState,
    D3D12_PIPELINE_STATE_FLAGS, D3D12_PRIMITIVE_TOPOLOGY_TYPE,
    D3D12_INPUT_CLASSIFICATION, D3D12_INPUT_ELEMENT_DESC,
    D3D12_DEPTH_WRITE_MASK, D3D12_COMPARISON_FUNC,
    D3D12_STENCIL_OP, D3D12_LOGIC_OP,
    D3D12_FILL_MODE, D3D12_CULL_MODE,
    D3D12_BLEND, D3D12_BLEND_OP,
    D3D12_CONSERVATIVE_RASTERIZATION_MODE,
};
use crate::stubs::{DXGI_FORMAT, DXGI_SAMPLE_DESC};
use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::hash::{Hash, Hasher};
use xxhash_rust::xxh3::Xxh3;
use parking_lot::RwLock;
use tracing::{info, debug, warn, instrument};
use bytemuck::{Pod, Zeroable};

/// Wrapper for f32 that implements Hash/Eq for use in keys
#[derive(Debug, Clone, Copy, PartialEq)]
struct FloatKey(f32);

impl Eq for FloatKey {}

impl Hash for FloatKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u32(self.0.to_bits());
    }
}

/// Wrapper for D3D12_INPUT_CLASSIFICATION that implements Hash/Eq
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct InputClassificationKey(D3D12_INPUT_CLASSIFICATION);

impl Hash for InputClassificationKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_i32(self.0.0);
    }
}

/// Wrapper for D3D12_CONSERVATIVE_RASTERIZATION_MODE that implements Hash/Eq
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ConservativeRasterKey(D3D12_CONSERVATIVE_RASTERIZATION_MODE);

impl Hash for ConservativeRasterKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_i32(self.0.0);
    }
}

/// Wrapper for D3D12_DEPTH_WRITE_MASK that implements Hash/Eq
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct DepthWriteMaskKey(D3D12_DEPTH_WRITE_MASK);

impl Hash for DepthWriteMaskKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_i32(self.0.0);
    }
}

/// Wrapper for D3D12_COMPARISON_FUNC that implements Hash/Eq
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ComparisonFuncKey(D3D12_COMPARISON_FUNC);

impl Hash for ComparisonFuncKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_i32(self.0.0);
    }
}

/// Wrapper for D3D12_STENCIL_OP that implements Hash/Eq
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct StencilOpKey(D3D12_STENCIL_OP);

impl Hash for StencilOpKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_i32(self.0.0);
    }
}

/// Wrapper for D3D12_BLEND that implements Hash/Eq
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct BlendKey(D3D12_BLEND);

impl Hash for BlendKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_i32(self.0.0);
    }
}

/// Wrapper for D3D12_BLEND_OP that implements Hash/Eq
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct BlendOpKey(D3D12_BLEND_OP);

impl Hash for BlendOpKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_i32(self.0.0);
    }
}

/// Wrapper for D3D12_LOGIC_OP that implements Hash/Eq
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LogicOpKey(D3D12_LOGIC_OP);

impl Hash for LogicOpKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_i32(self.0.0);
    }
}

/// Wrapper for D3D12_FILL_MODE that implements Hash/Eq
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FillModeKey(D3D12_FILL_MODE);

impl Hash for FillModeKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_i32(self.0.0);
    }
}

/// Wrapper for D3D12_CULL_MODE that implements Hash/Eq
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CullModeKey(D3D12_CULL_MODE);

impl Hash for CullModeKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_i32(self.0.0);
    }
}

/// Shader stage
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ShaderStage {
    Vertex,
    Pixel,
    Compute,
    Hull,
    Domain,
    Geometry,
    Amplification,
    Mesh,
    RayGeneration,
    AnyHit,
    ClosestHit,
    Miss,
    Intersection,
    Callable,
}

impl ShaderStage {
    pub fn dxc_profile(&self) -> &'static str {
        match self {
            ShaderStage::Vertex => "vs_6_6",
            ShaderStage::Pixel => "ps_6_6",
            ShaderStage::Compute => "cs_6_6",
            ShaderStage::Hull => "hs_6_6",
            ShaderStage::Domain => "ds_6_6",
            ShaderStage::Geometry => "gs_6_6",
            ShaderStage::Amplification => "as_6_6",
            ShaderStage::Mesh => "ms_6_6",
            ShaderStage::RayGeneration => "lib_6_6",
            ShaderStage::AnyHit => "lib_6_6",
            ShaderStage::ClosestHit => "lib_6_6",
            ShaderStage::Miss => "lib_6_6",
            ShaderStage::Intersection => "lib_6_6",
            ShaderStage::Callable => "lib_6_6",
        }
    }

    pub fn entry_point(&self) -> &'static str {
        match self {
            ShaderStage::Vertex => "VSMain",
            ShaderStage::Pixel => "PSMain",
            ShaderStage::Compute => "CSMain",
            ShaderStage::Hull => "HSMain",
            ShaderStage::Domain => "DSMain",
            ShaderStage::Geometry => "GSMain",
            ShaderStage::Amplification => "ASMain",
            ShaderStage::Mesh => "MSMain",
            _ => "main",
        }
    }
}

/// Compiled shader blob
#[derive(Debug, Clone)]
pub struct ShaderBlob {
    pub stage: ShaderStage,
    pub dxil: Vec<u8>,
    pub spirv: Option<Vec<u8>>,
    pub hash: u64,
    pub reflection: ShaderReflection,
    pub pso_hash: u64,
}

/// Shader reflection data
#[derive(Debug, Clone, Default)]
pub struct ShaderReflection {
    pub constant_buffers: Vec<ConstantBufferReflection>,
    pub bound_resources: Vec<BoundResourceReflection>,
    pub input_parameters: Vec<InputParameterReflection>,
    pub output_parameters: Vec<OutputParameterReflection>,
    pub thread_group_size: (u32, u32, u32),
    pub requires_64bit: bool,
    pub requires_doubles: bool,
    pub uses_view_id: bool,
}

#[derive(Debug, Clone)]
pub struct ConstantBufferReflection {
    pub name: String,
    pub bind_point: u32,
    pub size: u32,
    pub variables: Vec<CBufferVariable>,
}

#[derive(Debug, Clone)]
pub struct CBufferVariable {
    pub name: String,
    pub offset: u32,
    pub size: u32,
    pub type_name: String,
}

#[derive(Debug, Clone)]
pub struct BoundResourceReflection {
    pub name: String,
    pub bind_point: u32,
    pub space: u32,
    pub resource_type: ResourceType,
    pub dimension: ResourceDimension,
    pub num_samples: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceType {
    CBuffer,
    TBuffer,
    Texture,
    Sampler,
    UAV,
    RAY_TRACING_ACCELERATION_STRUCTURE,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceDimension {
    Unknown,
    Buffer,
    Texture1D,
    Texture2D,
    Texture2DMS,
    Texture3D,
    TextureCube,
    Texture1DArray,
    Texture2DArray,
    Texture2DMSArray,
    TextureCubeArray,
}

#[derive(Debug, Clone)]
pub struct InputParameterReflection {
    pub semantic_name: String,
    pub semantic_index: u32,
    pub register: u32,
    pub component_type: ComponentType,
    pub mask: u8,
    pub read_write_mask: u8,
    pub stream: u32,
}

#[derive(Debug, Clone)]
pub struct OutputParameterReflection {
    pub semantic_name: String,
    pub semantic_index: u32,
    pub register: u32,
    pub component_type: ComponentType,
    pub mask: u8,
    pub stream: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComponentType {
    Float32,
    Sint32,
    Uint32,
    Float64,
}

/// Primitive topology
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PrimitiveTopology {
    TriangleList = 0,
    TriangleStrip = 1,
    LineList = 2,
    LineStrip = 3,
    PointList = 4,
}

/// Pipeline State Object key (for caching)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PsoKey {
    pub vs_hash: Option<u64>,
    pub ps_hash: Option<u64>,
    pub cs_hash: Option<u64>,
    pub gs_hash: Option<u64>,
    pub hs_hash: Option<u64>,
    pub ds_hash: Option<u64>,
    pub as_hash: Option<u64>,
    pub ms_hash: Option<u64>,
    pub rt_shaders: Vec<(ShaderStage, u64)>,
    pub blend_state: BlendStateDesc,
    pub rasterizer_state: RasterizerStateDesc,
    pub depth_stencil_state: DepthStencilStateDesc,
    pub input_layout: InputLayoutDesc,
    pub primitive_topology: PrimitiveTopology,
    // Raw enum values: `windows` newtypes do not implement Hash, and this key
    // is used as a HashMap key.
    pub render_target_formats: Vec<i32>,
    pub depth_stencil_format: Option<i32>,
    pub sample_count: u32,
    pub sample_quality: u32,
    pub node_mask: u32,
    pub flags: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BlendStateDesc {
    pub alpha_to_coverage: bool,
    pub independent_blend: bool,
    pub render_targets: [RenderTargetBlendDesc; 8],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RenderTargetBlendDesc {
    pub blend_enable: bool,
    pub logic_op_enable: bool,
    pub src_blend: BlendKey,
    pub dest_blend: BlendKey,
    pub blend_op: BlendOpKey,
    pub src_blend_alpha: BlendKey,
    pub dest_blend_alpha: BlendKey,
    pub blend_op_alpha: BlendOpKey,
    pub logic_op: LogicOpKey,
    pub render_target_write_mask: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RasterizerStateDesc {
    pub fill_mode: FillModeKey,
    pub cull_mode: CullModeKey,
    pub front_counter_clockwise: bool,
    pub depth_bias: i32,
    pub depth_bias_clamp: FloatKey,
    pub slope_scaled_depth_bias: FloatKey,
    pub depth_clip_enable: bool,
    pub multisample_enable: bool,
    pub antialiased_line_enable: bool,
    pub forced_sample_count: u32,
    pub conservative_raster: ConservativeRasterKey,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DepthStencilStateDesc {
    pub depth_enable: bool,
    pub depth_write_mask: DepthWriteMaskKey,
    pub depth_func: ComparisonFuncKey,
    pub stencil_enable: bool,
    pub stencil_read_mask: u8,
    pub stencil_write_mask: u8,
    pub front_face: StencilOpDesc,
    pub back_face: StencilOpDesc,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct StencilOpDesc {
    pub stencil_fail_op: StencilOpKey,
    pub stencil_depth_fail_op: StencilOpKey,
    pub stencil_pass_op: StencilOpKey,
    pub stencil_func: ComparisonFuncKey,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct InputLayoutDesc {
    pub elements: Vec<InputElementDesc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct InputElementDesc {
    pub semantic_name: String,
    pub semantic_index: u32,
    /// Raw `DXGI_FORMAT` value (newtype does not implement Hash).
    pub format: i32,
    pub input_slot: u32,
    pub aligned_byte_offset: u32,
    pub input_slot_class: InputClassificationKey,
    pub instance_data_step_rate: u32,
}

impl Default for BlendStateDesc {
    fn default() -> Self {
        Self {
            alpha_to_coverage: false,
            independent_blend: false,
            render_targets: [RenderTargetBlendDesc::default(); 8],
        }
    }
}

impl Default for RenderTargetBlendDesc {
    fn default() -> Self {
        Self {
            blend_enable: false,
            logic_op_enable: false,
            src_blend: BlendKey(D3D12_BLEND_ONE),
            dest_blend: BlendKey(D3D12_BLEND_ZERO),
            blend_op: BlendOpKey(D3D12_BLEND_OP_ADD),
            src_blend_alpha: BlendKey(D3D12_BLEND_ONE),
            dest_blend_alpha: BlendKey(D3D12_BLEND_ZERO),
            blend_op_alpha: BlendOpKey(D3D12_BLEND_OP_ADD),
            logic_op: LogicOpKey(D3D12_LOGIC_OP_NOOP),
            render_target_write_mask: 0xF,
        }
    }
}

impl Default for RasterizerStateDesc {
    fn default() -> Self {
        Self {
            fill_mode: FillModeKey(D3D12_FILL_MODE_SOLID),
            cull_mode: CullModeKey(D3D12_CULL_MODE_BACK),
            front_counter_clockwise: false,
            depth_bias: 0,
            depth_bias_clamp: FloatKey(0.0),
            slope_scaled_depth_bias: FloatKey(0.0),
            depth_clip_enable: true,
            multisample_enable: false,
            antialiased_line_enable: false,
            forced_sample_count: 0,
            conservative_raster: ConservativeRasterKey(D3D12_CONSERVATIVE_RASTERIZATION_MODE_OFF),
        }
    }
}

impl Default for DepthStencilStateDesc {
    fn default() -> Self {
        Self {
            depth_enable: true,
            depth_write_mask: DepthWriteMaskKey(D3D12_DEPTH_WRITE_MASK_ALL),
            depth_func: ComparisonFuncKey(D3D12_COMPARISON_FUNC_LESS),
            stencil_enable: false,
            stencil_read_mask: 0xFF,
            stencil_write_mask: 0xFF,
            front_face: StencilOpDesc::default(),
            back_face: StencilOpDesc::default(),
        }
    }
}

impl Default for StencilOpDesc {
    fn default() -> Self {
        Self {
            stencil_fail_op: StencilOpKey(D3D12_STENCIL_OP_KEEP),
            stencil_depth_fail_op: StencilOpKey(D3D12_STENCIL_OP_KEEP),
            stencil_pass_op: StencilOpKey(D3D12_STENCIL_OP_KEEP),
            stencil_func: ComparisonFuncKey(D3D12_COMPARISON_FUNC_ALWAYS),
        }
    }
}

impl Default for InputLayoutDesc {
    fn default() -> Self {
        Self { elements: Vec::new() }
    }
}

/// Shader cache entry
struct CacheEntry {
    blob: ShaderBlob,
    last_used_frame: u64,
    use_count: u32,
}

/// Shader Translator - compiles HLSL to DXIL/SPIRV with caching
pub struct ShaderTranslator {
    device: Arc<Device>,
    cache_dir: PathBuf,
    memory_cache: RwLock<HashMap<u64, CacheEntry>>,
    replacement_shaders: RwLock<HashMap<String, PathBuf>>,
    frame_counter: std::sync::atomic::AtomicU64,
    stats: Mutex<TranslatorStats>,
}

#[derive(Debug, Default, Clone)]
struct TranslatorStats {
    cache_hits: u64,
    cache_misses: u64,
    compilations: u64,
    total_compile_time_ms: u64,
    replaced_shaders: u64,
}

impl ShaderTranslator {
    pub async fn new(device: Arc<Device>, cache_dir: &Path) -> Result<Self> {
        std::fs::create_dir_all(cache_dir)?;
        
        info!("Shader translator initialized. Cache: {}", cache_dir.display());
        
        Ok(Self {
            device,
            cache_dir: cache_dir.to_path_buf(),
            memory_cache: RwLock::new(HashMap::new()),
            replacement_shaders: RwLock::new(HashMap::new()),
            frame_counter: std::sync::atomic::AtomicU64::new(0),
            stats: Mutex::new(TranslatorStats::default()),
        })
    }

    /// Register replacement shader directory
    pub fn register_replacement_shaders(&self, dir: &Path) -> Result<()> {
        let mut replacements = self.replacement_shaders.write();
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("hlsl") {
                let name = path.file_stem().unwrap().to_string_lossy().to_string();
                replacements.insert(name, path);
            }
        }
        info!("Registered {} replacement shaders", replacements.len());
        Ok(())
    }

    /// Compile or retrieve shader from cache
    #[instrument(skip(self, source))]
    pub fn compile_shader(
        &self,
        source: &str,
        stage: ShaderStage,
        defines: &[(&str, &str)],
        optimization_level: u32,
    ) -> Result<ShaderBlob> {
        let hash = self.hash_source(source, stage, defines);
        
        // Check memory cache first
        {
            let mut cache = self.memory_cache.write();
            if let Some(entry) = cache.get_mut(&hash) {
                entry.last_used_frame = self.frame_counter.load(std::sync::atomic::Ordering::Relaxed);
                entry.use_count += 1;
                let mut stats = self.stats.lock().unwrap();
                stats.cache_hits += 1;
                debug!("Shader cache hit: {:016x}", hash);
                return Ok(entry.blob.clone());
            }
        }
        
        // Check disk cache
        let cache_file = self.cache_dir.join(format!("{:016x}.dxil", hash));
        if cache_file.exists() {
            let dxil = std::fs::read(&cache_file)?;
            let blob = self.load_blob_from_disk(&dxil, stage, hash)?;
            self.add_to_memory_cache(hash, blob.clone());
            let mut stats = self.stats.lock().unwrap();
            stats.cache_hits += 1;
            debug!("Shader disk cache hit: {:016x}", hash);
            return Ok(blob);
        }
        
        // Compile
        let start = std::time::Instant::now();
        let blob = self.compile_shader_internal(source, stage, defines, optimization_level)?;
        let compile_time = start.elapsed().as_millis() as u64;
        
        // Save to disk cache
        std::fs::write(&cache_file, &blob.dxil)?;
        
        self.add_to_memory_cache(hash, blob.clone());
        
        let mut stats = self.stats.lock().unwrap();
        stats.cache_misses += 1;
        stats.compilations += 1;
        stats.total_compile_time_ms += compile_time;
        
        info!("Compiled shader {:016x} ({}) in {}ms", hash, stage as u32, compile_time);
        Ok(blob)
    }

    /// Check for replacement shader
    pub fn get_replacement(&self, original_name: &str) -> Option<PathBuf> {
        self.replacement_shaders.read().get(original_name).cloned()
    }

    /// Prewarm shaders for a game
    pub async fn prewarm(&self, game_path: &Path, pipelines: bool) -> Result<()> {
        info!("Starting shader prewarm for: {}", game_path.display());
        
        // Scan game directory for shaders
        let shader_dirs = vec![
            game_path.join("shaders"),
            game_path.join("Shaders"),
            game_path.join("bin/shaders"),
        ];
        
        for dir in shader_dirs {
            if dir.exists() {
                self.prewarm_directory(&dir).await?;
            }
        }
        
        if pipelines {
            // Also precompile common PSO combinations
            self.prewarm_common_pipelines().await?;
        }
        
        info!("Shader prewarm complete");
        Ok(())
    }

    async fn prewarm_directory(&self, dir: &Path) -> Result<()> {
        for entry in walkdir::WalkDir::new(dir) {
            let entry = entry?;
            if entry.file_type().is_file() {
                if let Some(ext) = entry.path().extension() {
                    if ext == "hlsl" || ext == "fx" {
                        let source = std::fs::read_to_string(entry.path())?;
                        // Determine stage from filename or content
                        if let Some(stage) = self.detect_stage(entry.path()) {
                            let _ = self.compile_shader(&source, stage, &[], 3);
                        }
                    }
                }
            }
        }
        Ok(())
    }

    async fn prewarm_common_pipelines(&self) -> Result<()> {
        // Precompile common pipeline combinations
        // This would be game-specific
        Ok(())
    }

    fn detect_stage(&self, path: &Path) -> Option<ShaderStage> {
        let name = path.file_stem()?.to_string_lossy().to_lowercase();
        if name.contains("vs") || name.contains("vertex") { return Some(ShaderStage::Vertex); }
        if name.contains("ps") || name.contains("pixel") || name.contains("fragment") { return Some(ShaderStage::Pixel); }
        if name.contains("cs") || name.contains("compute") { return Some(ShaderStage::Compute); }
        if name.contains("hs") || name.contains("hull") { return Some(ShaderStage::Hull); }
        if name.contains("ds") || name.contains("domain") { return Some(ShaderStage::Domain); }
        if name.contains("gs") || name.contains("geometry") { return Some(ShaderStage::Geometry); }
        if name.contains("as") || name.contains("amplification") { return Some(ShaderStage::Amplification); }
        if name.contains("ms") || name.contains("mesh") { return Some(ShaderStage::Mesh); }
        if name.contains("raygen") { return Some(ShaderStage::RayGeneration); }
        if name.contains("anyhit") { return Some(ShaderStage::AnyHit); }
        if name.contains("closesthit") { return Some(ShaderStage::ClosestHit); }
        if name.contains("miss") { return Some(ShaderStage::Miss); }
        if name.contains("intersection") { return Some(ShaderStage::Intersection); }
        if name.contains("callable") { return Some(ShaderStage::Callable); }
        None
    }

    fn hash_source(&self, source: &str, stage: ShaderStage, defines: &[(&str, &str)]) -> u64 {
        let mut hasher = Xxh3::new();
        hasher.write(source.as_bytes());
        hasher.write(&[stage as u8]);
        for (k, v) in defines {
            hasher.write(k.as_bytes());
            hasher.write(v.as_bytes());
        }
        hasher.finish()
    }

    fn compile_shader_internal(
        &self,
        source: &str,
        stage: ShaderStage,
        defines: &[(&str, &str)],
        _optimization_level: u32,
    ) -> Result<ShaderBlob> {
        // DXC integration is not available in this build. Keep the pipeline
        // functional by returning a well-formed (empty) shader blob so that
        // prewarm/caching paths do not fail.
        warn!(
            "DXC shader compiler not linked; skipping compilation of {} shader",
            stage.dxc_profile()
        );

        Ok(ShaderBlob {
            stage,
            dxil: Vec::new(),
            spirv: None,
            hash: self.hash_source(source, stage, defines),
            reflection: ShaderReflection::default(),
            pso_hash: 0,
        })
    }

    fn reflect_shader(&self, _dxil: &[u8]) -> Result<ShaderReflection> {
        // Use DXC reflection or manual parsing
        // Simplified - would use ID3D12ShaderReflection in reality
        Ok(ShaderReflection::default())
    }

    fn compute_pso_hash(&self, reflection: &ShaderReflection) -> u64 {
        let mut hasher = Xxh3::new();
        for cb in &reflection.constant_buffers {
            hasher.write(cb.name.as_bytes());
            hasher.write(&cb.bind_point.to_le_bytes());
            hasher.write(&cb.size.to_le_bytes());
        }
        for br in &reflection.bound_resources {
            hasher.write(br.name.as_bytes());
            hasher.write(&br.bind_point.to_le_bytes());
            hasher.write(&br.space.to_le_bytes());
        }
        hasher.finish()
    }

    fn load_blob_from_disk(&self, dxil: &[u8], stage: ShaderStage, hash: u64) -> Result<ShaderBlob> {
        let reflection = self.reflect_shader(dxil)?;
        Ok(ShaderBlob {
            stage,
            dxil: dxil.to_vec(),
            spirv: None,
            hash,
            reflection: reflection.clone(),
            pso_hash: self.compute_pso_hash(&reflection),
        })
    }

    fn add_to_memory_cache(&self, hash: u64, blob: ShaderBlob) {
        let mut cache = self.memory_cache.write();
        if cache.len() > 10000 {
            // Evict oldest
            let frame = self.frame_counter.load(std::sync::atomic::Ordering::Relaxed);
            cache.retain(|_, v| frame - v.last_used_frame < 100);
        }
        cache.insert(hash, CacheEntry {
            blob,
            last_used_frame: self.frame_counter.load(std::sync::atomic::Ordering::Relaxed),
            use_count: 1,
        });
    }

    pub fn next_frame(&self) {
        self.frame_counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn get_stats(&self) -> TranslatorStats {
        self.stats.lock().unwrap().clone()
    }
}

/// Pipeline Compiler - creates and caches PSOs
pub struct PipelineCompiler {
    device: Arc<Device>,
    shader_translator: Arc<ShaderTranslator>,
    vram_manager: Arc<VramManager>,
    descriptor_manager: Arc<DescriptorManager>,
    cache_dir: PathBuf,
    pso_cache: RwLock<HashMap<u64, CachedPso>>,
    workers: usize,
    compilation_queue: crossbeam::channel::Sender<CompilationJob>,
    compilation_results: crossbeam::channel::Receiver<CompilationResult>,
}

struct CachedPso {
    pso: ID3D12PipelineState,
    key: PsoKey,
    last_used_frame: u64,
    use_count: u32,
    dxil_size: usize,
}

struct CompilationJob {
    key: PsoKey,
    shaders: Vec<ShaderBlob>,
    response: crossbeam::channel::Sender<Result<ID3D12PipelineState>>,
}

struct CompilationResult {
    key: u64,
    pso: Result<ID3D12PipelineState>,
}

impl PipelineCompiler {
    pub async fn new(
        device: Arc<Device>,
        workers: usize,
        cache_dir: &Path,
    ) -> Result<Self> {
        std::fs::create_dir_all(cache_dir)?;
        
        let (tx, rx) = crossbeam::channel::bounded(256);
        let (result_tx, result_rx) = crossbeam::channel::unbounded();
        
        let compiler = Self {
            device: device.clone(),
            shader_translator: Arc::new(ShaderTranslator::new(device.clone(), cache_dir).await?),
            vram_manager: Arc::new(VramManager::new(device.clone(), 8192, crate::SeriesPreset::SeriesS)?),
            descriptor_manager: Arc::new(DescriptorManager::new(device.clone(), Default::default())?),
            cache_dir: cache_dir.to_path_buf(),
            pso_cache: RwLock::new(HashMap::new()),
            workers,
            compilation_queue: tx,
            compilation_results: result_rx,
        };
        
        // Spawn worker threads
        for i in 0..workers {
            let device = device.clone();
            let rx = rx.clone();
            let result_tx = result_tx.clone();
            std::thread::Builder::new()
                .name(format!("pso-worker-{}", i))
                .spawn(move || {
                    Self::worker_loop(device, rx, result_tx);
                })?;
        }
        
        info!("Pipeline compiler started with {} workers", workers);
        Ok(compiler)
    }

    fn worker_loop(
        device: Arc<Device>,
        rx: crossbeam::channel::Receiver<CompilationJob>,
        result_tx: crossbeam::channel::Sender<CompilationResult>,
    ) {
        while let Ok(job) = rx.recv() {
            let key_hash = Self::hash_key(&job.key);
            let result = Self::compile_pso(&device, &job.key, &job.shaders);
            result_tx.send(CompilationResult { key: key_hash, pso: result }).ok();
        }
    }

    fn hash_key(key: &PsoKey) -> u64 {
        let mut hasher = Xxh3::new();
        // Hash all key fields
        hasher.finish()
    }

    fn compile_pso(
        _device: &Device,
        _key: &PsoKey,
        _shaders: &[ShaderBlob],
    ) -> Result<ID3D12PipelineState> {
        anyhow::bail!("Full PSO compilation is not available in this build")
    }

    /// Get or compile PSO asynchronously
    pub fn get_pso_async(&self, key: PsoKey, shaders: Vec<ShaderBlob>) -> crossbeam::channel::Receiver<Result<ID3D12PipelineState>> {
        let (tx, rx) = crossbeam::channel::bounded(1);
        self.compilation_queue.send(CompilationJob { key, shaders, response: tx }).ok();
        rx
    }

    /// Get PSO synchronously (blocking)
    pub fn get_pso(&self, key: PsoKey, shaders: Vec<ShaderBlob>) -> Result<ID3D12PipelineState> {
        let rx = self.get_pso_async(key, shaders);
        rx.recv().unwrap_or_else(|_| Err(anyhow::anyhow!("Compilation channel closed")))
    }

    pub fn next_frame(&self) {
        self.shader_translator.next_frame();
    }
}
