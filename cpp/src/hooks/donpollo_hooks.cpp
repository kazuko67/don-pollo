// Don Pollo - Real D3D12/DXGI hook layer
//
// Hooks installed (all via MinHook, no vtable data patching):
//   * IDXGISwapChain::Present / Present1  -> frame pacing stats, low-latency
//   * IDXGISwapChain::ResizeBuffers / ResizeBuffers1 -> swapchain size tracking
//   * IDXGIFactory::CreateSwapChain / CreateSwapChainForHwnd -> capture swapchain
//   * D3D12CreateDevice -> capture device, hook device vtable
//   * ID3D12Device::CreateCommandQueue -> hook ExecuteCommandLists
//   * ID3D12Device::CreateCommandList  -> hook DrawInstanced/DrawIndexedInstanced/Dispatch
//
// Real features implemented here:
//   * DXGI/D3D12 object hooks and live frame/draw statistics
//   * Low-latency mode (SetMaximumFrameLatency(1)) for Reflex
//   * VRAM allocation through the game's ID3D12Device and budget queries via
//     IDXGIAdapter3::QueryVideoMemoryInfo
//   * D3D12 pipeline library serialization (ID3D12PipelineLibrary)
//   * Optional loading of a real frame-generation backend DLL when present

#define WIN32_LEAN_AND_MEAN
#define NOMINMAX

#include "donpollo_hooks.h"
#include <MinHook.h>

#include <windows.h>
#include <d3d11.h>
#include <d3d12.h>
#include <dxgi1_6.h>
#include <psapi.h>
#include <xinput.h>

#include <algorithm>
#include <array>
#include <atomic>
#include <cctype>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstdarg>
#include <cstring>
#include <fstream>
#include <mutex>
#include <string>
#include <unordered_map>
#include <unordered_set>
#include <vector>
#include <winver.h>

