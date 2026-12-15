cmake_minimum_required(VERSION 3.20)
project(DonPollo LANGUAGES C CXX)

# Don Pollo - Unified C++ DLL for Xbox Series compatibility
# Combines: VODKA, LarpCity, larp-amd, MFG-Unlocker

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

# Windows SDK
set(CMAKE_SYSTEM_NAME Windows)
set(CMAKE_SYSTEM_VERSION 10.0)

# Configuration types
set(CMAKE_CONFIGURATION_TYPES "Debug;Release" CACHE STRING "" FORCE)
set(CMAKE_CONFIGURATION_TYPES "${CMAKE_CONFIGURATION_TYPES}" CACHE STRING "" FORCE)

# Output directories
set(CMAKE_RUNTIME_OUTPUT_DIRECTORY ${CMAKE_BINARY_DIR}/bin)
set(CMAKE_LIBRARY_OUTPUT_DIRECTORY ${CMAKE_BINARY_DIR}/bin)
set(CMAKE_ARCHIVE_OUTPUT_DIRECTORY ${CMAKE_BINARY_DIR}/lib)

# Platform toolset (use latest installed)
if(NOT CMAKE_GENERATOR_TOOLSET)
    set(CMAKE_GENERATOR_TOOLSET "v143" CACHE STRING "Platform toolset" FORCE)
endif()

# Architecture
if(NOT CMAKE_VS_PLATFORM_NAME)
    set(CMAKE_VS_PLATFORM_NAME "x64" CACHE STRING "Target platform" FORCE)
endif()

# Compiler flags
add_compile_options(
    $<$<CXX_COMPILER_ID:MSVC>:/W4 /permissive- /Zc:__cplusplus /Zc:inline /Zc:throwingNew>
    $<$<CXX_COMPILER_ID:GNU>:-Wall -Wextra -Wpedantic -Wno-unused-parameter>
)

# Release optimizations
set(CMAKE_CXX_FLAGS_RELEASE "${CMAKE_CXX_FLAGS_RELEASE} /O2 /Ob2 /Gy /GL")
set(CMAKE_CXX_FLAGS_DEBUG "${CMAKE_CXX_FLAGS_DEBUG} /Od /Zi /RTC1")

# Linker flags
set(CMAKE_EXE_LINKER_FLAGS_RELEASE "${CMAKE_EXE_LINKER_FLAGS_RELEASE} /LTCG")
set(CMAKE_SHARED_LINKER_FLAGS_RELEASE "${CMAKE_SHARED_LINKER_FLAGS_RELEASE} /LTCG")

# Include directories
include_directories(
    ${CMAKE_SOURCE_DIR}/include
    ${CMAKE_SOURCE_DIR}/third_party/minhook/include
    ${CMAKE_SOURCE_DIR}/src
)

# Find Windows SDK and DirectX
find_package(WindowsSDK REQUIRED)
find_package(DirectX REQUIRED)

# ============================================================================
# MinHook (static library)
# ============================================================================
add_library(minhook STATIC
    third_party/minhook/src/buffer.c
    third_party/minhook/src/hook.c
    third_party/minhook/src/trampoline.c
    third_party/minhook/src/hde/hde64.c
)
target_include_directories(minhook PUBLIC
    third_party/minhook/include
)
target_compile_definitions(minhook PRIVATE MINHOOK_EXPORTS)

# ============================================================================
# D3D12MemAlloc (static library)
# ============================================================================
add_library(d3d12ma STATIC
    src/vram/D3D12MemAlloc.cpp
    src/vram/shim.cpp
    src/vram/seh_guard.c
)
target_include_directories(d3d12ma PUBLIC
    ${CMAKE_SOURCE_DIR}/include
)
target_compile_definitions(d3d12ma PRIVATE
    D3D12MA_D3D12_HEADERS=1
    D3D12MA_DYNAMIC_VULKAN_FUNCTIONS=0
    D3D12MA_DYNAMIC_D3D12_FUNCTIONS=0
)

# ============================================================================
# Don Pollo Main DLL
# ============================================================================
add_library(don-pollo SHARED
    src/entry.cpp
    src/hooks/donpollo_hooks.cpp
)

target_link_libraries(don-pollo PRIVATE
    minhook
    d3d12ma
    d3d12
    d3d11
    dxgi
    dxguid
)

target_include_directories(don-pollo PRIVATE
    ${CMAKE_SOURCE_DIR}/include
    ${CMAKE_SOURCE_DIR}/src
)

target_compile_definitions(don-pollo PRIVATE
    DONPOLLO_EXPORTS
    _USRDLL
    WIN32_LEAN_AND_MEAN
    NOMINMAX
)

# Windows-specific settings
if(MSVC)
    target_link_libraries(don-pollo PRIVATE
        version.lib
        user32.lib
        kernel32.lib
    )
    # Set DLL entry point
    set_target_properties(don-pollo PROPERTIES
        LINK_FLAGS "/ENTRY:DllMain"
        SUFFIX ".dll"
    )
endif()

# Install targets
install(TARGETS don-pollo
    LIBRARY DESTINATION bin
    ARCHIVE DESTINATION lib
    RUNTIME DESTINATION bin
)

install(FILES
    include/don_pollo_exports.h
    DESTINATION include
)

# ============================================================================
# Testing (optional)
# ============================================================================
option(BUILD_TESTS "Build tests" OFF)
if(BUILD_TESTS)
    enable_testing()
    add_subdirectory(tests)
endif()