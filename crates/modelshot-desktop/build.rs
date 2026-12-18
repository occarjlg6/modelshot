use std::{env, fs, path::PathBuf, process::Command};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=assets/modelshot.ico");
    println!("cargo::rerun-if-changed=assets/modelshot.rc");
    if !cfg!(windows) || !env::var("TARGET")?.ends_with("windows-msvc") {
        return Ok(());
    }

    // Use the resource compiler in the installed Windows SDK, even when
    // cargo was started outside a Visual Studio developer shell.
    let compiler = find_msvc_tools::find_windows_sdk(&env::var("CARGO_CFG_TARGET_ARCH")?)
        .and_then(|sdk| sdk.path().map(|p| p.join("rc.exe")).find(|p| p.is_file()))
        .ok_or("Install a Windows SDK with rc.exe to build the MSVC desktop app.")?;
    let out = PathBuf::from(env::var("OUT_DIR")?);
    let version = env!("CARGO_PKG_VERSION");
    let source = include_str!("assets/modelshot.rc")
        .replace("@NUMERIC@", &version.replace('.', ","))
        .replace("@VERSION@", version);
    let input = out.join("modelshot.rc");
    let resource = out.join("modelshot.res");
    fs::write(&input, source)?;
    let status = Command::new(compiler)
        .current_dir("assets")
        .args(["/nologo", "/fo"])
        .arg(&resource)
        .arg(input)
        .status()?;
    if !status.success() {
        return Err("Failed to compile Modelshot's Windows icon and version info.".into());
    }
    println!(
        "cargo::rustc-link-arg-bin=modelshot-desktop={}",
        resource.display()
    );
    Ok(())
}
