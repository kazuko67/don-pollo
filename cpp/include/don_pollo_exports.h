#pragma once

// Don Pollo - Unified C++ DLL exports for Rust FFI
// Compatible with VODKA, LarpCity, larp-amd, MFG-Unlocker architectures

#include <cstdint>
#include <cstddef>

#ifdef DONPOLLO_EXPORTS
#define DONPOLLO_API __declspec(dllexport)
#else
#define DONPOLLO_API __declspec(dllimport)
#endif

#ifdef __cplusplus
extern "C" {
#endif

// ============================================================================
// Initialization / Shutdown
// ============================================================================

// Initialize the DLL - called from Rust on DLL_PROCESS_ATTACH
DONPOLLO_API bool DonPollo_Initialize(void* hModule);

// Shutdown the DLL - called from Rust on DLL_PROCESS_DETACH
DONPOLLO_API void DonPollo_Shutdown();

// Get version string
DONPOLLO_API const char* DonPollo_GetVersion();

// True once the hook worker thread finished installing every detour
DONPOLLO_API bool DonPollo_IsReady();

// ============================================================================
// D3D12 Hook Management
// ============================================================================

// Enable/disable specific hooks
DONPOLLO_API void DonPollo_SetHookEnabled(const char* hookName, bool enabled);
DONPOLLO_API bool DonPollo_IsHookEnabled(const char* hookName);

// Hook names:
// "present"          - IDXGISwapChain::Present
// "execute_cmdlists" - ID3D12CommandQueue::ExecuteCommandLists
// "draw_instanced"   - ID3D12GraphicsCommandList::DrawInstanced
// "draw_indexed"     - ID3D12GraphicsCommandList::DrawIndexedInstanced
// "dispatch"         - ID3D12GraphicsCommandList::Dispatch
// "copy_buffer"      - ID3D12GraphicsCommandList::CopyBufferRegion
// "copy_texture"     - ID3D12GraphicsCommandList::CopyTextureRegion
// "resource_barrier" - ID3D12GraphicsCommandList::ResourceBarrier

// ============================================================================
// Configuration (called from launcher UI)
// ============================================================================

DONPOLLO_API void DonPollo_SetResolution(uint32_t width, uint32_t height);
DONPOLLO_API void DonPollo_SetUpscaler(const char* upscaler);      // "dlss", "fsr", "xess", "auto"
DONPOLLO_API void DonPollo_SetFrameGeneration(const char* mode);    // "off", "2x", "3x", "4x"
DONPOLLO_API void DonPollo_SetReflex(bool enabled);
DONPOLLO_API void DonPollo_SetHDR(bool enabled);
DONPOLLO_API void DonPollo_SetUltrawide(bool enabled);

// ============================================================================
// VRAM Management (LiveSlab from VODKA-RDNA)
// ============================================================================

DONPOLLO_API void* DonPollo_VRAM_Alloc(size_t size, size_t alignment, uint32_t heapFlags);
DONPOLLO_API void DonPollo_VRAM_Free(void* ptr);
DONPOLLO_API void DonPollo_VRAM_GetStats(uint64_t* used, uint64_t* free, uint64_t* total);

// ============================================================================
// Pipeline Cache
// ============================================================================

DONPOLLO_API bool DonPollo_PipelineCache_Load(const char* path);
DONPOLLO_API bool DonPollo_PipelineCache_Save(const char* path);
DONPOLLO_API void DonPollo_PipelineCache_Clear();

// ============================================================================
// Frame Generation (DLSS-FG, FSR-FG, XeSS-FG via MFG-Unlocker patterns)
// ============================================================================

DONPOLLO_API bool DonPollo_FG_Initialize(const char* fgType); // "dlss", "fsr", "xess"
DONPOLLO_API void DonPollo_FG_Shutdown();
DONPOLLO_API void DonPollo_FG_SetMode(uint32_t mode); // 1=2x, 2=3x, 3=4x

// ============================================================================
// Logging / Diagnostics
// ============================================================================

typedef void (*DonPolloLogCallback)(int level, const char* message);
DONPOLLO_API void DonPollo_SetLogCallback(DonPolloLogCallback callback);

// ============================================================================
// Live telemetry and feature status (F9/F10 overlay + diagnostics)
// ============================================================================

typedef struct DonPolloTelemetry {
    uint32_t fps;
    float p50_ms;
    float p99_ms;
    uint64_t presents;
    uint64_t draws;
    uint64_t dispatches;
    uint64_t vram_used;
    uint64_t vram_budget;
    uint64_t process_ram_mb;
    uint64_t process_commit_mb;
    uint64_t system_ram_free_mb;
    uint64_t system_commit_free_mb;
    int frame_warp_state;
    int neural_state;
    int fg_state;
    int backend_count;
} DonPolloTelemetry;

DONPOLLO_API void DonPollo_GetTelemetry(DonPolloTelemetry* out);
DONPOLLO_API void DonPollo_GetFeatureStatus(char* out, size_t capacity);

#ifdef __cplusplus
}
#endif