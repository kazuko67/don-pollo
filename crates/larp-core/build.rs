//! Build script for larp-core
//! Builds the C++ don-pollo.dll using MSBuild when the `ffi` feature is enabled

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    // Only build C++ DLL when ffi feature is enabled
    if !cfg!(feature = "ffi") {
        println!("cargo:rerun-if-changed=build.rs");
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    // Find cpp directory at workspace root
    let cpp_dir = manifest_dir.join("..").join("..").join("..").join("cpp");

    // Always build Release for the C++ DLL (Debug CRT has linking issues)
    let profile = env::var("PROFILE").unwrap_or_else(|_| "release".to_string());
    let is_release = true;

    println!("cargo:warning=Building don-pollo.dll (ffi feature)...");
    println!("cargo:rerun-if-changed=../../../cpp/don-pollo.vcxproj");
    println!("cargo:rerun-if-changed=../../../cpp/src/entry.cpp");
    println!("cargo:rerun-if-changed=../../../cpp/include/don_pollo_exports.h");

    // Use MSBuild directly (CMake not available)
    let dll_path = if cpp_dir.join("don-pollo.vcxproj").exists() {
        build_with_msbuild(&cpp_dir, &out_dir, is_release)
    } else {
        panic!("C++ project not found in {}", cpp_dir.display());
    };

    // Copy DLL to output directory for easy access
    let target_dir = manifest_dir.join("..").join("..").join("..").join("target").join(&profile);
    std::fs::create_dir_all(&target_dir).ok();
    let target_dll = target_dir.join("don-pollo.dll");
    std::fs::copy(&dll_path, &target_dll).ok();

    // Also copy to workspace root for launcher
    let workspace_dll = manifest_dir.join("..").join("..").join("..").join("don-pollo.dll");
    std::fs::copy(&dll_path, &workspace_dll).ok();

    println!("cargo:rustc-env=DONPOLLO_DLL_PATH={}", dll_path.display());
    println!("cargo:rustc-link-search=native={}", dll_path.parent().unwrap().display());
    println!("cargo:rustc-link-lib=dylib=don-pollo");
}

fn build_with_msbuild(cpp_dir: &Path, out_dir: &Path, is_release: bool) -> PathBuf {
    let config = if is_release { "Release" } else { "Debug" };
    let sln = cpp_dir.join("DonPollo.sln");

    // Find MSBuild
    let msbuild = find_msbuild().expect("MSBuild not found. Install Visual Studio Build Tools.");

    let mut cmd = Command::new(msbuild);
    cmd.current_dir(cpp_dir)
        .arg("don-pollo.vcxproj")
        .arg(format!("/p:Configuration={}", config))
        .arg("/p:Platform=x64")
        .arg("/verbosity:minimal")
        .arg("/nologo");
    
    let status = cmd.status().expect("Failed to run msbuild");
    assert!(status.success(), "MSBuild failed");

    // Find the built DLL
    let config_dir = if is_release { "Release" } else { "Debug" };
    let dll_path = cpp_dir.join("bin").join(config_dir).join("don-pollo.dll");
    
    if !dll_path.exists() {
        // Try alternative locations
        let alt = cpp_dir.join(config_dir).join("don-pollo.dll");
        if alt.exists() {
            return alt;
        }
    }
    
    assert!(dll_path.exists(), "DLL not found at {}", dll_path.display());
    dll_path
}

fn find_msbuild() -> Option<String> {
    // Try common VS 2022 BuildTools locations
    let base_paths = [
        r"C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\MSBuild\Current\Bin\amd64\MSBuild.exe",
        r"C:\Program Files\Microsoft Visual Studio\2022\BuildTools\MSBuild\Current\Bin\amd64\MSBuild.exe",
        r"C:\Program Files (x86)\Microsoft Visual Studio\2022\Community\MSBuild\Current\Bin\amd64\MSBuild.exe",
        r"C:\Program Files\Microsoft Visual Studio\2022\Community\MSBuild\Current\Bin\amd64\MSBuild.exe",
        r"C:\Program Files (x86)\Microsoft Visual Studio\2022\Professional\MSBuild\Current\Bin\amd64\MSBuild.exe",
        r"C:\Program Files\Microsoft Visual Studio\2022\Professional\MSBuild\Current\Bin\amd64\MSBuild.exe",
        r"C:\Program Files (x86)\Microsoft Visual Studio\2022\Enterprise\MSBuild\Current\Bin\amd64\MSBuild.exe",
        r"C:\Program Files\Microsoft Visual Studio\2022\Enterprise\MSBuild\Current\Bin\amd64\MSBuild.exe",
    ];
    
    for path in &base_paths {
        if Path::new(path).exists() {
            return Some(path.to_string());
        }
    }
    
    // Try vswhere
    if let Ok(output) = Command::new("vswhere")
        .args(["-latest", "-products", "*", "-requires", "Microsoft.Component.MSBuild", "-find", r"MSBuild\**\Bin\amd64\MSBuild.exe"])
        .output() 
    {
        if output.status.success() {
            let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !path.is_empty() {
                return Some(path);
            }
        }
    }
    
    None
}