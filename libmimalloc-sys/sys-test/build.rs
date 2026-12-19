use std::env;

fn main() {
    let cargo_manifest_dir = env!("CARGO_MANIFEST_DIR");
    let mut cfg = ctest2::TestGenerator::new();
    for feature in ["secure", "extended", "arena"] {
        if env::var_os(format!("CARGO_FEATURE_{}", feature.to_uppercase())).is_some() {
            cfg.cfg("feature", Some(feature));
        }
    }
    cfg.header("mimalloc.h")
        .header("mimalloc-stats.h")
        .include(format!("{cargo_manifest_dir}/../c_src/mimalloc/v3/include"))
        .skip_signededness(|c| c.ends_with("_t") || c.ends_with("_e"))
        // C declares callback function types and passes pointers to them.
        .type_name(|ty, _, _| match ty {
            t if t.ends_with("_fun") => format!("{t}*"),
            t => t.to_string(),
        });

    cfg.generate("../src/lib.rs", "all.rs");
}
