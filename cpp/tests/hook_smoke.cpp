// Don Pollo - Hook smoke test
//
// Loads don-pollo.dll into this process, then exercises the real D3D12 and
// DXGI paths the DLL hooks:
//   * D3D12CreateDevice          -> ID3D12Device capture + device vtable hooks
//   * CreateCommandQueue         -> ExecuteCommandLists hook
//   * CreateCommandList          -> Draw/Dispatch hooks
//   * D3D11 swapchain + Present  -> Present/ResizeBuffers hooks + FPS counter
//   * DonPollo_VRAM_GetStats     -> IDXGIAdapter3 video memory budget query
//
// With DONPOLLO_LOG_FILE set, the DLL log must show the hooks being installed
// and two live FPS samples that include the recorded draw/dispatch counts.
//
// Build (from a VS developer prompt):
//   cl /nologo /EHsc /std:c++20 /I..\include hook_smoke.cpp d3d11.lib d3d12.lib dxgi.lib user32.lib
//
// Usage:
//   hook_smoke.exe [path\to\don-pollo.dll]

#define WIN32_LEAN_AND_MEAN
#define NOMINMAX
#include <windows.h>
#include <d3d11.h>
#include <d3d12.h>
#include <dxgi.h>

#include "../include/don_pollo_exports.h"

#include <cstdio>
#include <cstdint>

#pragma comment(lib, "d3d11.lib")
#pragma comment(lib, "d3d12.lib")
#pragma comment(lib, "dxgi.lib")
#pragma comment(lib, "user32.lib")

static LRESULT CALLBACK WndProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_DESTROY) { PostQuitMessage(0); return 0; }
    return DefWindowProcW(hwnd, msg, wp, lp);
}

static void ExerciseD3D12() {
    ID3D12Device* device = nullptr;
    HRESULT hr = D3D12CreateDevice(nullptr, D3D_FEATURE_LEVEL_11_0, IID_PPV_ARGS(&device));
    if (FAILED(hr) || !device) {
        std::printf("WARN: D3D12CreateDevice hr=0x%08X\n", static_cast<unsigned>(hr));
        return;
    }
    std::printf("OK: D3D12 device created\n");

    D3D12_COMMAND_QUEUE_DESC qd{};
    qd.Type = D3D12_COMMAND_LIST_TYPE_DIRECT;
    ID3D12CommandQueue* queue = nullptr;
    hr = device->CreateCommandQueue(&qd, IID_PPV_ARGS(&queue));
    if (FAILED(hr) || !queue) {
        std::printf("WARN: CreateCommandQueue hr=0x%08X\n", static_cast<unsigned>(hr));
        device->Release();
        return;
    }

    ID3D12CommandAllocator* allocator = nullptr;
    hr = device->CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT, IID_PPV_ARGS(&allocator));
    if (SUCCEEDED(hr) && allocator) {
        // Empty list: safe to execute and proves the ExecuteCommandLists detour.
        ID3D12GraphicsCommandList* empty = nullptr;
        hr = device->CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, allocator, nullptr, IID_PPV_ARGS(&empty));
        if (SUCCEEDED(hr) && empty) {
            empty->Close();
            ID3D12CommandList* lists[] = { empty };
            queue->ExecuteCommandLists(1, lists);
            std::printf("OK: executed an empty D3D12 command list\n");

            ID3D12Fence* fence = nullptr;
            if (SUCCEEDED(device->CreateFence(0, D3D12_FENCE_FLAG_NONE, IID_PPV_ARGS(&fence))) && fence) {
                HANDLE event = CreateEventW(nullptr, FALSE, FALSE, nullptr);
                queue->Signal(fence, 1);
                if (fence->GetCompletedValue() < 1 && event) {
                    fence->SetEventOnCompletion(1, event);
                    WaitForSingleObject(event, 2000);
                }
                if (event) CloseHandle(event);
                fence->Release();
            }
            empty->Release();
        }

        // Record draws/dispatches on a second list but never execute it. The
        // recording itself exercises the Draw/Dispatch detours.
        ID3D12GraphicsCommandList* record = nullptr;
        hr = device->CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, allocator, nullptr, IID_PPV_ARGS(&record));
        if (SUCCEEDED(hr) && record) {
            record->DrawInstanced(3, 1, 0, 0);
            record->Dispatch(1, 1, 1);
            record->Close();
            std::printf("OK: recorded draw+dispatch (counters exposed in FPS log)\n");
            record->Release();
        }
        allocator->Release();
    }
    queue->Release();
    device->Release();
}

