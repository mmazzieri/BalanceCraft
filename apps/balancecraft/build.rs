// The commit the build comes from, for the window title; and the icon and version details of
// balancecraft.exe, so that File Explorer, shortcuts and the taskbar show the program's own icon,
// the portable build included.
//
// The icon is left out for other targets. Without a resource compiler the build goes on with a
// warning, unless BALANCECRAFT_REQUIRE_WINRES is set, as the release packaging does.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rustc-env=BALANCECRAFT_COMMIT={}", commit());
    println!("cargo:rerun-if-changed=../../assets/app-icon/balancecraft.ico");
    println!("cargo:rerun-if-env-changed=BALANCECRAFT_REQUIRE_WINRES");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("../../assets/app-icon/balancecraft.ico")
        .set("ProductName", "BalanceCraft")
        .set("FileDescription", "BalanceCraft")
        .set("LegalCopyright", "MIT OR Apache-2.0")
        .set("OriginalFilename", "balancecraft.exe")
        .set("InternalName", "balancecraft");
    if let Err(e) = res.compile() {
        if std::env::var_os("BALANCECRAFT_REQUIRE_WINRES").is_some() {
            eprintln!("the Windows resources of balancecraft.exe could not be built: {e}");
            std::process::exit(1);
        }
        println!("cargo:warning=balancecraft.exe is built without its icon: {e}");
    }
}

/// The short commit this build comes from, which the window title shows next to the version;
/// empty when git or the repository is missing, as in a source archive. The build script runs
/// again when HEAD moves: a checkout changes HEAD, a commit changes the branch it names.
fn commit() -> String {
    let git = |args: &[&str]| -> String {
        std::process::Command::new("git")
            .args(args)
            .output()
            .ok()
            .filter(|out| out.status.success())
            .and_then(|out| String::from_utf8(out.stdout).ok())
            .map(|text| text.trim().to_owned())
            .unwrap_or_default()
    };
    let mut watched = vec!["HEAD".to_owned(), "packed-refs".to_owned()];
    let branch = git(&["symbolic-ref", "-q", "HEAD"]);
    if !branch.is_empty() {
        watched.push(branch);
    }
    for name in watched {
        let path = git(&["rev-parse", "--git-path", &name]);
        // A path that does not exist would make the script run at every build.
        if !path.is_empty() && std::path::Path::new(&path).exists() {
            println!("cargo:rerun-if-changed={path}");
        }
    }
    git(&["rev-parse", "--short=7", "HEAD"])
}