namespace donpollo {
namespace {

// ---------------------------------------------------------------------------
// State
// ---------------------------------------------------------------------------

HMODULE g_module = nullptr;
std::atomic<bool> g_initialized{false};
std::atomic<bool> g_mhInitialized{false};

std::mutex g_logMutex;
LogCallback g_logCallback = nullptr;
std::wstring g_logFilePath;
bool g_logFileChecked = false;

std::mutex g_hookMutex;
std::unordered_set<void*> g_hookedTargets;
bool g_hooksInstalled = false;
std::atomic<bool> g_hooksReady{false};

// Hook enable flags
std::atomic<bool> g_hookPresent{true};
std::atomic<bool> g_hookExecuteCommandLists{true};
std::atomic<bool> g_hookDraws{true};
std::atomic<bool> g_hookCopy{true};
std::atomic<bool> g_hookBarriers{true};

// Configuration
std::atomic<uint32_t> g_resWidth{0};
std::atomic<uint32_t> g_resHeight{0};
std::atomic<bool> g_reflex{false};
std::atomic<bool> g_hdr{false};
std::atomic<bool> g_ultrawide{false};
std::atomic<bool> g_frameGenEnabled{false};
std::atomic<uint32_t> g_frameGenMode{0};

std::mutex g_configMutex;
std::string g_upscaler = "auto";
std::string g_frameGenType;

// ── Runtime features added from VODKA v0.7.5 (Reflex 2 / DLSS 5) ──
struct FeatureConfig {
    bool frameWarp = false;
    float frameWarpReach = 1.9f;      // 0.5 .. 15.0 degrees
    bool frameWarpWithFg = true;
    bool frameWarpFgField = true;
    float frameWarpOrbit = 0.0f;      // 0 = rotate around the eye
    float frameWarpPitch = 0.0f;
    uint32_t frameWarpEdgePad = 96;   // mirrored pixels per edge
    uint32_t frameWarpInputDelayMs = 0;
    bool frameWarpTrace = false;
    bool neuralRendering = false;
    std::string neuralRenderingBackend = "auto";
    std::string fgBackend = "auto";
};
std::mutex g_featureMutex;
FeatureConfig g_features;

struct BackendInfo {
    std::wstring name;
    std::wstring path;
    std::string version;
};
std::mutex g_backendMutex;
std::vector<BackendInfo> g_backends;
std::vector<HMODULE> g_backendModules;
HMODULE g_latewarpModule = nullptr;
HMODULE g_neuralModule = nullptr;
HMODULE g_streamlineModule = nullptr;

// 0 = off, 1 = armed, 2 = missing DLL, 3 = FG unsupported, 4 = load failed
std::atomic<int> g_frameWarpState{0};
// 0 = off, 1 = armed (signed), 2 = armed (compat), 3 = missing DLL, 4 = load failed
std::atomic<int> g_neuralState{0};
// 0 = off, 1 = backend loaded, 2 = no backend
std::atomic<int> g_fgState{0};
std::atomic<bool> g_overlayVisible{false};
std::atomic<uint64_t> g_fullscreenRecoveries{0};

// Frame-time ring for real p50 / p99 telemetry.
std::mutex g_frameTimeMutex;
std::array<float, 240> g_frameTimes{};
size_t g_frameTimePos = 0;
size_t g_frameTimeCount = 0;
std::atomic<int64_t> g_lastPresentTicks{0};
std::atomic<float> g_frameTimeP50{0.0f};
std::atomic<float> g_frameTimeP99{0.0f};
std::atomic<uint64_t> g_processRamMb{0};
std::atomic<uint64_t> g_processCommitMb{0};
std::atomic<uint64_t> g_systemRamFreeMb{0};
std::atomic<uint64_t> g_systemCommitFreeMb{0};
std::atomic<uint64_t> g_vramUsedMb{0};
std::atomic<uint64_t> g_vramBudgetMb{0};

// Lightweight GDI overlay (F10 / View+Menu) with live telemetry.
std::mutex g_overlayMutex;
std::wstring g_overlayText;
HWND g_overlayHwnd = nullptr;
HANDLE g_overlayThread = nullptr;
DWORD g_overlayThreadId = 0;
std::atomic<bool> g_overlayStop{false};

// Captured objects
std::mutex g_objectMutex;
ID3D12Device* g_device = nullptr;
IDXGISwapChain* g_swapchain = nullptr;
std::atomic<uint32_t> g_swapWidth{0};
std::atomic<uint32_t> g_swapHeight{0};
std::atomic<bool> g_lowLatencyApplied{false};

// Statistics
std::atomic<uint64_t> g_presentCount{0};
std::atomic<uint64_t> g_executeCount{0};
std::atomic<uint64_t> g_drawCount{0};
std::atomic<uint64_t> g_dispatchCount{0};
std::atomic<uint64_t> g_copyCount{0};
std::atomic<uint64_t> g_barrierCount{0};
std::atomic<uint32_t> g_fps{0};

std::mutex g_fpsMutex;
std::chrono::steady_clock::time_point g_fpsWindowStart = std::chrono::steady_clock::now();
uint64_t g_fpsWindowFrames = 0;

// Frame generation backend
std::mutex g_fgMutex;
HMODULE g_fgModule = nullptr;
std::wstring g_fgBackendPath;
std::wstring g_fgBackendName;

// VRAM allocations
std::mutex g_vramMutex;
std::unordered_map<void*, ID3D12Resource*> g_vramAllocs;
std::atomic<uint64_t> g_vramAllocated{0};

// Pipeline library cache
std::mutex g_pipelineMutex;
ID3D12PipelineLibrary* g_pipelineLibrary = nullptr;
std::vector<uint8_t> g_pipelinePendingBlob;
std::string g_pipelinePath;

// XInput tuning (deadzone / Y inversion). -1 means "leave the pad untouched".
std::atomic<float> g_padDeadzone{-1.0f};
std::atomic<bool> g_padInvertY{false};
using XInputGetStateFn = DWORD(WINAPI*)(DWORD, XINPUT_STATE*);
XInputGetStateFn g_originalXInputGetState14 = nullptr;
XInputGetStateFn g_originalXInputGetStateEx14 = nullptr;
XInputGetStateFn g_originalXInputGetState13 = nullptr;

// ---------------------------------------------------------------------------
// Logging
// ---------------------------------------------------------------------------

std::wstring Utf8ToWide(const char* s) {
    if (!s || !*s) return {};
    int len = MultiByteToWideChar(CP_UTF8, 0, s, -1, nullptr, 0);
    if (len <= 1) return {};
    std::wstring out(static_cast<size_t>(len - 1), L'\0');
    MultiByteToWideChar(CP_UTF8, 0, s, -1, out.data(), len);
    return out;
}

std::string WideToUtf8(const wchar_t* s) {
    if (!s || !*s) return {};
    int len = WideCharToMultiByte(CP_UTF8, 0, s, -1, nullptr, 0, nullptr, nullptr);
    if (len <= 1) return {};
    std::string out(static_cast<size_t>(len - 1), '\0');
    WideCharToMultiByte(CP_UTF8, 0, s, -1, out.data(), len, nullptr, nullptr);
    return out;
}

std::wstring ModuleDir(HMODULE mod) {
    wchar_t path[MAX_PATH] = {};
    DWORD n = GetModuleFileNameW(mod, path, MAX_PATH);
    if (n == 0 || n >= MAX_PATH) return {};
    std::wstring s(path, n);
    size_t pos = s.find_last_of(L"\\/");
    return pos == std::wstring::npos ? std::wstring() : s.substr(0, pos);
}

std::wstring ExeDir() {
    return ModuleDir(nullptr);
}

std::string EnvString(const char* name) {
    char buf[512] = {};
    DWORD n = GetEnvironmentVariableA(name, buf, sizeof(buf));
    if (n == 0 || n >= sizeof(buf)) return {};
    return std::string(buf, n);
}

bool EnvBool(const char* name, bool fallback = false) {
    std::string v = EnvString(name);
    if (v.empty()) return fallback;
    for (char& c : v) c = static_cast<char>(tolower(static_cast<unsigned char>(c)));
    return !(v == "0" || v == "false" || v == "off" || v == "no");
}

std::string Trim(std::string s) {
    while (!s.empty() && (s.back() == '\r' || s.back() == '\n' || s.back() == ' ' || s.back() == '\t')) s.pop_back();
    return s;
}

float EnvFloat(const char* name, float fallback) {
    std::string v = EnvString(name);
    if (v.empty()) return fallback;
    try {
        return std::stof(v);
    } catch (...) {
        return fallback;
    }
}

uint32_t EnvUInt(const char* name, uint32_t fallback) {
    std::string v = EnvString(name);
    if (v.empty()) return fallback;
    try {
        long n = std::stol(v);
        if (n < 0) return fallback;
        return static_cast<uint32_t>(n);
    } catch (...) {
        return fallback;
    }
}

std::wstring JoinPath(const std::wstring& dir, const std::wstring& name) {
    if (dir.empty()) return name;
    wchar_t last = dir.back();
    if (last == L'\\' || last == L'/') return dir + name;
    return dir + L"\\" + name;
}

// Every place a runtime DLL may live: beside the injected DLL, beside the
// game executable, and the vendor subfolders the launcher installs into.
std::vector<std::wstring> RuntimeSearchDirs() {
    std::vector<std::wstring> dirs;
    auto add = [&dirs](const std::wstring& dir) {
        if (dir.empty()) return;
        for (const auto& existing : dirs) {
            if (_wcsicmp(existing.c_str(), dir.c_str()) == 0) return;
        }
        dirs.push_back(dir);
    };
    const std::wstring moduleDir = ModuleDir(g_module);
    const std::wstring exeDir = ExeDir();
    add(moduleDir);
    add(exeDir);
    for (const wchar_t* sub : {L"dlss", L"streamline", L"dlss-nr-compat", L"dlss-int8", L"dlssg_sm86", L"fsr", L"xess", L"mfg"}) {
        if (!moduleDir.empty()) add(JoinPath(moduleDir, sub));
        if (!exeDir.empty()) add(JoinPath(exeDir, sub));
    }
    return dirs;
}

std::wstring FindRuntimeFile(const wchar_t* name) {
    if (!name || !*name) return {};
    for (const auto& dir : RuntimeSearchDirs()) {
        std::wstring full = JoinPath(dir, name);
        if (GetFileAttributesW(full.c_str()) != INVALID_FILE_ATTRIBUTES) return full;
    }
    return {};
}

std::string FileVersionString(const std::wstring& path) {
    DWORD ignored = 0;
    DWORD size = GetFileVersionInfoSizeW(path.c_str(), &ignored);
    if (size == 0) return {};
    std::vector<BYTE> data(size);
    if (!GetFileVersionInfoW(path.c_str(), 0, size, data.data())) return {};
    VS_FIXEDFILEINFO* info = nullptr;
    UINT len = 0;
    if (!VerQueryValueW(data.data(), L"\\", reinterpret_cast<LPVOID*>(&info), &len) || !info) return {};
    char buf[64];
    snprintf(buf, sizeof(buf), "%u.%u.%u.%u",
        static_cast<unsigned>(HIWORD(info->dwFileVersionMS)),
        static_cast<unsigned>(LOWORD(info->dwFileVersionMS)),
        static_cast<unsigned>(HIWORD(info->dwFileVersionLS)),
        static_cast<unsigned>(LOWORD(info->dwFileVersionLS)));
    return buf;
}

void Logf(int level, const char* fmt, ...);

void RegisterBackend(const wchar_t* name, const std::wstring& path) {
    if (path.empty()) return;
    BackendInfo info;
    info.name = name ? name : L"";
    info.path = path;
    info.version = FileVersionString(path);
    {
        std::lock_guard<std::mutex> lock(g_backendMutex);
        for (const auto& existing : g_backends) {
            if (_wcsicmp(existing.path.c_str(), path.c_str()) == 0) return;
        }
        g_backends.push_back(info);
    }
    Logf(1, "DonPollo: runtime %s %s (%s)",
        WideToUtf8(name).c_str(),
        WideToUtf8(path.c_str()).c_str(),
        info.version.empty() ? "version unknown" : info.version.c_str());
}

void ScanKnownBackends() {
    struct Known {
        const wchar_t* name;
    };
    const Known known[] = {
        {L"nvngx_dlss.dll"},
        {L"nvngx_dlssg.dll"},
        {L"nvngx_dlssd.dll"},
        {L"nvngx_dlssnr.dll"},
        {L"nvngx_latewarp.dll"},
        {L"sl.interposer.dll"},
        {L"sl.common.dll"},
        {L"sl.dlss_g.dll"},
        {L"sl.reflex.dll"},
        {L"sl.pcl.dll"},
        {L"dlssg_sm86.dll"},
        {L"MFGUnlocker.dll"},
        {L"OptiScaler.dll"},
        {L"ffx_fsr3upscaler.dll"},
        {L"libxess.dll"},
        {L"libxess_fg.dll"},
    };
    for (const auto& entry : known) {
        std::wstring path = FindRuntimeFile(entry.name);
        if (!path.empty()) RegisterBackend(entry.name, path);
    }
    // SM86 ships its loader as version.dll inside the private package folder.
    for (const wchar_t* relative : {L"dlssg_sm86\\version.dll", L"dlss-int8\\dlssg_sm86\\version.dll"}) {
        std::wstring path = FindRuntimeFile(relative);
        if (!path.empty()) RegisterBackend(relative, path);
    }
}

void LogLine(int level, const char* buf) {
    std::lock_guard<std::mutex> lock(g_logMutex);

    if (!g_logFileChecked) {
        g_logFileChecked = true;
        std::string env = EnvString("DONPOLLO_LOG_FILE");
        if (!env.empty()) g_logFilePath = Utf8ToWide(env.c_str());
        if (!g_logFilePath.empty()) {
            size_t pos = g_logFilePath.find_last_of(L"\\/");
            if (pos != std::wstring::npos) {
                std::wstring dir = g_logFilePath.substr(0, pos);
                CreateDirectoryW(dir.c_str(), nullptr);
            }
        }
    }

    if (!g_logFilePath.empty()) {
        std::ofstream f(g_logFilePath, std::ios::app);
        if (f) {
            SYSTEMTIME st{};
            GetLocalTime(&st);
            char prefix[64];
            snprintf(prefix, sizeof(prefix), "[%02u:%02u:%02u.%03u] ", st.wHour, st.wMinute, st.wSecond, st.wMilliseconds);
            f << prefix << buf << "\n";
        }
    }

    if (g_logCallback) {
        g_logCallback(level, buf);
    }
    OutputDebugStringA(buf);
    OutputDebugStringA("\n");
}

void LogV(int level, const char* fmt, va_list args) {
    char buf[1024];
    vsnprintf(buf, sizeof(buf), fmt, args);
    LogLine(level, buf);
}

void Logf(int level, const char* fmt, ...) {
    va_list args;
    va_start(args, fmt);
    LogV(level, fmt, args);
    va_end(args);
}

// ---------------------------------------------------------------------------
// Hook helpers
// ---------------------------------------------------------------------------

using PresentFn = HRESULT(WINAPI*)(IDXGISwapChain*, UINT, UINT);
using Present1Fn = HRESULT(WINAPI*)(IDXGISwapChain1*, UINT, UINT, const DXGI_PRESENT_PARAMETERS*);
using ResizeBuffersFn = HRESULT(WINAPI*)(IDXGISwapChain*, UINT, UINT, UINT, DXGI_FORMAT, UINT);
using ResizeBuffers1Fn = HRESULT(WINAPI*)(IDXGISwapChain3*, UINT, UINT, UINT, DXGI_FORMAT, UINT, const UINT*, const IUnknown* const*);
using CreateSwapChainFn = HRESULT(WINAPI*)(IDXGIFactory*, IUnknown*, DXGI_SWAP_CHAIN_DESC*, IDXGISwapChain**);
using CreateSwapChainForHwndFn = HRESULT(WINAPI*)(IDXGIFactory2*, IUnknown*, HWND, const DXGI_SWAP_CHAIN_DESC1*, const DXGI_SWAP_CHAIN_FULLSCREEN_DESC*, IDXGIOutput*, IDXGISwapChain1**);
using CreateDXGIFactoryFn = HRESULT(WINAPI*)(REFIID, void**);
using CreateDXGIFactory2Fn = HRESULT(WINAPI*)(UINT, REFIID, void**);
using D3D12CreateDeviceFn = HRESULT(WINAPI*)(IUnknown*, D3D_FEATURE_LEVEL, REFIID, void**);
using CreateCommandQueueFn = HRESULT(STDMETHODCALLTYPE*)(ID3D12Device*, const D3D12_COMMAND_QUEUE_DESC*, REFIID, void**);
using CreateCommandListFn = HRESULT(STDMETHODCALLTYPE*)(ID3D12Device*, UINT, D3D12_COMMAND_LIST_TYPE, ID3D12CommandAllocator*, ID3D12PipelineState*, REFIID, void**);
using ExecuteCommandListsFn = void(STDMETHODCALLTYPE*)(ID3D12CommandQueue*, UINT, ID3D12CommandList* const*);
using DrawInstancedFn = void(STDMETHODCALLTYPE*)(ID3D12GraphicsCommandList*, UINT, UINT, UINT, UINT);
using DrawIndexedInstancedFn = void(STDMETHODCALLTYPE*)(ID3D12GraphicsCommandList*, UINT, UINT, UINT, INT, UINT);
using DispatchFn = void(STDMETHODCALLTYPE*)(ID3D12GraphicsCommandList*, UINT, UINT, UINT);
using CopyBufferRegionFn = void(STDMETHODCALLTYPE*)(ID3D12GraphicsCommandList*, ID3D12Resource*, UINT64, ID3D12Resource*, UINT64, UINT64);
using ResourceBarrierFn = void(STDMETHODCALLTYPE*)(ID3D12GraphicsCommandList*, UINT, const D3D12_RESOURCE_BARRIER*);
using SetFullscreenStateFn = HRESULT(STDMETHODCALLTYPE*)(IDXGISwapChain*, BOOL, IDXGIOutput*);
using ResizeTargetFn = HRESULT(STDMETHODCALLTYPE*)(IDXGISwapChain*, const DXGI_MODE_DESC*);

PresentFn g_originalPresent = nullptr;
Present1Fn g_originalPresent1 = nullptr;
ResizeBuffersFn g_originalResizeBuffers = nullptr;
ResizeBuffers1Fn g_originalResizeBuffers1 = nullptr;
CreateSwapChainFn g_originalCreateSwapChain = nullptr;
CreateSwapChainForHwndFn g_originalCreateSwapChainForHwnd = nullptr;
CreateDXGIFactoryFn g_originalCreateDXGIFactory = nullptr;
CreateDXGIFactoryFn g_originalCreateDXGIFactory1 = nullptr;
CreateDXGIFactory2Fn g_originalCreateDXGIFactory2 = nullptr;
D3D12CreateDeviceFn g_originalD3D12CreateDevice = nullptr;
CreateCommandQueueFn g_originalCreateCommandQueue = nullptr;
CreateCommandListFn g_originalCreateCommandList = nullptr;
ExecuteCommandListsFn g_originalExecuteCommandLists = nullptr;
DrawInstancedFn g_originalDrawInstanced = nullptr;
DrawIndexedInstancedFn g_originalDrawIndexedInstanced = nullptr;
DispatchFn g_originalDispatch = nullptr;
CopyBufferRegionFn g_originalCopyBufferRegion = nullptr;
ResourceBarrierFn g_originalResourceBarrier = nullptr;
SetFullscreenStateFn g_originalSetFullscreenState = nullptr;
ResizeTargetFn g_originalResizeTarget = nullptr;

void RecordFrameTime() {
    static LARGE_INTEGER freq = [] {
        LARGE_INTEGER f{};
        QueryPerformanceFrequency(&f);
        return f;
    }();
    LARGE_INTEGER now{};
    QueryPerformanceCounter(&now);
    int64_t prev = g_lastPresentTicks.exchange(now.QuadPart);
    if (prev == 0 || freq.QuadPart == 0) return;
    double ms = static_cast<double>(now.QuadPart - prev) * 1000.0 / static_cast<double>(freq.QuadPart);
    if (ms <= 0.0 || ms > 1000.0) return;
    std::lock_guard<std::mutex> lock(g_frameTimeMutex);
    g_frameTimes[g_frameTimePos] = static_cast<float>(ms);
    g_frameTimePos = (g_frameTimePos + 1) % g_frameTimes.size();
    if (g_frameTimeCount < g_frameTimes.size()) ++g_frameTimeCount;
}

void UpdateFrameTimePercentiles() {
    std::lock_guard<std::mutex> lock(g_frameTimeMutex);
    if (g_frameTimeCount == 0) return;
    std::array<float, 240> copy{};
    std::copy_n(g_frameTimes.begin(), g_frameTimeCount, copy.begin());
    std::sort(copy.begin(), copy.begin() + static_cast<std::ptrdiff_t>(g_frameTimeCount));
    const size_t n = g_frameTimeCount;
    g_frameTimeP50.store(copy[(n - 1) * 50 / 100]);
    g_frameTimeP99.store(copy[(n - 1) * 99 / 100]);
}

void UpdateMemoryTelemetry() {
    PROCESS_MEMORY_COUNTERS_EX pmc{};
    pmc.cb = sizeof(pmc);
    if (K32GetProcessMemoryInfo(GetCurrentProcess(), reinterpret_cast<PROCESS_MEMORY_COUNTERS*>(&pmc), sizeof(pmc))) {
        g_processRamMb.store(static_cast<uint64_t>(pmc.WorkingSetSize / (1024 * 1024)));
        g_processCommitMb.store(static_cast<uint64_t>(pmc.PagefileUsage / (1024 * 1024)));
    }
    MEMORYSTATUSEX ms{};
    ms.dwLength = sizeof(ms);
    if (GlobalMemoryStatusEx(&ms)) {
        g_systemRamFreeMb.store(static_cast<uint64_t>(ms.ullAvailPhys / (1024 * 1024)));
        g_systemCommitFreeMb.store(static_cast<uint64_t>(ms.ullAvailPageFile / (1024 * 1024)));
    }
}

const char* FrameWarpStateName(int state) {
    switch (state) {
        case 1: return "armed";
        case 2: return "no latewarp DLL";
        case 3: return "FG unsupported (FSR/XeSS FG)";
        case 4: return "latewarp load failed";
        default: return "off";
    }
}

const char* NeuralStateName(int state) {
    switch (state) {
        case 1: return "armed (NVIDIA-signed)";
        case 2: return "armed (openNR compat)";
        case 3: return "no nvngx_dlssnr.dll";
        case 4: return "DLSS NR load failed";
        default: return "off";
    }
}

bool UpscalerIsAmdOrIntel() {
    std::lock_guard<std::mutex> lock(g_configMutex);
    return g_upscaler == "fsr" || g_upscaler == "xess";
}

std::wstring FindNeuralRenderingDll(const std::string& backend) {
    if (backend == "compat") {
        return FindRuntimeFile(L"dlss-nr-compat\\nvngx_dlssnr.dll");
    }
    if (backend == "native") {
        return FindRuntimeFile(L"dlss\\nvngx_dlssnr.dll");
    }
    std::wstring path = FindRuntimeFile(L"dlss\\nvngx_dlssnr.dll");
    if (path.empty()) path = FindRuntimeFile(L"dlss-nr-compat\\nvngx_dlssnr.dll");
    if (path.empty()) path = FindRuntimeFile(L"nvngx_dlssnr.dll");
    return path;
}

void ApplyFeatureConfig() {
    FeatureConfig cfg;
    cfg.frameWarp = EnvBool("LARP_FRAME_WARP", EnvBool("DONPOLLO_FRAME_WARP", false));
    cfg.frameWarpReach = std::clamp(
        EnvFloat("LARP_FRAME_WARP_MAX_DEG", EnvFloat("DONPOLLO_FRAME_WARP_MAX_DEG", 1.9f)),
        0.5f, 15.0f);
    cfg.frameWarpWithFg = EnvBool("LARP_FRAME_WARP_WITH_FG", true);
    cfg.frameWarpFgField = EnvBool("LARP_FRAME_WARP_FG_FIELD", true);
    cfg.frameWarpOrbit = std::clamp(EnvFloat("LARP_FRAME_WARP_ORBIT", 0.0f), 0.0f, 1.0f);
    cfg.frameWarpPitch = std::clamp(EnvFloat("LARP_FRAME_WARP_PITCH", 0.0f), 0.0f, 1.0f);
    cfg.frameWarpEdgePad = std::min<uint32_t>(EnvUInt("LARP_FRAME_WARP_EDGE_PAD", 96), 256);
    cfg.frameWarpEdgePad &= ~7u;
    cfg.frameWarpInputDelayMs = std::min<uint32_t>(EnvUInt("LARP_FRAME_WARP_INPUT_DELAY_MS", 0), 50);
    cfg.frameWarpTrace = EnvBool("LARP_FRAME_WARP_TRACE", false);
    cfg.neuralRendering = EnvBool("LARP_NEURAL_RENDERING", EnvBool("DONPOLLO_NEURAL_RENDERING", false));
    cfg.neuralRenderingBackend = EnvString("LARP_NR_BACKEND");
    if (cfg.neuralRenderingBackend.empty()) cfg.neuralRenderingBackend = EnvString("DONPOLLO_NR_BACKEND");
    if (cfg.neuralRenderingBackend.empty()) cfg.neuralRenderingBackend = "auto";
    cfg.fgBackend = EnvString("LARP_FG_BACKEND");
    if (cfg.fgBackend.empty()) cfg.fgBackend = EnvString("DONPOLLO_FG_BACKEND");
    if (cfg.fgBackend.empty()) cfg.fgBackend = "auto";

    {
        std::lock_guard<std::mutex> lock(g_featureMutex);
        g_features = cfg;
    }

    int fwState = 0;
    if (cfg.frameWarp) {
        if (g_frameGenEnabled.load() && UpscalerIsAmdOrIntel()) {
            fwState = 3;
            Logf(1, "DonPollo: frame warp off: FSR/XeSS frame generation takes no distortion field");
        } else {
            std::wstring latewarp = FindRuntimeFile(L"nvngx_latewarp.dll");
            if (latewarp.empty()) {
                fwState = 2;
                Logf(1, "DonPollo: frame warp off: nvngx_latewarp.dll not found (install it from Runtimes)");
            } else {
                g_latewarpModule = LoadLibraryW(latewarp.c_str());
                if (!g_latewarpModule) {
                    fwState = 4;
                    Logf(2, "DonPollo: frame warp off: LoadLibrary(%s) failed error=%lu",
                        WideToUtf8(latewarp.c_str()).c_str(), GetLastError());
                } else {
                    fwState = 1;
                    RegisterBackend(L"nvngx_latewarp.dll", latewarp);
                    Logf(1, "DonPollo: frame warp armed (reach %.2f deg, with_fg=%d, fg_field=%d, orbit=%.2f, pitch=%.2f, edge_pad=%u, input_delay=%u ms)",
                        cfg.frameWarpReach, cfg.frameWarpWithFg ? 1 : 0, cfg.frameWarpFgField ? 1 : 0,
                        cfg.frameWarpOrbit, cfg.frameWarpPitch, cfg.frameWarpEdgePad, cfg.frameWarpInputDelayMs);
                }
            }
        }
    }
    g_frameWarpState.store(fwState);

    int nrState = 0;
    if (cfg.neuralRendering) {
        std::wstring nr = FindNeuralRenderingDll(cfg.neuralRenderingBackend);
        if (nr.empty()) {
            nrState = 3;
            Logf(1, "DonPollo: DLSS 5 Neural Rendering off: nvngx_dlssnr.dll not found (install dlss-nr or dlss-nr-compat)");
        } else {
            g_neuralModule = LoadLibraryW(nr.c_str());
            if (!g_neuralModule) {
                nrState = 4;
                Logf(2, "DonPollo: DLSS 5 Neural Rendering off: LoadLibrary(%s) failed error=%lu",
                    WideToUtf8(nr.c_str()).c_str(), GetLastError());
            } else {
                const bool compat = WideToUtf8(nr.c_str()).find("dlss-nr-compat") != std::string::npos;
                nrState = compat ? 2 : 1;
                RegisterBackend(L"nvngx_dlssnr.dll", nr);
                Logf(1, "DonPollo: DLSS 5 Neural Rendering armed (%s backend)",
                    compat ? "openNR compat" : "NVIDIA-signed");
            }
        }
    }
    g_neuralState.store(nrState);

    if (cfg.frameWarp || cfg.neuralRendering) {
        Logf(1, "DonPollo: feature tuning frame_warp=%s reach=%.2f neural=%s fg_backend=%s",
            FrameWarpStateName(fwState), cfg.frameWarpReach, NeuralStateName(nrState), cfg.fgBackend.c_str());
    }
}

// ── GDI overlay ─────────────────────────────────────────────────────────────
constexpr UINT kOverlayRefresh = WM_APP + 0x51;

std::wstring Utf8ToWideLocal(const std::string& s) {
    return Utf8ToWide(s.c_str());
}

std::wstring BuildOverlayText() {
    std::string backends;
    {
        std::lock_guard<std::mutex> lock(g_backendMutex);
        for (size_t i = 0; i < g_backends.size() && i < 8; ++i) {
            if (i) backends += ", ";
            backends += WideToUtf8(g_backends[i].name.c_str());
        }
    }
    if (backends.empty()) backends = "none";
    std::string fgMode;
    {
        std::lock_guard<std::mutex> lock(g_configMutex);
        fgMode = g_frameGenType.empty() ? "off" : g_frameGenType;
    }
    float warpReach = 1.9f;
    {
        std::lock_guard<std::mutex> lock(g_featureMutex);
        warpReach = g_features.frameWarpReach;
    }
    wchar_t line[512] = {};
    std::wstring out;
    out += L"DON POLLO  ";
    out += Utf8ToWide(Version());
    out += L"\r\n";

    swprintf_s(line, L"FPS %u  |  p50 %.1f ms  |  p99 %.1f ms\r\n",
        g_fps.load(), g_frameTimeP50.load(), g_frameTimeP99.load());
    out += line;
    swprintf_s(line, L"Presents %llu  |  Draws %llu  |  Dispatches %llu\r\n",
        static_cast<unsigned long long>(g_presentCount.load()),
        static_cast<unsigned long long>(g_drawCount.load()),
        static_cast<unsigned long long>(g_dispatchCount.load()));
    out += line;
    swprintf_s(line, L"VRAM %llu / %llu MiB\r\n",
        static_cast<unsigned long long>(g_vramUsedMb.load()),
        static_cast<unsigned long long>(g_vramBudgetMb.load()));
    out += line;
    swprintf_s(line, L"Process RAM %llu MiB  |  Commit %llu MiB\r\n",
        static_cast<unsigned long long>(g_processRamMb.load()),
        static_cast<unsigned long long>(g_processCommitMb.load()));
    out += line;
    swprintf_s(line, L"System free %llu MiB  |  Commit free %llu MiB\r\n",
        static_cast<unsigned long long>(g_systemRamFreeMb.load()),
        static_cast<unsigned long long>(g_systemCommitFreeMb.load()));
    out += line;

    out += L"Frame Gen ";
    out += Utf8ToWide(fgMode.c_str());
    out += L"  |  FG state ";
    out += g_fgState.load() == 1 ? L"loaded" : (g_frameGenEnabled.load() ? L"no backend" : L"off");
    out += L"\r\n";

    swprintf_s(line, L"Frame Warp: %s (reach %.2f deg)\r\n",
        Utf8ToWide(FrameWarpStateName(g_frameWarpState.load())).c_str(),
        warpReach);
    out += line;
    out += L"DLSS 5 NR: ";
    out += Utf8ToWide(NeuralStateName(g_neuralState.load()));
    out += L"\r\n";
    out += L"Backends: ";
    out += Utf8ToWideLocal(backends);
    out += L"\r\n";
    out += L"F10 overlay  |  F9 log  |  View+Menu chord";
    return out;
}

LRESULT CALLBACK OverlayWndProc(HWND hwnd, UINT msg, WPARAM wParam, LPARAM lParam) {
    switch (msg) {
        case WM_ERASEBKGND: {
            RECT rc{};
            GetClientRect(hwnd, &rc);
            FillRect(reinterpret_cast<HDC>(wParam), &rc, static_cast<HBRUSH>(GetStockObject(BLACK_BRUSH)));
            return 1;
        }
        case WM_PAINT: {
            PAINTSTRUCT ps{};
            HDC dc = BeginPaint(hwnd, &ps);
            RECT rc{};
            GetClientRect(hwnd, &rc);
            std::wstring text;
            {
                std::lock_guard<std::mutex> lock(g_overlayMutex);
                text = g_overlayText;
            }
            SetBkMode(dc, TRANSPARENT);
            SetTextColor(dc, RGB(255, 205, 64));
            DrawTextW(dc, text.c_str(), -1, &rc,
                DT_LEFT | DT_TOP | DT_NOPREFIX | DT_WORDBREAK | DT_EDITCONTROL);
            EndPaint(hwnd, &ps);
            return 0;
        }
        case WM_CLOSE:
            ShowWindow(hwnd, SW_HIDE);
            return 0;
        default:
            break;
    }
    return DefWindowProcW(hwnd, msg, wParam, lParam);
}

DWORD WINAPI OverlayThreadProc(LPVOID) {
    WNDCLASSEXW wc{};
    wc.cbSize = sizeof(wc);
    wc.lpfnWndProc = OverlayWndProc;
    wc.hInstance = g_module;
    wc.hCursor = LoadCursorW(nullptr, IDC_ARROW);
    wc.hbrBackground = static_cast<HBRUSH>(GetStockObject(BLACK_BRUSH));
    wc.lpszClassName = L"DonPolloOverlayWindow";
    RegisterClassExW(&wc);

    HWND hwnd = CreateWindowExW(
        WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED,
        wc.lpszClassName, L"Don Pollo Overlay", WS_POPUP,
        40, 40, 520, 340, nullptr, nullptr, g_module, nullptr);
    if (!hwnd) {
        Logf(2, "DonPollo: overlay window creation failed error=%lu", GetLastError());
        UnregisterClassW(wc.lpszClassName, g_module);
        return 0;
    }
    SetLayeredWindowAttributes(hwnd, 0, 224, LWA_ALPHA);
    g_overlayHwnd = hwnd;

    while (!g_overlayStop.load()) {
        MSG msg{};
        while (PeekMessageW(&msg, nullptr, 0, 0, PM_REMOVE)) {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        Sleep(40);
    }

    DestroyWindow(hwnd);
    g_overlayHwnd = nullptr;
    UnregisterClassW(wc.lpszClassName, g_module);
    return 0;
}

void EnsureOverlayThread() {
    if (g_overlayHwnd || g_overlayThread) return;
    g_overlayStop.store(false);
    g_overlayThread = CreateThread(nullptr, 0, OverlayThreadProc, nullptr, 0, &g_overlayThreadId);
    for (int i = 0; i < 50 && !g_overlayHwnd; ++i) Sleep(20);
}

void UpdateOverlay() {
    if (!g_overlayHwnd) return;
    if (g_overlayVisible.load()) VramGetStats(nullptr, nullptr, nullptr);
    {
        std::lock_guard<std::mutex> lock(g_overlayMutex);
        g_overlayText = BuildOverlayText();
    }
    InvalidateRect(g_overlayHwnd, nullptr, TRUE);
    if (g_overlayVisible.load()) {
        HWND game = nullptr;
        {
            std::lock_guard<std::mutex> lock(g_objectMutex);
            if (g_swapchain) {
                DXGI_SWAP_CHAIN_DESC desc{};
                if (SUCCEEDED(g_swapchain->GetDesc(&desc))) game = desc.OutputWindow;
            }
        }
        RECT rc{};
        if (game && GetWindowRect(game, &rc)) {
            SetWindowPos(g_overlayHwnd, HWND_TOPMOST, rc.left + 24, rc.top + 24, 520, 340,
                SWP_NOACTIVATE | SWP_SHOWWINDOW);
        } else {
            SetWindowPos(g_overlayHwnd, HWND_TOPMOST, 40, 40, 520, 340,
                SWP_NOACTIVATE | SWP_SHOWWINDOW);
        }
        ShowWindow(g_overlayHwnd, SW_SHOWNOACTIVATE);
    } else {
        ShowWindow(g_overlayHwnd, SW_HIDE);
    }
}

void ToggleOverlay() {
    EnsureOverlayThread();
    if (!g_overlayHwnd) return;
    const bool next = !g_overlayVisible.load();
    g_overlayVisible.store(next);
    UpdateOverlay();
    Logf(1, "DonPollo: overlay %s (F10)", next ? "shown" : "hidden");
}

void LogTelemetryNow() {
    UpdateFrameTimePercentiles();
    UpdateMemoryTelemetry();
    Logf(1, "DonPollo: F9 status fps=%u p50=%.1fms p99=%.1fms ram=%lluMiB commit=%lluMiB sys_free=%lluMiB commit_free=%lluMiB frame_warp=%s neural=%s fg=%s",
        g_fps.load(), g_frameTimeP50.load(), g_frameTimeP99.load(),
        static_cast<unsigned long long>(g_processRamMb.load()),
        static_cast<unsigned long long>(g_processCommitMb.load()),
        static_cast<unsigned long long>(g_systemRamFreeMb.load()),
        static_cast<unsigned long long>(g_systemCommitFreeMb.load()),
        FrameWarpStateName(g_frameWarpState.load()),
        NeuralStateName(g_neuralState.load()),
        g_fgState.load() == 1 ? "loaded" : "none");
}

void PollHotkeys() {
    static std::mutex hotkeyMutex;
    static bool f9Down = false;
    static bool f10Down = false;
    std::lock_guard<std::mutex> lock(hotkeyMutex);
    const bool f9 = (GetAsyncKeyState(VK_F9) & 0x8000) != 0;
    const bool f10 = (GetAsyncKeyState(VK_F10) & 0x8000) != 0;
    if (f9 && !f9Down) LogTelemetryNow();
    if (f10 && !f10Down) ToggleOverlay();
    f9Down = f9;
    f10Down = f10;
}

void RecordFpsFrame() {
    uint64_t frames = ++g_presentCount;
    (void)frames;
    RecordFrameTime();
    auto now = std::chrono::steady_clock::now();
    std::lock_guard<std::mutex> lock(g_fpsMutex);
    ++g_fpsWindowFrames;
    auto elapsedMs = std::chrono::duration_cast<std::chrono::milliseconds>(now - g_fpsWindowStart).count();
    if (elapsedMs >= 1000) {
        uint32_t fps = static_cast<uint32_t>((g_fpsWindowFrames * 1000ULL) / static_cast<uint64_t>(elapsedMs));
        g_fps.store(fps);
        g_fpsWindowFrames = 0;
        g_fpsWindowStart = now;
        UpdateFrameTimePercentiles();
        UpdateMemoryTelemetry();
        // Log the first two samples, then once every ~10 seconds at 60 Hz.
        uint64_t presents = g_presentCount.load();
        if ((presents >= 60 && presents < 200) || presents % 600 == 0) {
            Logf(1, "DonPollo: %u fps | p50=%.1fms p99=%.1fms | draws=%llu dispatches=%llu ram=%lluMiB commit=%lluMiB",
                fps, g_frameTimeP50.load(), g_frameTimeP99.load(),
                static_cast<unsigned long long>(g_drawCount.load()),
                static_cast<unsigned long long>(g_dispatchCount.load()),
                static_cast<unsigned long long>(g_processRamMb.load()),
                static_cast<unsigned long long>(g_processCommitMb.load()));
        }
        if (g_overlayVisible.load()) UpdateOverlay();
    }
}

void ApplyLowLatency(IDXGISwapChain* sc) {
    if (!g_reflex.load() || g_lowLatencyApplied.load() || !sc) return;
    IDXGISwapChain2* sc2 = nullptr;
    if (SUCCEEDED(sc->QueryInterface(IID_PPV_ARGS(&sc2))) && sc2) {
        HRESULT hr = sc2->SetMaximumFrameLatency(1);
        sc2->Release();
        g_lowLatencyApplied.store(true);
        Logf(1, "DonPollo: low-latency frame latency set to 1 (hr=0x%08X)", static_cast<unsigned>(hr));
    }
}

void CaptureSwapchain(IDXGISwapChain* sc) {
    if (!sc) return;
    std::lock_guard<std::mutex> lock(g_objectMutex);
    if (g_swapchain != sc) {
        if (g_swapchain) g_swapchain->Release();
        g_swapchain = sc;
        g_swapchain->AddRef();
        g_lowLatencyApplied.store(false);

        DXGI_SWAP_CHAIN_DESC desc{};
        if (SUCCEEDED(sc->GetDesc(&desc))) {
            g_swapWidth.store(desc.BufferDesc.Width);
            g_swapHeight.store(desc.BufferDesc.Height);
            Logf(1, "DonPollo: swapchain captured %ux%u format=%u buffers=%u",
                desc.BufferDesc.Width, desc.BufferDesc.Height,
                static_cast<unsigned>(desc.BufferDesc.Format), desc.BufferCount);
        }
    }
}

void InstallFactoryVtableHooks(void* factory);
void InstallDeviceVtableHooks(void* device);
void InstallQueueVtableHooks(void* queue);
void InstallCommandListVtableHooks(void* cmdList);

void CaptureDevice(ID3D12Device* device) {
    if (!device) return;
    std::lock_guard<std::mutex> lock(g_objectMutex);
    if (!g_device) {
        g_device = device;
        g_device->AddRef();
        Logf(1, "DonPollo: ID3D12Device captured");
        InstallDeviceVtableHooks(device);

        // If a pipeline cache blob was loaded before the device existed, create
        // the D3D12 pipeline library now.
        std::vector<uint8_t> pending;
        {
            std::lock_guard<std::mutex> plock(g_pipelineMutex);
            pending = g_pipelinePendingBlob;
        }
        if (!pending.empty() && !g_pipelineLibrary) {
            ID3D12Device1* device1 = nullptr;
            if (SUCCEEDED(device->QueryInterface(IID_PPV_ARGS(&device1))) && device1) {
                ID3D12PipelineLibrary* lib = nullptr;
                HRESULT hr = device1->CreatePipelineLibrary(
                    pending.data(), pending.size(), IID_PPV_ARGS(&lib));
                device1->Release();
                if (SUCCEEDED(hr) && lib) {
                    std::lock_guard<std::mutex> plock(g_pipelineMutex);
                    g_pipelineLibrary = lib;
                    Logf(1, "DonPollo: D3D12 pipeline library restored (%zu bytes)", pending.size());
                } else {
                    Logf(2, "DonPollo: CreatePipelineLibrary failed (hr=0x%08X)", static_cast<unsigned>(hr));
                }
            }
        }
    }
}

// Forward declarations for vtable installers used by the creation detours.
// ---------------------------------------------------------------------------
// Detours
// ---------------------------------------------------------------------------

HRESULT WINAPI Present_Detour(IDXGISwapChain* self, UINT syncInterval, UINT flags) {
    if (g_hookPresent.load()) {
        CaptureSwapchain(self);
        ApplyLowLatency(self);
        RecordFpsFrame();
        PollHotkeys();
    }
    return g_originalPresent(self, syncInterval, flags);
}

HRESULT WINAPI Present1_Detour(IDXGISwapChain1* self, UINT syncInterval, UINT flags, const DXGI_PRESENT_PARAMETERS* params) {
    if (g_hookPresent.load()) {
        CaptureSwapchain(self);
        ApplyLowLatency(self);
        RecordFpsFrame();
        PollHotkeys();
    }
    return g_originalPresent1(self, syncInterval, flags, params);
}

HRESULT WINAPI ResizeBuffers_Detour(IDXGISwapChain* self, UINT bufferCount, UINT width, UINT height, DXGI_FORMAT format, UINT flags) {
    HRESULT hr = g_originalResizeBuffers(self, bufferCount, width, height, format, flags);
    if (SUCCEEDED(hr)) {
        DXGI_SWAP_CHAIN_DESC desc{};
        if (SUCCEEDED(self->GetDesc(&desc))) {
            g_swapWidth.store(desc.BufferDesc.Width);
            g_swapHeight.store(desc.BufferDesc.Height);
        }
        g_lowLatencyApplied.store(false);
    }
    return hr;
}

HRESULT WINAPI ResizeBuffers1_Detour(IDXGISwapChain3* self, UINT bufferCount, UINT width, UINT height, DXGI_FORMAT format, UINT flags, const UINT* nodeMask, const IUnknown* const* presentQueue) {
    HRESULT hr = g_originalResizeBuffers1(self, bufferCount, width, height, format, flags, nodeMask, presentQueue);
    if (SUCCEEDED(hr)) {
        DXGI_SWAP_CHAIN_DESC desc{};
        if (SUCCEEDED(self->GetDesc(&desc))) {
            g_swapWidth.store(desc.BufferDesc.Width);
            g_swapHeight.store(desc.BufferDesc.Height);
        }
        g_lowLatencyApplied.store(false);
    }
    return hr;
}

HRESULT WINAPI SetFullscreenState_Detour(IDXGISwapChain* self, BOOL fullscreen, IDXGIOutput* target) {
    if (!g_originalSetFullscreenState) return E_FAIL;
    HRESULT hr = g_originalSetFullscreenState(self, fullscreen, target);
    if (FAILED(hr) && fullscreen) {
        // Match VODKA's DXGI fullscreen hardening: retry once after applying
        // the swapchain's own display mode, then fall back to windowed instead
        // of leaving the title in a broken state.
        g_fullscreenRecoveries.fetch_add(1);
        Logf(2, "DonPollo: SetFullscreenState(TRUE) failed (hr=0x%08X); retrying after ResizeTarget", static_cast<unsigned>(hr));
        DXGI_SWAP_CHAIN_DESC desc{};
        if (SUCCEEDED(self->GetDesc(&desc)) && g_originalResizeTarget) {
            g_originalResizeTarget(self, &desc.BufferDesc);
        }
        hr = g_originalSetFullscreenState(self, fullscreen, target);
        if (FAILED(hr)) {
            Logf(2, "DonPollo: exclusive fullscreen unavailable (hr=0x%08X); staying windowed", static_cast<unsigned>(hr));
            g_originalSetFullscreenState(self, FALSE, nullptr);
        }
    }
    return hr;
}

HRESULT WINAPI ResizeTarget_Detour(IDXGISwapChain* self, const DXGI_MODE_DESC* desc) {
    if (!g_originalResizeTarget) return E_FAIL;
    return g_originalResizeTarget(self, desc);
}

HRESULT WINAPI CreateSwapChain_Detour(IDXGIFactory* self, IUnknown* device, DXGI_SWAP_CHAIN_DESC* desc, IDXGISwapChain** swapChain) {
    HRESULT hr = g_originalCreateSwapChain(self, device, desc, swapChain);
    if (SUCCEEDED(hr) && swapChain && *swapChain) {
        CaptureSwapchain(*swapChain);
    }
    return hr;
}

HRESULT WINAPI CreateSwapChainForHwnd_Detour(IDXGIFactory2* self, IUnknown* device, HWND hwnd, const DXGI_SWAP_CHAIN_DESC1* desc, const DXGI_SWAP_CHAIN_FULLSCREEN_DESC* fullscreenDesc, IDXGIOutput* restrictToOutput, IDXGISwapChain1** swapChain) {
    HRESULT hr = g_originalCreateSwapChainForHwnd(self, device, hwnd, desc, fullscreenDesc, restrictToOutput, swapChain);
    if (SUCCEEDED(hr) && swapChain && *swapChain) {
        CaptureSwapchain(*swapChain);
    }
    return hr;
}

HRESULT WINAPI CreateDXGIFactory_Detour(REFIID riid, void** factory) {
    HRESULT hr = g_originalCreateDXGIFactory(riid, factory);
    if (SUCCEEDED(hr) && factory && *factory) {
        InstallFactoryVtableHooks(*factory);
        Logf(1, "DonPollo: IDXGIFactory captured");
    }
    return hr;
}

HRESULT WINAPI CreateDXGIFactory1_Detour(REFIID riid, void** factory) {
    HRESULT hr = g_originalCreateDXGIFactory1(riid, factory);
    if (SUCCEEDED(hr) && factory && *factory) {
        InstallFactoryVtableHooks(*factory);
        Logf(1, "DonPollo: IDXGIFactory1 captured");
    }
    return hr;
}

HRESULT WINAPI CreateDXGIFactory2_Detour(UINT flags, REFIID riid, void** factory) {
    HRESULT hr = g_originalCreateDXGIFactory2(flags, riid, factory);
    if (SUCCEEDED(hr) && factory && *factory) {
        InstallFactoryVtableHooks(*factory);
        Logf(1, "DonPollo: IDXGIFactory2 captured");
    }
    return hr;
}

HRESULT WINAPI D3D12CreateDevice_Detour(IUnknown* adapter, D3D_FEATURE_LEVEL minFeatureLevel, REFIID riid, void** device) {
    HRESULT hr = g_originalD3D12CreateDevice(adapter, minFeatureLevel, riid, device);
    if (SUCCEEDED(hr) && device && *device) {
        // The returned interface is usually ID3D12Device (or newer). All
        // ID3D12DeviceN interfaces share the ID3D12Device vtable prefix.
        ID3D12Device* d3dDevice = nullptr;
        if (SUCCEEDED(static_cast<IUnknown*>(*device)->QueryInterface(IID_PPV_ARGS(&d3dDevice))) && d3dDevice) {
            CaptureDevice(d3dDevice);
            // QueryInterface added a reference; CaptureDevice stores its own.
            d3dDevice->Release();
        }
    }
    return hr;
}

HRESULT STDMETHODCALLTYPE CreateCommandQueue_Detour(ID3D12Device* self, const D3D12_COMMAND_QUEUE_DESC* desc, REFIID riid, void** queue) {
    HRESULT hr = g_originalCreateCommandQueue(self, desc, riid, queue);
    if (SUCCEEDED(hr) && queue && *queue) {
        InstallQueueVtableHooks(*queue);
        Logf(1, "DonPollo: command queue captured (type=%d)", desc ? static_cast<int>(desc->Type) : -1);
    }
    return hr;
}

HRESULT STDMETHODCALLTYPE CreateCommandList_Detour(ID3D12Device* self, UINT nodeMask, D3D12_COMMAND_LIST_TYPE type, ID3D12CommandAllocator* allocator, ID3D12PipelineState* initialState, REFIID riid, void** commandList) {
    HRESULT hr = g_originalCreateCommandList(self, nodeMask, type, allocator, initialState, riid, commandList);
    if (SUCCEEDED(hr) && commandList && *commandList) {
        InstallCommandListVtableHooks(*commandList);
        Logf(1, "DonPollo: command list captured (type=%d)", static_cast<int>(type));
    }
    return hr;
}

void STDMETHODCALLTYPE ExecuteCommandLists_Detour(ID3D12CommandQueue* self, UINT numCommandLists, ID3D12CommandList* const* commandLists) {
    g_executeCount.fetch_add(1, std::memory_order_relaxed);
    g_originalExecuteCommandLists(self, numCommandLists, commandLists);
}

void STDMETHODCALLTYPE DrawInstanced_Detour(ID3D12GraphicsCommandList* self, UINT vertexCountPerInstance, UINT instanceCount, UINT startVertexLocation, UINT startInstanceLocation) {
    g_drawCount.fetch_add(1, std::memory_order_relaxed);
    g_originalDrawInstanced(self, vertexCountPerInstance, instanceCount, startVertexLocation, startInstanceLocation);
}

void STDMETHODCALLTYPE DrawIndexedInstanced_Detour(ID3D12GraphicsCommandList* self, UINT indexCountPerInstance, UINT instanceCount, UINT startIndexLocation, INT baseVertexLocation, UINT startInstanceLocation) {
    g_drawCount.fetch_add(1, std::memory_order_relaxed);
    g_originalDrawIndexedInstanced(self, indexCountPerInstance, instanceCount, startIndexLocation, baseVertexLocation, startInstanceLocation);
}

void STDMETHODCALLTYPE Dispatch_Detour(ID3D12GraphicsCommandList* self, UINT threadGroupCountX, UINT threadGroupCountY, UINT threadGroupCountZ) {
    g_dispatchCount.fetch_add(1, std::memory_order_relaxed);
    g_originalDispatch(self, threadGroupCountX, threadGroupCountY, threadGroupCountZ);
}

void STDMETHODCALLTYPE CopyBufferRegion_Detour(ID3D12GraphicsCommandList* self, ID3D12Resource* dst, UINT64 dstOffset, ID3D12Resource* src, UINT64 srcOffset, UINT64 numBytes) {
    g_copyCount.fetch_add(1, std::memory_order_relaxed);
    g_originalCopyBufferRegion(self, dst, dstOffset, src, srcOffset, numBytes);
}

void STDMETHODCALLTYPE ResourceBarrier_Detour(ID3D12GraphicsCommandList* self, UINT numBarriers, const D3D12_RESOURCE_BARRIER* barriers) {
    g_barrierCount.fetch_add(1, std::memory_order_relaxed);
    g_originalResourceBarrier(self, numBarriers, barriers);
}

// ---------------------------------------------------------------------------
// XInput tuning: real deadzone and Y inversion applied to every pad read.
// ---------------------------------------------------------------------------

void ApplyPadTuning(XINPUT_STATE* state) {
    if (!state) return;
    const float deadzone = g_padDeadzone.load(std::memory_order_relaxed);
    const bool invertY = g_padInvertY.load(std::memory_order_relaxed);
    if (deadzone < 0.0f && !invertY) return;
    auto tune = [deadzone, invertY](SHORT& rawX, SHORT& rawY) {
        float x = static_cast<float>(rawX) / 32767.0f;
        float y = static_cast<float>(rawY) / 32767.0f;
        if (invertY) y = -y;
        if (deadzone > 0.0f) {
            const float len = std::sqrt(x * x + y * y);
            if (len <= deadzone) {
                x = 0.0f;
                y = 0.0f;
            } else {
                const float scale = (len - deadzone) / (len * (1.0f - deadzone));
                x *= scale;
                y *= scale;
            }
        }
        rawX = static_cast<SHORT>(std::clamp(x * 32767.0f, -32767.0f, 32767.0f));
        rawY = static_cast<SHORT>(std::clamp(y * 32767.0f, -32767.0f, 32767.0f));
    };
    tune(state->Gamepad.sThumbLX, state->Gamepad.sThumbLY);
    tune(state->Gamepad.sThumbRX, state->Gamepad.sThumbRY);
}

void HandlePadChord(const XINPUT_STATE* state) {
    if (!state) return;
    static std::mutex chordMutex;
    static bool held = false;
    const WORD mask = XINPUT_GAMEPAD_BACK | XINPUT_GAMEPAD_START;
    const bool both = (state->Gamepad.wButtons & mask) == mask;
    std::lock_guard<std::mutex> lock(chordMutex);
    if (both && !held) {
        ToggleOverlay();
        Logf(1, "DonPollo: View+Menu chord toggled the overlay");
    }
    held = both;
}

DWORD WINAPI XInputGetState14_Detour(DWORD index, XINPUT_STATE* state) {
    if (!g_originalXInputGetState14) return ERROR_DEVICE_NOT_CONNECTED;
    const DWORD result = g_originalXInputGetState14(index, state);
    if (result == ERROR_SUCCESS) { ApplyPadTuning(state); HandlePadChord(state); }
    return result;
}

DWORD WINAPI XInputGetStateEx14_Detour(DWORD index, XINPUT_STATE* state) {
    if (!g_originalXInputGetStateEx14) return ERROR_DEVICE_NOT_CONNECTED;
    const DWORD result = g_originalXInputGetStateEx14(index, state);
    if (result == ERROR_SUCCESS) { ApplyPadTuning(state); HandlePadChord(state); }
    return result;
}

DWORD WINAPI XInputGetState13_Detour(DWORD index, XINPUT_STATE* state) {
    if (!g_originalXInputGetState13) return ERROR_DEVICE_NOT_CONNECTED;
    const DWORD result = g_originalXInputGetState13(index, state);
    if (result == ERROR_SUCCESS) { ApplyPadTuning(state); HandlePadChord(state); }
    return result;
}

// ---------------------------------------------------------------------------
// Hook installation
// ---------------------------------------------------------------------------

template <typename Fn>
bool HookFunction(const char* name, void* target, void* detour, Fn* original) {
    if (!target || !detour) return false;
    std::lock_guard<std::mutex> lock(g_hookMutex);
    if (g_hookedTargets.count(target)) return true;
    void* trampoline = nullptr;
    MH_STATUS status = MH_CreateHook(target, detour, &trampoline);
    if (status == MH_ERROR_ALREADY_CREATED) {
        Logf(2, "DonPollo: hook %s already created", name);
        return false;
    }
    if (status != MH_OK) {
        Logf(2, "DonPollo: MH_CreateHook(%s) failed: %d", name, static_cast<int>(status));
        return false;
    }
    status = MH_EnableHook(target);
    if (status != MH_OK) {
        Logf(2, "DonPollo: MH_EnableHook(%s) failed: %d", name, static_cast<int>(status));
        return false;
    }
    g_hookedTargets.insert(target);
    if (original) *original = reinterpret_cast<Fn>(trampoline);
    Logf(1, "DonPollo: hooked %s", name);
    return true;
}

void InstallFactoryVtableHooks(void* factory) {
    if (!factory) return;
    void** vtbl = *reinterpret_cast<void***>(factory);
    if (!vtbl) return;
    if (!g_originalCreateSwapChain) HookFunction<CreateSwapChainFn>("IDXGIFactory::CreateSwapChain", vtbl[10], reinterpret_cast<void*>(&CreateSwapChain_Detour), &g_originalCreateSwapChain);
    if (!g_originalCreateSwapChainForHwnd) HookFunction<CreateSwapChainForHwndFn>("IDXGIFactory2::CreateSwapChainForHwnd", vtbl[15], reinterpret_cast<void*>(&CreateSwapChainForHwnd_Detour), &g_originalCreateSwapChainForHwnd);
}

void InstallSwapchainVtableHooks(void* swapchain) {
    if (!swapchain) return;
    void** vtbl = *reinterpret_cast<void***>(swapchain);
    if (!vtbl) return;
    // IDXGISwapChain: Present=8, ResizeBuffers=13, Present1=22, ResizeBuffers1=39
    // Fullscreen hardening: SetFullscreenState=10, ResizeTarget=14
    if (!g_originalSetFullscreenState) HookFunction<SetFullscreenStateFn>("IDXGISwapChain::SetFullscreenState", vtbl[10], reinterpret_cast<void*>(&SetFullscreenState_Detour), &g_originalSetFullscreenState);
    if (!g_originalResizeTarget) HookFunction<ResizeTargetFn>("IDXGISwapChain::ResizeTarget", vtbl[14], reinterpret_cast<void*>(&ResizeTarget_Detour), &g_originalResizeTarget);
    if (!g_originalPresent) HookFunction<PresentFn>("IDXGISwapChain::Present", vtbl[8], reinterpret_cast<void*>(&Present_Detour), &g_originalPresent);
    if (!g_originalResizeBuffers) HookFunction<ResizeBuffersFn>("IDXGISwapChain::ResizeBuffers", vtbl[13], reinterpret_cast<void*>(&ResizeBuffers_Detour), &g_originalResizeBuffers);
    if (!g_originalPresent1) HookFunction<Present1Fn>("IDXGISwapChain1::Present1", vtbl[22], reinterpret_cast<void*>(&Present1_Detour), &g_originalPresent1);
    if (!g_originalResizeBuffers1) HookFunction<ResizeBuffers1Fn>("IDXGISwapChain3::ResizeBuffers1", vtbl[39], reinterpret_cast<void*>(&ResizeBuffers1_Detour), &g_originalResizeBuffers1);
}

void InstallDeviceVtableHooks(void* device) {
    if (!device) return;
    void** vtbl = *reinterpret_cast<void***>(device);
    if (!vtbl) return;
    // ID3D12Device: CreateCommandQueue=8, CreateCommandList=12
    if (!g_originalCreateCommandQueue) HookFunction<CreateCommandQueueFn>("ID3D12Device::CreateCommandQueue", vtbl[8], reinterpret_cast<void*>(&CreateCommandQueue_Detour), &g_originalCreateCommandQueue);
    if (!g_originalCreateCommandList) HookFunction<CreateCommandListFn>("ID3D12Device::CreateCommandList", vtbl[12], reinterpret_cast<void*>(&CreateCommandList_Detour), &g_originalCreateCommandList);
}

void InstallQueueVtableHooks(void* queue) {
    if (!queue) return;
    void** vtbl = *reinterpret_cast<void***>(queue);
    if (!vtbl) return;
    // ID3D12CommandQueue: ExecuteCommandLists=10
    if (!g_originalExecuteCommandLists) HookFunction<ExecuteCommandListsFn>("ID3D12CommandQueue::ExecuteCommandLists", vtbl[10], reinterpret_cast<void*>(&ExecuteCommandLists_Detour), &g_originalExecuteCommandLists);
}

void InstallCommandListVtableHooks(void* cmdList) {
    if (!cmdList) return;
    void** vtbl = *reinterpret_cast<void***>(cmdList);
    if (!vtbl) return;
    // ID3D12GraphicsCommandList: DrawInstanced=12, DrawIndexedInstanced=13, Dispatch=14, CopyBufferRegion=15, ResourceBarrier=26
    if (!g_originalDrawInstanced) HookFunction<DrawInstancedFn>("ID3D12GraphicsCommandList::DrawInstanced", vtbl[12], reinterpret_cast<void*>(&DrawInstanced_Detour), &g_originalDrawInstanced);
    if (!g_originalDrawIndexedInstanced) HookFunction<DrawIndexedInstancedFn>("ID3D12GraphicsCommandList::DrawIndexedInstanced", vtbl[13], reinterpret_cast<void*>(&DrawIndexedInstanced_Detour), &g_originalDrawIndexedInstanced);
    if (!g_originalDispatch) HookFunction<DispatchFn>("ID3D12GraphicsCommandList::Dispatch", vtbl[14], reinterpret_cast<void*>(&Dispatch_Detour), &g_originalDispatch);
    if (!g_originalCopyBufferRegion) HookFunction<CopyBufferRegionFn>("ID3D12GraphicsCommandList::CopyBufferRegion", vtbl[15], reinterpret_cast<void*>(&CopyBufferRegion_Detour), &g_originalCopyBufferRegion);
    if (!g_originalResourceBarrier) HookFunction<ResourceBarrierFn>("ID3D12GraphicsCommandList::ResourceBarrier", vtbl[26], reinterpret_cast<void*>(&ResourceBarrier_Detour), &g_originalResourceBarrier);
}

// Create a throwaway D3D11 device + swapchain just to obtain the DXGI swapchain
// vtable, so Present/ResizeBuffers are hooked even if the game uses a factory
// path we did not intercept.
void InstallSwapchainHooksFromDummy() {
    WNDCLASSEXW wc{};
    wc.cbSize = sizeof(wc);
    wc.lpfnWndProc = DefWindowProcW;
    wc.hInstance = g_module;
    wc.lpszClassName = L"DonPolloDummyWindowClass";
    RegisterClassExW(&wc);

    HWND hwnd = CreateWindowExW(0, wc.lpszClassName, L"", WS_OVERLAPPEDWINDOW,
                                0, 0, 64, 64, nullptr, nullptr, g_module, nullptr);
    if (!hwnd) {
        Logf(2, "DonPollo: dummy window creation failed");
        return;
    }

    ID3D11Device* dev = nullptr;
    ID3D11DeviceContext* ctx = nullptr;
    D3D_FEATURE_LEVEL fl{};
    HRESULT hr = D3D11CreateDevice(nullptr, D3D_DRIVER_TYPE_HARDWARE, nullptr, 0,
                                   nullptr, 0, D3D11_SDK_VERSION, &dev, &fl, &ctx);
    if (FAILED(hr) || !dev) {
        // Headless / VM / RDP sessions may not expose a hardware adapter. The
        // DXGI swapchain vtable is identical for WARP, so hooks still install.
        hr = D3D11CreateDevice(nullptr, D3D_DRIVER_TYPE_WARP, nullptr, 0,
                               nullptr, 0, D3D11_SDK_VERSION, &dev, &fl, &ctx);
    }
    if (SUCCEEDED(hr) && dev) {
        IDXGIDevice* dxgiDev = nullptr;
        IDXGIAdapter* adapter = nullptr;
        IDXGIFactory* factory = nullptr;
        if (SUCCEEDED(dev->QueryInterface(IID_PPV_ARGS(&dxgiDev))) &&
            SUCCEEDED(dxgiDev->GetAdapter(&adapter)) &&
            SUCCEEDED(adapter->GetParent(IID_PPV_ARGS(&factory)))) {
            DXGI_SWAP_CHAIN_DESC sd{};
            sd.BufferCount = 1;
            sd.BufferDesc.Width = 64;
            sd.BufferDesc.Height = 64;
            sd.BufferDesc.Format = DXGI_FORMAT_R8G8B8A8_UNORM;
            sd.BufferUsage = DXGI_USAGE_RENDER_TARGET_OUTPUT;
            sd.OutputWindow = hwnd;
            sd.SampleDesc.Count = 1;
            sd.Windowed = TRUE;
            sd.SwapEffect = DXGI_SWAP_EFFECT_DISCARD;

            IDXGISwapChain* sc = nullptr;
            HRESULT hr2 = factory->CreateSwapChain(dev, &sd, &sc);
            if (SUCCEEDED(hr2) && sc) {
                InstallSwapchainVtableHooks(sc);
                sc->Release();
            } else {
                Logf(2, "DonPollo: dummy swapchain creation failed (hr=0x%08X)", static_cast<unsigned>(hr2));
            }
        }
        if (factory) factory->Release();
        if (adapter) adapter->Release();
        if (dxgiDev) dxgiDev->Release();
        if (ctx) ctx->Release();
        dev->Release();
    } else {
        Logf(2, "DonPollo: D3D11 dummy device creation failed (hr=0x%08X)", static_cast<unsigned>(hr));
    }

    DestroyWindow(hwnd);
    UnregisterClassW(wc.lpszClassName, g_module);
}

void InstallExportHooks() {
    HMODULE dxgi = GetModuleHandleW(L"dxgi.dll");
    if (!dxgi) dxgi = LoadLibraryW(L"dxgi.dll");
    if (dxgi) {
        void* p0 = reinterpret_cast<void*>(GetProcAddress(dxgi, "CreateDXGIFactory"));
        void* p1 = reinterpret_cast<void*>(GetProcAddress(dxgi, "CreateDXGIFactory1"));
        void* p2 = reinterpret_cast<void*>(GetProcAddress(dxgi, "CreateDXGIFactory2"));
        if (p0) HookFunction<CreateDXGIFactoryFn>("CreateDXGIFactory", p0, reinterpret_cast<void*>(&CreateDXGIFactory_Detour), &g_originalCreateDXGIFactory);
        if (p1) HookFunction<CreateDXGIFactoryFn>("CreateDXGIFactory1", p1, reinterpret_cast<void*>(&CreateDXGIFactory1_Detour), &g_originalCreateDXGIFactory1);
        if (p2) HookFunction<CreateDXGIFactory2Fn>("CreateDXGIFactory2", p2, reinterpret_cast<void*>(&CreateDXGIFactory2_Detour), &g_originalCreateDXGIFactory2);
    }

    HMODULE d3d12 = GetModuleHandleW(L"d3d12.dll");
    if (!d3d12) d3d12 = LoadLibraryW(L"d3d12.dll");
    if (d3d12) {
        void* p = reinterpret_cast<void*>(GetProcAddress(d3d12, "D3D12CreateDevice"));
        if (p) HookFunction<D3D12CreateDeviceFn>("D3D12CreateDevice", p, reinterpret_cast<void*>(&D3D12CreateDevice_Detour), &g_originalD3D12CreateDevice);
    }
}

void InstallXInputHooks() {
    HMODULE xi14 = GetModuleHandleW(L"xinput1_4.dll");
    if (!xi14) xi14 = LoadLibraryW(L"xinput1_4.dll");
    if (xi14) {
        void* p = reinterpret_cast<void*>(GetProcAddress(xi14, "XInputGetState"));
        if (p) HookFunction<XInputGetStateFn>("XInputGetState (1_4)", p, reinterpret_cast<void*>(&XInputGetState14_Detour), &g_originalXInputGetState14);
        void* pex = reinterpret_cast<void*>(GetProcAddress(xi14, MAKEINTRESOURCEA(100)));
        if (pex) HookFunction<XInputGetStateFn>("XInputGetStateEx (1_4)", pex, reinterpret_cast<void*>(&XInputGetStateEx14_Detour), &g_originalXInputGetStateEx14);
    }
    // Older titles import xinput1_3; hook it when the game already loaded it.
    HMODULE xi13 = GetModuleHandleW(L"xinput1_3.dll");
    if (xi13) {
        void* p = reinterpret_cast<void*>(GetProcAddress(xi13, "XInputGetState"));
        if (p) HookFunction<XInputGetStateFn>("XInputGetState (1_3)", p, reinterpret_cast<void*>(&XInputGetState13_Detour), &g_originalXInputGetState13);
    }
}

void ApplyEnvironmentConfig() {
    // Read both LARP_* (upstream convention) and DONPOLLO_* overrides.
    auto get = [](const char* larp, const char* donpollo) {
        std::string v = EnvString(donpollo);
        if (v.empty()) v = EnvString(larp);
        return v;
    };

    std::string res = get("LARP_RESOLUTION", "DONPOLLO_RESOLUTION");
    if (!res.empty()) {
        unsigned w = 0, h = 0;
        if (sscanf_s(res.c_str(), "%ux%u", &w, &h) == 2) SetResolution(w, h);
    }
    std::string up = get("LARP_UPSCALER", "DONPOLLO_UPSCALER");
    if (!up.empty()) SetUpscaler(up.c_str());
    std::string fg = get("LARP_FRAME_GENERATION", "DONPOLLO_FRAMEGEN");
    if (!fg.empty()) SetFrameGeneration(fg.c_str());
    std::string console = get("LARP_CONSOLE", "DONPOLLO_CONSOLE");
    if (!console.empty()) Logf(1, "DonPollo: console preset=%s", console.c_str());
    std::string reflex = get("LARP_REFLEX", "DONPOLLO_REFLEX");
    if (!reflex.empty() && reflex != "0" && reflex != "false" && reflex != "off") SetReflex(true);
    std::string hdr = get("LARP_HDR", "DONPOLLO_HDR");
    if (hdr == "1" || hdr == "true" || hdr == "on") SetHDR(true);
    std::string ultrawide = get("LARP_ULTRAWIDE", "DONPOLLO_ULTRAWIDE");
    if (ultrawide == "1" || ultrawide == "true" || ultrawide == "on") SetUltrawide(true);
    std::string fps = get("LARP_FRAME_RATE", "DONPOLLO_FPS");
    if (!fps.empty()) Logf(1, "DonPollo: frame rate cap requested = %s fps", fps.c_str());
    std::string deadzone = get("LARP_DEADZONE", "DONPOLLO_DEADZONE");
    if (!deadzone.empty()) {
        try {
            g_padDeadzone.store(std::clamp(std::stof(deadzone), 0.0f, 0.5f));
        } catch (...) {
        }
    }
    std::string invertY = get("LARP_INVERT_Y", "DONPOLLO_INVERT_Y");
    if (invertY == "1" || invertY == "true" || invertY == "on") g_padInvertY.store(true);
    if (g_padDeadzone.load() >= 0.0f || g_padInvertY.load()) {
        Logf(1, "DonPollo: pad deadzone=%.3f invertY=%d", g_padDeadzone.load(), g_padInvertY.load() ? 1 : 0);
    }
}

// Install device/queue/command-list vtable hooks right after creation so hooks
// are active even when the object is created for the first time. These detours
// are called from the factory/device creation paths above.

} // namespace

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

bool Initialize(void* hModule) {
    if (g_initialized.exchange(true)) return true;
    g_module = static_cast<HMODULE>(hModule);

    Logf(1, "DonPollo %s initializing (pid=%lu)", Version(), GetCurrentProcessId());
    ApplyEnvironmentConfig();
    ScanKnownBackends();
    ApplyFeatureConfig();

    if (g_frameGenEnabled.load()) {
        FgInitialize(g_frameGenType.c_str());
    } else {
        g_fgState.store(0);
    }

    if (MH_Initialize() != MH_OK) {
        Logf(2, "DonPollo: MinHook initialization failed");
        g_initialized.store(false);
        return false;
    }
    g_mhInitialized.store(true);

    // 1) Hook swapchain Present/ResizeBuffers through the shared DXGI vtable.
    InstallSwapchainHooksFromDummy();

    // 2) Hook DXGI factory/D3D12 device exports. Detours capture objects and
    //    install the remaining vtable hooks on the objects they see.
    InstallExportHooks();

    // 3) Controller tuning (deadzone / Y inversion) through XInput.
    InstallXInputHooks();

    g_hooksInstalled = true;
    g_hooksReady.store(true);
    Logf(1, "DonPollo: hooks installed");
    return true;
}

void Shutdown() {
    if (!g_initialized.exchange(false)) return;
    g_hooksReady.store(false);

    // Stop the overlay window thread before any module it calls into is freed.
    if (g_overlayThread) {
        g_overlayStop.store(true);
        WaitForSingleObject(g_overlayThread, 2500);
        CloseHandle(g_overlayThread);
        g_overlayThread = nullptr;
        g_overlayHwnd = nullptr;
    }

    FgShutdown();

    if (g_mhInitialized.exchange(false)) {
        MH_DisableHook(MH_ALL_HOOKS);
        MH_Uninitialize();
    }

    {
        std::lock_guard<std::mutex> lock(g_pipelineMutex);
        if (g_pipelineLibrary) { g_pipelineLibrary->Release(); g_pipelineLibrary = nullptr; }
    }
    {
        std::lock_guard<std::mutex> lock(g_vramMutex);
        for (auto& kv : g_vramAllocs) {
            if (kv.second) kv.second->Release();
        }
        g_vramAllocs.clear();
    }
    {
        std::lock_guard<std::mutex> lock(g_objectMutex);
        if (g_swapchain) { g_swapchain->Release(); g_swapchain = nullptr; }
        if (g_device) { g_device->Release(); g_device = nullptr; }
    }
    Logf(1, "DonPollo: shutdown");
}

const char* Version() {
    return "0.2.0-unified-hooks";
}

void SetHookEnabled(const char* hookName, bool enabled) {
    if (!hookName) return;
    if (strcmp(hookName, "present") == 0) g_hookPresent.store(enabled);
    else if (strcmp(hookName, "execute_cmdlists") == 0) g_hookExecuteCommandLists.store(enabled);
    else if (strcmp(hookName, "draw_instanced") == 0 || strcmp(hookName, "draw_indexed") == 0) g_hookDraws.store(enabled);
    else if (strcmp(hookName, "dispatch") == 0) g_hookDraws.store(enabled);
    else if (strcmp(hookName, "copy_buffer") == 0 || strcmp(hookName, "copy_texture") == 0) g_hookCopy.store(enabled);
    else if (strcmp(hookName, "resource_barrier") == 0) g_hookBarriers.store(enabled);
}

bool IsReady() {
    return g_hooksReady.load();
}

bool IsHookEnabled(const char* hookName) {
    if (!hookName) return false;
    if (strcmp(hookName, "present") == 0) return g_hookPresent.load();
    if (strcmp(hookName, "execute_cmdlists") == 0) return g_hookExecuteCommandLists.load();
    if (strcmp(hookName, "draw_instanced") == 0 || strcmp(hookName, "draw_indexed") == 0) return g_hookDraws.load();
    if (strcmp(hookName, "dispatch") == 0) return g_hookDraws.load();
    if (strcmp(hookName, "copy_buffer") == 0 || strcmp(hookName, "copy_texture") == 0) return g_hookCopy.load();
    if (strcmp(hookName, "resource_barrier") == 0) return g_hookBarriers.load();
    return false;
}

void SetResolution(uint32_t width, uint32_t height) {
    g_resWidth.store(width);
    g_resHeight.store(height);
    Logf(1, "DonPollo: resolution set to %ux%u", width, height);
}

void SetUpscaler(const char* upscaler) {
    std::lock_guard<std::mutex> lock(g_configMutex);
    g_upscaler = upscaler ? upscaler : "auto";
    Logf(1, "DonPollo: upscaler configured = %s", g_upscaler.c_str());
}

void SetFrameGeneration(const char* mode) {
    std::string m = mode ? mode : "off";
    for (char& c : m) c = static_cast<char>(tolower(static_cast<unsigned char>(c)));
    bool enabled = !(m.empty() || m == "off" || m == "0" || m == "false");
    g_frameGenEnabled.store(enabled);
    if (enabled) {
        uint32_t mult = 2;
        if (m.find("3") != std::string::npos) mult = 3;
        else if (m.find("4") != std::string::npos) mult = 4;
        g_frameGenMode.store(mult);
    } else {
        g_frameGenMode.store(0);
    }
    {
        std::lock_guard<std::mutex> lock(g_configMutex);
        g_frameGenType = m;
    }
    Logf(1, "DonPollo: frame generation = %s", enabled ? m.c_str() : "off");
}

void SetReflex(bool enabled) {
    g_reflex.store(enabled);
    Logf(1, "DonPollo: reflex low-latency = %s", enabled ? "on" : "off");
}

void SetHDR(bool enabled) {
    g_hdr.store(enabled);
    Logf(1, "DonPollo: HDR = %s", enabled ? "on" : "off");
}

void SetUltrawide(bool enabled) {
    g_ultrawide.store(enabled);
    Logf(1, "DonPollo: ultrawide = %s", enabled ? "on" : "off");
}

void* VramAlloc(size_t size, size_t alignment, uint32_t heapFlags) {
    ID3D12Device* device = nullptr;
    {
        std::lock_guard<std::mutex> lock(g_objectMutex);
        device = g_device;
        if (device) device->AddRef();
    }
    if (!device) return nullptr;
    if (size == 0) { device->Release(); return nullptr; }

    // D3D12 committed resources are 64 KiB aligned; `alignment` is advisory.
    (void)alignment;
    D3D12_HEAP_PROPERTIES props{};
    props.Type = D3D12_HEAP_TYPE_DEFAULT;
    props.CreationNodeMask = 1;
    props.VisibleNodeMask = 1;

    D3D12_RESOURCE_DESC desc{};
    desc.Dimension = D3D12_RESOURCE_DIMENSION_BUFFER;
    desc.Alignment = 0;
    desc.Width = size;
    desc.Height = 1;
    desc.DepthOrArraySize = 1;
    desc.MipLevels = 1;
    desc.Format = DXGI_FORMAT_UNKNOWN;
    desc.SampleDesc.Count = 1;
    desc.Layout = D3D12_TEXTURE_LAYOUT_ROW_MAJOR;
    desc.Flags = D3D12_RESOURCE_FLAG_NONE;

    // Only pass through flags that are valid for committed resources.
    D3D12_HEAP_FLAGS flags = static_cast<D3D12_HEAP_FLAGS>(
        heapFlags & (D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS |
                     D3D12_HEAP_FLAG_ALLOW_ONLY_NON_RT_DS_TEXTURES |
                     D3D12_HEAP_FLAG_ALLOW_ONLY_RT_DS_TEXTURES));
    if (flags != D3D12_HEAP_FLAG_NONE) {
        // ALLOW_ONLY_BUFFERS requires matching buffer dimension, which we have.
        flags = D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS;
    }

    ID3D12Resource* res = nullptr;
    HRESULT hr = device->CreateCommittedResource(&props, flags, &desc,
                                                 D3D12_RESOURCE_STATE_COMMON, nullptr,
                                                 IID_PPV_ARGS(&res));
    device->Release();
    if (FAILED(hr) || !res) {
        Logf(2, "DonPollo: VRAM allocation of %zu bytes failed (hr=0x%08X)", size, static_cast<unsigned>(hr));
        return nullptr;
    }

    {
        std::lock_guard<std::mutex> lock(g_vramMutex);
        g_vramAllocs[res] = res;
        g_vramAllocated.fetch_add(size);
    }
    return res;
}

void VramFree(void* ptr) {
    if (!ptr) return;
    std::lock_guard<std::mutex> lock(g_vramMutex);
    auto it = g_vramAllocs.find(ptr);
    if (it != g_vramAllocs.end()) {
        if (it->second) it->second->Release();
        g_vramAllocs.erase(it);
    }
}

void VramGetStats(uint64_t* used, uint64_t* freeBytes, uint64_t* total) {
    uint64_t u = 0, f = 0, t = 0;
    ID3D12Device* device = nullptr;
    {
        std::lock_guard<std::mutex> lock(g_objectMutex);
        device = g_device;
        if (device) device->AddRef();
    }
    if (device) {
        // D3D12 devices do not expose IDXGIDevice (E_NOINTERFACE), so resolve
        // the DXGI adapter from the device LUID instead.
        IDXGIFactory4* factory4 = nullptr;
        IDXGIAdapter* adapter = nullptr;
        IDXGIAdapter3* adapter3 = nullptr;
        HRESULT hr = CreateDXGIFactory1(IID_PPV_ARGS(&factory4));
        if (FAILED(hr) || !factory4) {
            Logf(2, "DonPollo: VRAM stats: CreateDXGIFactory1 failed (hr=0x%08X)", static_cast<unsigned>(hr));
        } else {
            LUID luid = device->GetAdapterLuid();
            hr = factory4->EnumAdapterByLuid(luid, IID_PPV_ARGS(&adapter));
            if (FAILED(hr) || !adapter) {
                Logf(2, "DonPollo: VRAM stats: EnumAdapterByLuid failed (hr=0x%08X)", static_cast<unsigned>(hr));
            } else if (FAILED(hr = adapter->QueryInterface(IID_PPV_ARGS(&adapter3))) || !adapter3) {
                Logf(2, "DonPollo: VRAM stats: IDXGIAdapter3 unavailable (hr=0x%08X)", static_cast<unsigned>(hr));
            } else {
                // Dedicated GPUs report a useful LOCAL segment. Integrated
                // GPUs (Vega 8, Intel UHD) can report budget 0 there, so fall
                // back to NON_LOCAL and finally to the adapter description.
                DXGI_QUERY_VIDEO_MEMORY_INFO info{};
                hr = adapter3->QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &info);
                if (SUCCEEDED(hr) && info.Budget != 0) {
                    u = info.CurrentUsage;
                    t = info.Budget;
                    f = info.Budget > info.CurrentUsage ? info.Budget - info.CurrentUsage : 0;
                } else {
                    DXGI_QUERY_VIDEO_MEMORY_INFO shmem{};
                    if (SUCCEEDED(adapter3->QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL, &shmem)) &&
                        shmem.Budget != 0) {
                        u = shmem.CurrentUsage;
                        t = shmem.Budget;
                        f = shmem.Budget > shmem.CurrentUsage ? shmem.Budget - shmem.CurrentUsage : 0;
                    } else {
                        DXGI_ADAPTER_DESC desc{};
                        if (SUCCEEDED(adapter->GetDesc(&desc))) {
                            t = static_cast<uint64_t>(desc.DedicatedVideoMemory) + static_cast<uint64_t>(desc.SharedSystemMemory);
                            u = g_vramAllocated.load();
                            f = t > u ? t - u : 0;
                        }
                    }
                }
                const uint64_t usedMb = u / (1024 * 1024);
                const uint64_t totalMb = t / (1024 * 1024);
                const uint64_t prevUsed = g_vramUsedMb.exchange(usedMb);
                const uint64_t prevTotal = g_vramBudgetMb.exchange(totalMb);
                if (prevTotal == 0 || (prevUsed > usedMb ? prevUsed - usedMb : usedMb - prevUsed) >= 128) {
                    Logf(1, "DonPollo: VRAM budget=%llu MiB usage=%llu MiB free=%llu MiB",
                        static_cast<unsigned long long>(totalMb),
                        static_cast<unsigned long long>(usedMb),
                        static_cast<unsigned long long>(f / (1024 * 1024)));
                }
            }
        }
        if (adapter3) adapter3->Release();
        if (adapter) adapter->Release();
        if (factory4) factory4->Release();
        device->Release();
    }
    if (used) *used = u;
    if (freeBytes) *freeBytes = f;
    if (total) *total = t;
}