int main(int argc, char** argv) {
    const char* dllPath = argc > 1 ? argv[1] : "don-pollo.dll";

    HMODULE dll = LoadLibraryA(dllPath);
    if (!dll) {
        std::printf("FAIL: LoadLibraryA(%s) error=%lu\n", dllPath, GetLastError());
        return 2;
    }
    std::printf("OK: loaded %s\n", dllPath);

    // Hook installation runs on the DLL worker thread and can take ~1s while
    // MinHook resolves each detour; wait until it reports ready.
    using IsReadyFn = bool (*)();
    auto isReady = reinterpret_cast<IsReadyFn>(GetProcAddress(dll, "DonPollo_IsReady"));
    if (!isReady) {
        std::printf("FAIL: DonPollo_IsReady export missing\n");
        return 5;
    }
    for (int i = 0; i < 100 && !isReady(); ++i) {
        Sleep(100);
    }
    if (!isReady()) {
        std::printf("FAIL: hooks not ready after 10s\n");
        return 5;
    }
    std::printf("OK: DLL hooks ready\n");

    using FeatureStatusFn = void (*)(char*, size_t);
    auto featureStatus = reinterpret_cast<FeatureStatusFn>(GetProcAddress(dll, "DonPollo_GetFeatureStatus"));
    if (featureStatus) {
        char status[2048] = {};
        featureStatus(status, sizeof(status));
        std::printf("OK: feature status\n%s\n", status);
    } else {
        std::printf("FAIL: DonPollo_GetFeatureStatus export missing\n");
        return 5;
    }

    using IsHookEnabledFn = bool (*)(const char*);
    auto isHookEnabled = reinterpret_cast<IsHookEnabledFn>(GetProcAddress(dll, "DonPollo_IsHookEnabled"));
    if (isHookEnabled) {
        std::printf("OK: present hook enabled=%d\n", isHookEnabled("present") ? 1 : 0);
    }

    ExerciseD3D12();

    using VramStatsFn = void (*)(uint64_t*, uint64_t*, uint64_t*);
    auto vramStats = reinterpret_cast<VramStatsFn>(GetProcAddress(dll, "DonPollo_VRAM_GetStats"));
    if (vramStats) {
        uint64_t used = 0, freeBytes = 0, total = 0;
        vramStats(&used, &freeBytes, &total);
        std::printf("OK: VRAM used=%llu MiB free=%llu MiB budget=%llu MiB\n",
                    static_cast<unsigned long long>(used / (1024 * 1024)),
                    static_cast<unsigned long long>(freeBytes / (1024 * 1024)),
                    static_cast<unsigned long long>(total / (1024 * 1024)));
    }

    WNDCLASSEXW wc{};
    wc.cbSize = sizeof(wc);
    wc.lpfnWndProc = WndProc;
    wc.hInstance = GetModuleHandleW(nullptr);
    wc.lpszClassName = L"DonPolloSmokeWindow";
    RegisterClassExW(&wc);
    HWND hwnd = CreateWindowExW(0, wc.lpszClassName, L"Don Pollo Smoke", WS_OVERLAPPEDWINDOW,
                                50, 50, 320, 240, nullptr, nullptr, wc.hInstance, nullptr);
    if (!hwnd) { std::printf("FAIL: CreateWindowExW\n"); return 3; }
    ShowWindow(hwnd, SW_SHOW);

    DXGI_SWAP_CHAIN_DESC sd{};
    sd.BufferCount = 2;
    sd.BufferDesc.Width = 320;
    sd.BufferDesc.Height = 240;
    sd.BufferDesc.Format = DXGI_FORMAT_R8G8B8A8_UNORM;
    sd.BufferUsage = DXGI_USAGE_RENDER_TARGET_OUTPUT;
    sd.OutputWindow = hwnd;
    sd.SampleDesc.Count = 1;
    sd.Windowed = TRUE;
    sd.SwapEffect = DXGI_SWAP_EFFECT_FLIP_DISCARD;

    ID3D11Device* dev = nullptr;
    ID3D11DeviceContext* ctx = nullptr;
    IDXGISwapChain* sc = nullptr;
    D3D_FEATURE_LEVEL fl{};
    HRESULT hr = D3D11CreateDeviceAndSwapChain(
        nullptr, D3D_DRIVER_TYPE_HARDWARE, nullptr, 0, nullptr, 0, D3D11_SDK_VERSION,
        &sd, &sc, &dev, &fl, &ctx);
    if (FAILED(hr)) {
        std::printf("WARN: hardware device failed (hr=0x%08X), trying WARP\n", static_cast<unsigned>(hr));
        sd.SwapEffect = DXGI_SWAP_EFFECT_DISCARD;
        sd.BufferCount = 1;
        hr = D3D11CreateDeviceAndSwapChain(
            nullptr, D3D_DRIVER_TYPE_WARP, nullptr, 0, nullptr, 0, D3D11_SDK_VERSION,
            &sd, &sc, &dev, &fl, &ctx);
    }
    if (FAILED(hr) || !sc) {
        std::printf("FAIL: D3D11CreateDeviceAndSwapChain hr=0x%08X\n", static_cast<unsigned>(hr));
        return 4;
    }
    std::printf("OK: swapchain created (%ux%u)\n", sd.BufferDesc.Width, sd.BufferDesc.Height);

    // Present at ~60 Hz for ~2.2 seconds so the DLL records two FPS samples.
    int presented = 0;
    ULONGLONG start = GetTickCount64();
    while (GetTickCount64() - start < 2200) {
        hr = sc->Present(1, 0);
        if (FAILED(hr)) {
            std::printf("WARN: Present hr=0x%08X\n", static_cast<unsigned>(hr));
            break;
        }
        ++presented;
        MSG msg;
        while (PeekMessageW(&msg, nullptr, 0, 0, PM_REMOVE)) {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    std::printf("OK: presented %d frames\n", presented);

    auto telemetry = reinterpret_cast<decltype(&DonPollo_GetTelemetry)>(GetProcAddress(dll, "DonPollo_GetTelemetry"));
    if (telemetry) {
        DonPolloTelemetry stats{};
        telemetry(&stats);
        std::printf("OK: telemetry fps=%u p50=%.1fms p99=%.1fms ram=%lluMiB commit=%lluMiB warp=%d nr=%d fg=%d backends=%d\n",
                    stats.fps, stats.p50_ms, stats.p99_ms,
                    static_cast<unsigned long long>(stats.process_ram_mb),
                    static_cast<unsigned long long>(stats.process_commit_mb),
                    stats.frame_warp_state, stats.neural_state, stats.fg_state, stats.backend_count);
        if (stats.fps == 0 || stats.presents == 0) {
            std::printf("FAIL: telemetry is empty\n");
            return 6;
        }
    } else {
        std::printf("FAIL: DonPollo_GetTelemetry export missing\n");
        return 6;
    }

    ctx->Release();
    dev->Release();
    sc->Release();
    DestroyWindow(hwnd);
    return 0;
}
