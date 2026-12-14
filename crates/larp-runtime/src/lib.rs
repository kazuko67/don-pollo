//! larp-runtime: Entry point, CLI, environment variables, game launch

#![warn(missing_docs)]

pub mod cli;
pub mod env;

pub use cli::{Cli, Commands};
pub use env::EnvVars;

use anyhow::Result;
use std::path::PathBuf;
use std::os::windows::ffi::OsStrExt;
use std::ffi::OsStr;

// Windows API imports for DLL injection
#[link(name = "kernel32")]
extern "system" {
    fn CreateProcessW(
        lpApplicationName: *const u16,
        lpCommandLine: *mut u16,
        lpProcessAttributes: *mut std::ffi::c_void,
        lpThreadAttributes: *mut std::ffi::c_void,
        bInheritHandles: i32,
        dwCreationFlags: u32,
        lpEnvironment: *mut std::ffi::c_void,
        lpCurrentDirectory: *const u16,
        lpStartupInfo: *mut STARTUPINFOW,
        lpProcessInformation: *mut PROCESS_INFORMATION,
    ) -> i32;

    fn VirtualAllocEx(
        hProcess: *mut std::ffi::c_void,
        lpAddress: *mut std::ffi::c_void,
        dwSize: usize,
        flAllocationType: u32,
        flProtect: u32,
    ) -> *mut std::ffi::c_void;

    fn WriteProcessMemory(
        hProcess: *mut std::ffi::c_void,
        lpBaseAddress: *mut std::ffi::c_void,
        lpBuffer: *const std::ffi::c_void,
        nSize: usize,
        lpNumberOfBytesWritten: *mut usize,
    ) -> i32;

    fn GetProcAddress(hModule: *mut std::ffi::c_void, lpProcName: *const u8) -> *mut std::ffi::c_void;
    fn CreateRemoteThread(
        hProcess: *mut std::ffi::c_void,
        lpThreadAttributes: *mut std::ffi::c_void,
        dwStackSize: usize,
        lpStartAddress: *mut std::ffi::c_void,
        lpParameter: *mut std::ffi::c_void,
        dwCreationFlags: u32,
        lpThreadId: *mut u32,
    ) -> *mut std::ffi::c_void;

    fn WaitForSingleObject(hHandle: *mut std::ffi::c_void, dwMilliseconds: u32) -> u32;
    fn CloseHandle(hObject: *mut std::ffi::c_void) -> i32;
    fn ResumeThread(hThread: *mut std::ffi::c_void) -> u32;
    fn GetModuleHandleW(lpModuleName: *const u16) -> *mut std::ffi::c_void;
}

// Windows API constants
const CREATE_SUSPENDED: u32 = 0x00000004;
const MEM_COMMIT: u32 = 0x1000;
const MEM_RESERVE: u32 = 0x2000;
const PAGE_READWRITE: u32 = 0x04;
const INFINITE: u32 = 0xFFFFFFFF;

#[repr(C)]
struct STARTUPINFOW {
    cb: u32,
    lpReserved: *mut u16,
    lpDesktop: *mut u16,
    lpTitle: *mut u16,
    dwX: u32,
    dwY: u32,
    dwXSize: u32,
    dwYSize: u32,
    dwXCountChars: u32,
    dwYCountChars: u32,
    dwFillAttribute: u32,
    dwFlags: u32,
    wShowWindow: u16,
    cbReserved2: u16,
    lpReserved2: *mut u8,
    hStdInput: *mut std::ffi::c_void,
    hStdOutput: *mut std::ffi::c_void,
    hStdError: *mut std::ffi::c_void,
}

#[repr(C)]
struct PROCESS_INFORMATION {
    hProcess: *mut std::ffi::c_void,
    hThread: *mut std::ffi::c_void,
    dwProcessId: u32,
    dwThreadId: u32,
}

/// Console preset emulated by Don Pollo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SeriesPreset {
    /// Xbox Series S
    SeriesS,
    /// Xbox Series X
    SeriesX,
}

/// Main runtime context
pub struct Runtime {
    config: RuntimeConfig,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RuntimeConfig {
    pub game_path: PathBuf,
    pub console: SeriesPreset,
    pub resolution: (u32, u32),
    pub fullscreen: bool,
    pub vsync: bool,
    pub fps_limit: Option<u32>,
    pub upscaler: String,
    pub upscaler_mode: String,
    pub frame_gen: bool,
    pub frame_gen_mode: String,
    pub reflex: bool,
    pub hdr: bool,
    pub ultrawide: bool,
    pub post_fx: PostFxConfig,
    pub language: String,
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PostFxConfig {
    pub motion_blur: bool,
    pub depth_of_field: bool,
    pub vignette: bool,
    pub aim_vignette: bool,
    pub dark_edges: bool,
    pub heat_haze: bool,
}

fn local_app_data() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        let base = local_app_data();
        Self {
            game_path: PathBuf::new(),
            console: SeriesPreset::SeriesS,
            resolution: (1920, 1080),
            fullscreen: true,
            vsync: false,
            fps_limit: None,
            upscaler: "auto".into(),
            upscaler_mode: "quality".into(),
            frame_gen: true,
            frame_gen_mode: "2x".into(),
            reflex: true,
            hdr: false,
            ultrawide: false,
            post_fx: PostFxConfig {
                motion_blur: true,
                depth_of_field: true,
                vignette: true,
                aim_vignette: true,
                dark_edges: true,
                heat_haze: true,
            },
            language: "auto".into(),
            data_dir: base.join("DonPollo/data"),
            cache_dir: base.join("DonPollo/cache"),
        }
    }
}