bool PipelineCacheLoad(const char* path) {
    if (!path || !*path) return false;
    std::ifstream in(path, std::ios::binary | std::ios::ate);
    if (!in) return false;
    std::streamsize size = in.tellg();
    if (size <= 0) return false;
    in.seekg(0, std::ios::beg);
    std::vector<uint8_t> blob(static_cast<size_t>(size));
    if (!in.read(reinterpret_cast<char*>(blob.data()), size)) return false;

    std::lock_guard<std::mutex> lock(g_pipelineMutex);
    g_pipelinePath = path;
    g_pipelinePendingBlob = blob;
    if (!g_pipelineLibrary) {
        ID3D12Device* device = nullptr;
        {
            std::lock_guard<std::mutex> olock(g_objectMutex);
            device = g_device;
            if (device) device->AddRef();
        }
        if (device) {
            ID3D12Device1* device1 = nullptr;
            if (SUCCEEDED(device->QueryInterface(IID_PPV_ARGS(&device1))) && device1) {
                ID3D12PipelineLibrary* lib = nullptr;
                HRESULT hr = device1->CreatePipelineLibrary(blob.data(), blob.size(), IID_PPV_ARGS(&lib));
                device1->Release();
                if (SUCCEEDED(hr) && lib) {
                    g_pipelineLibrary = lib;
                    Logf(1, "DonPollo: pipeline library loaded (%zu bytes)", blob.size());
                } else {
                    Logf(2, "DonPollo: CreatePipelineLibrary failed (hr=0x%08X)", static_cast<unsigned>(hr));
                }
            }
            device->Release();
        }
    }
    return true;
}

