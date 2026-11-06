//! Build script: pick up the target VPP tree's cacheline size from the
//! vpp-sys build metadata (DEP_VPP_LOG2_CACHE_LINE) and publish it as a
//! rustc-cfg, so hand-written cacheline-aligned mirrors (plugin.rs) match
//! the headers this build actually compiles against.
use std::env;

fn main() {
    let log2 = env::var("DEP_VPP_LOG2_CACHE_LINE").expect(
        "vpp-sys build metadata DEP_VPP_LOG2_CACHE_LINE missing — rebuild vpp-sys \
         (its build.rs emits cargo:log2_cache_line from the generated bindings)",
    );
    let log2: u32 = log2
        .trim()
        .parse()
        .unwrap_or_else(|_| panic!("bad DEP_VPP_LOG2_CACHE_LINE value: {log2}"));
    println!("cargo:rustc-cfg=cache_line_{}", 1u32 << log2);
}
