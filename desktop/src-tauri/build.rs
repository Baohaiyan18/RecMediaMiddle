fn main() {
    // Mã commit để đối chiếu log/crash với mã nguồn. Bản build ngoài git ghi "unknown".
    let build = std::process::Command::new("git")
        .args(["rev-parse", "--short=10", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".into());
    println!("cargo:rustc-env=MIDDLE_BUILD={build}");
    // package.json là nguồn phiên bản duy nhất (tauri.conf.json trỏ tới nó).
    let package = std::fs::read_to_string("../package.json").expect("đọc ../package.json");
    let version = package
        .split_once("\"version\"")
        .and_then(|(_, rest)| rest.split('"').nth(1))
        .expect("package.json thiếu version")
        .to_owned();
    if version != env!("CARGO_PKG_VERSION") {
        println!(
            "cargo:warning=Phiên bản package.json {version} khác Cargo.toml {}; log dùng {version}",
            env!("CARGO_PKG_VERSION")
        );
    }
    println!("cargo:rustc-env=MIDDLE_VERSION={version}");
    println!("cargo:rerun-if-changed=../package.json");
    println!("cargo:rerun-if-changed=../../.git/HEAD");
    println!("cargo:rerun-if-changed=../../.git/index");
    tauri_build::build()
}