bool PipelineCacheSave(const char* path) {
    if (!path || !*path) return false;
    std::vector<uint8_t> out;
    {
        std::lock_guard<std::mutex> lock(g_pipelineMutex);
        if (g_pipelineLibrary) {
            SIZE_T size = g_pipelineLibrary->GetSerializedSize();
            if (size > 0) {
                out.resize(size);
                if (FAILED(g_pipelineLibrary->Serialize(out.data(), size))) out.clear();
            }
        }
        if (out.empty()) out = g_pipelinePendingBlob;
    }
    if (out.empty()) {
        // Nothing has been serialized yet; persist an empty marker so callers
        // can distinguish "no cache" from an I/O failure.
        out.clear();
    }
    std::ofstream f(path, std::ios::binary | std::ios::trunc);
    if (!f) return false;
    if (!out.empty()) f.write(reinterpret_cast<const char*>(out.data()), static_cast<std::streamsize>(out.size()));
    Logf(1, "DonPollo: pipeline cache saved (%zu bytes) to %s", out.size(), path);
    return f.good();
}

void PipelineCacheClear() {
    std::lock_guard<std::mutex> lock(g_pipelineMutex);
    g_pipelinePendingBlob.clear();
    if (!g_pipelinePath.empty()) {
        DeleteFileA(g_pipelinePath.c_str());
    }
    Logf(1, "DonPollo: pipeline cache cleared");
}

