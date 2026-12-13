//! Build script: pick up the target VPP tree's cacheline size from the
//! vpp-sys build metadata (DEP_VPP_LOG2_CACHE_LINE) and publish it as a
//! rustc-cfg, so hand-written cacheline-aligned mirrors (plugin.rs) match
//! the headers this build actually compiles against. Also publish the
//! vlib_error_desc_t shape (DEP_VPP_ERROR_DESC_UNIT / DEP_VPP_ERROR_COUNTERS_UNION,
//! 27.02-rc0~1580 counter-unit rework) so node.rs drives both layouts.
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
    if env::var_os("DEP_VPP_ERROR_DESC_UNIT").is_some() {
        println!("cargo:rustc-cfg=vpp_error_desc_unit");
    }
    if env::var_os("DEP_VPP_ERROR_COUNTERS_UNION").is_some() {
        println!("cargo:rustc-cfg=vpp_error_counters_union");
    }
}
