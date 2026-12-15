// Don Pollo - Real D3D12/DXGI hook layer
// Hooks are installed with MinHook on DXGI/D3D12 objects captured at runtime.
#pragma once

#include <cstdint>
#include <cstddef>

namespace donpollo {

// Lifecycle
bool Initialize(void* hModule);
void Shutdown();
const char* Version();
bool IsReady();

// Hook switches
void SetHookEnabled(const char* hookName, bool enabled);
bool IsHookEnabled(const char* hookName);

// Configuration (also read from LARP_* / DONPOLLO_* environment variables)
void SetResolution(uint32_t width, uint32_t height);
void SetUpscaler(const char* upscaler);
void SetFrameGeneration(const char* mode);
void SetReflex(bool enabled);
void SetHDR(bool enabled);
void SetUltrawide(bool enabled);

// VRAM management backed by the captured ID3D12Device
void* VramAlloc(size_t size, size_t alignment, uint32_t heapFlags);
void VramFree(void* ptr);
void VramGetStats(uint64_t* used, uint64_t* free, uint64_t* total);

// D3D12 pipeline library cache
bool PipelineCacheLoad(const char* path);
bool PipelineCacheSave(const char* path);
void PipelineCacheClear();

// Frame generation (loads a real backend DLL if present)
bool FgInitialize(const char* fgType);
void FgShutdown();
void FgSetMode(uint32_t mode);

// Live telemetry (fps, frame-time percentiles, RAM/commit, feature states)
struct Telemetry {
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
};
void GetTelemetry(Telemetry* out);
void GetFeatureStatus(char* out, size_t capacity);

// Logging
using LogCallback = void (*)(int level, const char* message);
void SetLogCallback(LogCallback callback);
void Log(int level, const char* message);

} // namespace donpollo