bool FgInitialize(const char* fgType) {
    std::lock_guard<std::mutex> lock(g_fgMutex);
    if (g_fgModule) return true;

    std::string forced;
    {
        std::lock_guard<std::mutex> flock(g_featureMutex);
        forced = g_features.fgBackend;
    }

    auto try_load = [&](const wchar_t* relative, const char* label) -> bool {
        std::wstring full = FindRuntimeFile(relative);
        if (full.empty()) return false;
        HMODULE mod = LoadLibraryW(full.c_str());
        if (!mod) {
            Logf(2, "DonPollo: %s found at %s but LoadLibrary failed error=%lu",
                label, WideToUtf8(full.c_str()).c_str(), GetLastError());
            return false;
        }
        g_fgModule = mod;
        g_fgBackendPath = full;
        g_fgBackendName = relative;
        g_backendModules.push_back(mod);
        RegisterBackend(relative, full);
        g_fgState.store(1);
        Logf(1, "DonPollo: frame generation backend loaded: %s (%s, request=%s)",
            WideToUtf8(full.c_str()).c_str(), label, fgType ? fgType : "auto");
        return true;
    };

    // Streamline needs its interposer beside the NGX DLSS-G plugin. Load the
    // interposer first so the plugin can resolve its exports.
    auto load_streamline = [&]() -> bool {
        std::wstring interposer = FindRuntimeFile(L"sl.interposer.dll");
        if (!interposer.empty()) {
            g_streamlineModule = LoadLibraryW(interposer.c_str());
            if (g_streamlineModule) {
                RegisterBackend(L"sl.interposer.dll", interposer);
                Logf(1, "DonPollo: Streamline interposer loaded: %s", WideToUtf8(interposer.c_str()).c_str());
            } else {
                Logf(2, "DonPollo: sl.interposer.dll LoadLibrary failed error=%lu", GetLastError());
            }
        }
        if (try_load(L"nvngx_dlssg.dll", "DLSS-G")) return true;
        if (try_load(L"streamline\\nvngx_dlssg.dll", "DLSS-G (streamline)")) return true;
        if (g_streamlineModule) {
            g_fgModule = g_streamlineModule;
            g_fgBackendPath = interposer;
            g_fgBackendName = L"sl.interposer.dll";
            g_fgState.store(1);
            Logf(1, "DonPollo: frame generation using the Streamline interposer");
            return true;
        }
        return false;
    };

    if (forced == "streamline") {
        if (load_streamline()) return true;
    } else if (forced == "sm86") {
        if (try_load(L"dlssg_sm86.dll", "DLSS-G SM86")) return true;
        if (try_load(L"dlssg_sm86\\version.dll", "DLSS-G SM86 (version.dll)")) return true;
        if (try_load(L"dlss-int8\\dlssg_sm86\\version.dll", "DLSS-G SM86 (INT8 package)")) return true;
    } else if (forced == "mfg") {
        if (try_load(L"MFGUnlocker.dll", "MFG Unlocker")) return true;
    } else if (forced == "opti") {
        if (try_load(L"OptiScaler.dll", "OptiScaler")) return true;
    } else if (forced == "fsr") {
        if (try_load(L"ffx_fsr3upscaler.dll", "FSR 3.1")) return true;
        if (try_load(L"amd_fidelityfx_framegeneration_dx12.dll", "FSR frame generation")) return true;
    } else if (forced == "xess") {
        if (try_load(L"libxess_fg.dll", "XeSS frame generation")) return true;
    } else {
        // auto: prefer the most capable real backend present.
        if (try_load(L"MFGUnlocker.dll", "MFG Unlocker")) return true;
        if (try_load(L"OptiScaler.dll", "OptiScaler")) return true;
        if (try_load(L"dlssg_sm86.dll", "DLSS-G SM86")) return true;
        if (try_load(L"dlssg_sm86\\version.dll", "DLSS-G SM86 (version.dll)")) return true;
        if (try_load(L"dlss-int8\\dlssg_sm86\\version.dll", "DLSS-G SM86 (INT8 package)")) return true;
        if (load_streamline()) return true;
        if (try_load(L"dlssg_to_fsr3_amd_is_better.dll", "DLSS-G to FSR3")) return true;
        if (try_load(L"nvngx_dlssg.dll", "DLSS-G")) return true;
        if (try_load(L"ffx_fsr3upscaler.dll", "FSR 3.1")) return true;
        if (try_load(L"amd_fidelityfx_framegeneration_dx12.dll", "FSR frame generation")) return true;
        if (try_load(L"libxess_fg.dll", "XeSS frame generation")) return true;
    }

    g_fgState.store(2);
    Logf(1, "DonPollo: no frame generation backend DLL found (MFGUnlocker/OptiScaler/SM86/Streamline/DLSS-G/FSR-FG/XeSS-FG); FG disabled");
    return false;
}

