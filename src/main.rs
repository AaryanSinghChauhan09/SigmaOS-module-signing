#![forbid(unsafe_code)]
use module_signing::*;

fn main() {
    let kver = std::process::Command::new("uname")
        .arg("-r")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    let cfg_path = format!("/boot/config-{kver}");
    let cfg = std::fs::read_to_string(&cfg_path).unwrap_or_default();
    println!("kernel: {kver}");
    for (k, _) in parse_config_sig(&cfg) {
        println!("  {k}");
    }
    println!("sig enforced: {}", sig_enforced(&cfg));

    let mods_dir = format!("/lib/modules/{kver}");
    let paths = find_modules(&mods_dir, 200);
    println!("modules found (cap 200): {}", paths.len());
    let infos = audit(&paths);
    let (signed, unsigned, signers) = summarize(&infos);
    println!("signed={signed} unsigned={unsigned} signers={signers:?}");
    for i in infos.iter().filter(|i| !i.signed).take(10) {
        println!("  UNSIGNED {}", i.module);
    }
}
