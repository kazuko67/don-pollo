// Don Pollo - C++ entry point
//
// DllMain only stores the module handle and starts a worker thread. All heavy
// work (MinHook initialization, DXGI/D3D12 object discovery, loading a frame
// generation backend) happens outside the loader lock.

#include "don_pollo_exports.h"
#include "hooks/donpollo_hooks.h"

#include <windows.h>
#include <cstdint>
#include <cstring>

static HMODULE g_hModule = nullptr;

static DWORD WINAPI DonPolloInitThread(LPVOID param) {
    HMODULE module = static_cast<HMODULE>(param);
    donpollo::Initialize(module);
    return 0;
}

extern "C" {

DONPOLLO_API bool DonPollo_Initialize(void* hModule) {
    return donpollo::Initialize(hModule);
}

DONPOLLO_API void DonPollo_Shutdown() {
    donpollo::Shutdown();
}

DONPOLLO_API const char* DonPollo_GetVersion() {
    return donpollo::Version();
}

DONPOLLO_API bool DonPollo_IsReady() {
    return donpollo::IsReady();
}

DONPOLLO_API void DonPollo_SetHookEnabled(const char* hookName, bool enabled) {
    donpollo::SetHookEnabled(hookName, enabled);
}

DONPOLLO_API bool DonPollo_IsHookEnabled(const char* hookName) {
    return donpollo::IsHookEnabled(hookName);
}

DONPOLLO_API void DonPollo_SetResolution(uint32_t width, uint32_t height) {
    donpollo::SetResolution(width, height);
}

DONPOLLO_API void DonPollo_SetUpscaler(const char* upscaler) {
    donpollo::SetUpscaler(upscaler);
}

DONPOLLO_API void DonPollo_SetFrameGeneration(const char* mode) {
    donpollo::SetFrameGeneration(mode);
}

DONPOLLO_API void DonPollo_SetReflex(bool enabled) {
    donpollo::SetReflex(enabled);
}

DONPOLLO_API void DonPollo_SetHDR(bool enabled) {
    donpollo::SetHDR(enabled);
}

DONPOLLO_API void DonPollo_SetUltrawide(bool enabled) {
    donpollo::SetUltrawide(enabled);
}

DONPOLLO_API void* DonPollo_VRAM_Alloc(size_t size, size_t alignment, uint32_t heapFlags) {
    return donpollo::VramAlloc(size, alignment, heapFlags);
}

DONPOLLO_API void DonPollo_VRAM_Free(void* ptr) {
    donpollo::VramFree(ptr);
}

DONPOLLO_API void DonPollo_VRAM_GetStats(uint64_t* used, uint64_t* freeBytes, uint64_t* total) {
    donpollo::VramGetStats(used, freeBytes, total);
}

DONPOLLO_API bool DonPollo_PipelineCache_Load(const char* path) {
    return donpollo::PipelineCacheLoad(path);
}

DONPOLLO_API bool DonPollo_PipelineCache_Save(const char* path) {
    return donpollo::PipelineCacheSave(path);
}

DONPOLLO_API void DonPollo_PipelineCache_Clear() {
    donpollo::PipelineCacheClear();
}

DONPOLLO_API bool DonPollo_FG_Initialize(const char* fgType) {
    return donpollo::FgInitialize(fgType);
}

DONPOLLO_API void DonPollo_FG_Shutdown() {
    donpollo::FgShutdown();
}

DONPOLLO_API void DonPollo_FG_SetMode(uint32_t mode) {
    donpollo::FgSetMode(mode);
}

DONPOLLO_API void DonPollo_SetLogCallback(DonPolloLogCallback callback) {
    donpollo::SetLogCallback(reinterpret_cast<donpollo::LogCallback>(callback));
}

DONPOLLO_API void DonPollo_GetTelemetry(DonPolloTelemetry* out) {
    donpollo::Telemetry telemetry{};
    donpollo::GetTelemetry(&telemetry);
    static_assert(sizeof(DonPolloTelemetry) == sizeof(donpollo::Telemetry),
                  "Telemetry layouts must match");
    if (out) std::memcpy(out, &telemetry, sizeof(telemetry));
}

DONPOLLO_API void DonPollo_GetFeatureStatus(char* out, size_t capacity) {
    donpollo::GetFeatureStatus(out, capacity);
}

} // extern "C"

BOOL APIENTRY DllMain(HMODULE hModule, DWORD reason, LPVOID) {
    switch (reason) {
        case DLL_PROCESS_ATTACH: {
            DisableThreadLibraryCalls(hModule);
            g_hModule = hModule;
            HANDLE thread = CreateThread(nullptr, 0, DonPolloInitThread, hModule, 0, nullptr);
            if (thread) CloseHandle(thread);
            break;
        }
        case DLL_PROCESS_DETACH:
            // The OS reclaims hooks/resources on process exit. Unhooking here
            // would run under the loader lock, which MinHook must not do.
            break;
        default:
            break;
    }
    return TRUE;
}