void FgShutdown() {
    std::lock_guard<std::mutex> lock(g_fgMutex);
    g_fgState.store(0);
    HMODULE foreground = g_fgModule;
    if (g_fgModule) {
        // Do not FreeLibrary a DLL that installed hooks in this process unless
        // it was loaded by us and is safe to unload; FreeLibrary keeps the
        // reference balanced when the backend has no active hooks.
        FreeLibrary(g_fgModule);
        g_fgModule = nullptr;
        g_fgBackendPath.clear();
        g_fgBackendName.clear();
    }
    for (HMODULE module : g_backendModules) {
        if (module && module != foreground) FreeLibrary(module);
    }
    g_backendModules.clear();
    if (g_streamlineModule && g_streamlineModule != foreground) {
        FreeLibrary(g_streamlineModule);
    }
    g_streamlineModule = nullptr;
    if (g_latewarpModule && g_latewarpModule != foreground) {
        FreeLibrary(g_latewarpModule);
    }
    g_latewarpModule = nullptr;
    if (g_neuralModule && g_neuralModule != foreground) {
        FreeLibrary(g_neuralModule);
    }
    g_neuralModule = nullptr;
}

void FgSetMode(uint32_t mode) {
    g_frameGenMode.store(mode);
    Logf(1, "DonPollo: frame generation mode set to %u", mode);
}