impl Runtime {
    pub fn new(config: RuntimeConfig) -> Result<Self> {
        Ok(Self { config })
    }

    pub async fn run(&mut self) -> Result<()> {
        tracing::info!(
            game = %self.config.game_path.display(),
            console = ?self.config.console,
            resolution = ?self.config.resolution,
            frame_generation = %self.config.frame_gen_mode,
            "Don Pollo runtime starting"
        );

        if self.config.game_path.as_os_str().is_empty() {
            anyhow::bail!("No game executable specified (use: don-pollo run <game.exe>)");
        }

        if !self.config.game_path.exists() {
            anyhow::bail!("Game executable not found: {}", self.config.game_path.display());
        }

        // Find the DLL to inject
        let dll_path = std::env::current_exe()?
            .parent()
            .unwrap()
            .join("don-pollo.dll");
        
        if !dll_path.exists() {
            anyhow::bail!("don-pollo.dll not found next to executable. The compatibility layer DLL is required for injection.");
        }

        tracing::info!("Injecting don-pollo.dll into game process...");
        self.inject_and_run(&dll_path).await
    }

    async fn inject_and_run(&self, dll_path: &PathBuf) -> Result<()> {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;

        let game_path = &self.config.game_path;
        let game_dir = game_path.parent().unwrap_or_else(|| std::path::Path::new("."));

        // Convert paths to wide strings
        let game_path_wide: Vec<u16> = OsStr::new(game_path).encode_wide().chain(Some(0)).collect();
        let dll_path_wide: Vec<u16> = OsStr::new(dll_path).encode_wide().chain(Some(0)).collect();
        let game_dir_wide: Vec<u16> = OsStr::new(game_dir).encode_wide().chain(Some(0)).collect();

        // Prepare startup info
        let mut startup_info: STARTUPINFOW = unsafe { std::mem::zeroed() };
        startup_info.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
        startup_info.dwFlags = 0;

        let mut process_info: PROCESS_INFORMATION = unsafe { std::mem::zeroed() };

        // Create process suspended
        let cmd_line = format!("\"{}\"", game_path.display());
        let mut cmd_line_wide: Vec<u16> = OsStr::new(&cmd_line).encode_wide().chain(Some(0)).collect();
        let dir_wide: Vec<u16> = OsStr::new(game_dir).encode_wide().chain(Some(0)).collect();

        let result = unsafe {
            CreateProcessW(
                std::ptr::null(),
                cmd_line_wide.as_mut_ptr(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                0,
                CREATE_SUSPENDED,
                std::ptr::null_mut(),
                dir_wide.as_ptr(),
                &mut startup_info,
                &mut process_info,
            )
        };

        if result == 0 {
            anyhow::bail!("Failed to create suspended process: {}", std::io::Error::last_os_error());
        }

        let h_process = process_info.hProcess;
        let h_thread = process_info.hThread;

        // Get LoadLibraryW address
        let kernel32 = unsafe { GetModuleHandleW(OsStr::new("kernel32.dll").encode_wide().chain(Some(0)).collect::<Vec<u16>>().as_ptr()) };
        let load_library_w = unsafe { GetProcAddress(kernel32, b"LoadLibraryW\0".as_ptr()) };

        if load_library_w.is_null() {
            unsafe { CloseHandle(h_process); CloseHandle(h_thread); }
            anyhow::bail!("Failed to get LoadLibraryW address");
        }

        // Allocate memory in target process for DLL path
        let dll_path_bytes = dll_path_wide.iter().flat_map(|&c| c.to_le_bytes()).collect::<Vec<u8>>();
        let alloc_size = dll_path_bytes.len();
        
        let remote_memory = unsafe {
            VirtualAllocEx(
                h_process,
                std::ptr::null_mut(),
                alloc_size,
                MEM_COMMIT | MEM_RESERVE,
                PAGE_READWRITE,
            )
        };

        if remote_memory.is_null() {
            unsafe { CloseHandle(h_process); CloseHandle(h_thread); }
            anyhow::bail!("Failed to allocate memory in target process: {}", std::io::Error::last_os_error());
        }

        // Write DLL path to target process memory
        let mut bytes_written = 0;
        let write_result = unsafe {
            WriteProcessMemory(
                h_process,
                remote_memory,
                dll_path_bytes.as_ptr() as *const std::ffi::c_void,
                alloc_size,
                &mut bytes_written,
            )
        };

        if write_result == 0 || bytes_written != alloc_size {
            unsafe { CloseHandle(h_process); CloseHandle(h_thread); }
            anyhow::bail!("Failed to write DLL path to target process: {}", std::io::Error::last_os_error());
        }

        // Create remote thread to call LoadLibraryW
        let h_remote_thread = unsafe {
            CreateRemoteThread(
                h_process,
                std::ptr::null_mut(),
                0,
                load_library_w,
                remote_memory,
                0,
                std::ptr::null_mut(),
            )
        };

        if h_remote_thread.is_null() {
            unsafe { CloseHandle(h_process); CloseHandle(h_thread); }
            anyhow::bail!("Failed to create remote thread: {}", std::io::Error::last_os_error());
        }

        // Wait for injection to complete
        unsafe { WaitForSingleObject(h_remote_thread, INFINITE); }

        // Clean up remote thread handle
        unsafe { CloseHandle(h_remote_thread); }

        // Resume main thread
        unsafe { ResumeThread(h_thread); }

        // Clean up
        unsafe { CloseHandle(h_thread); CloseHandle(h_process); }

        tracing::info!("DLL injected successfully, game running");
        Ok(())
    }

    pub fn config(&self) -> &RuntimeConfig { &self.config }
    pub fn config_mut(&mut self) -> &mut RuntimeConfig { &mut self.config }
}