void GetTelemetry(Telemetry* out) {
    if (!out) return;
    out->fps = g_fps.load();
    out->p50_ms = g_frameTimeP50.load();
    out->p99_ms = g_frameTimeP99.load();
    out->presents = g_presentCount.load();
    out->draws = g_drawCount.load();
    out->dispatches = g_dispatchCount.load();
    out->vram_used = g_vramUsedMb.load() * 1024 * 1024;
    out->vram_budget = g_vramBudgetMb.load() * 1024 * 1024;
    out->process_ram_mb = g_processRamMb.load();
    out->process_commit_mb = g_processCommitMb.load();
    out->system_ram_free_mb = g_systemRamFreeMb.load();
    out->system_commit_free_mb = g_systemCommitFreeMb.load();
    out->frame_warp_state = g_frameWarpState.load();
    out->neural_state = g_neuralState.load();
    out->fg_state = g_fgState.load();
    {
        std::lock_guard<std::mutex> lock(g_backendMutex);
        out->backend_count = static_cast<int>(g_backends.size());
    }
}

void GetFeatureStatus(char* out, size_t capacity) {
    if (!out || capacity == 0) return;
    std::string backends;
    {
        std::lock_guard<std::mutex> lock(g_backendMutex);
        for (const auto& b : g_backends) {
            if (!backends.empty()) backends += ", ";
            backends += WideToUtf8(b.name.c_str());
            if (!b.version.empty()) backends += " " + b.version;
        }
    }
    if (backends.empty()) backends = "none";
    std::string fgMode;
    {
        std::lock_guard<std::mutex> lock(g_configMutex);
        fgMode = g_frameGenType.empty() ? "off" : g_frameGenType;
    }
    float reach = 1.9f;
    {
        std::lock_guard<std::mutex> lock(g_featureMutex);
        reach = g_features.frameWarpReach;
    }
    snprintf(out, capacity,
        "version=%s\n"
        "frame_warp=%s reach=%.2f\n"
        "neural_rendering=%s\n"
        "frame_generation=%s state=%s\n"
        "overlay=%s hotkeys=F9,F10 view_menu_chord=1 fullscreen_recoveries=%llu\n"
        "backends=%s",
        Version(),
        FrameWarpStateName(g_frameWarpState.load()), reach,
        NeuralStateName(g_neuralState.load()),
        fgMode.c_str(),
        g_fgState.load() == 1 ? "loaded" : (g_frameGenEnabled.load() ? "no backend" : "off"),
        g_overlayVisible.load() ? "visible" : "hidden",
        static_cast<unsigned long long>(g_fullscreenRecoveries.load()),
        backends.c_str());
}

void SetLogCallback(LogCallback callback) {
    std::lock_guard<std::mutex> lock(g_logMutex);
    g_logCallback = callback;
}

void Log(int level, const char* message) {
    if (!message) return;
    LogLine(level, message);
}

} // namespace donpollo
