use pkg_config::{Config as PkgConfig, Library};
use std::{env, fs, path::PathBuf};

const VERSION: &str = "1.3.0";

const SOURCES: &[&str] = &[
    "src/virglrenderer.c",
    "src/virgl_context.c",
    "src/virgl_fence.c",
    "src/virgl_iov.c",
    "src/virgl_resource.c",
    "src/virgl_util.c",
    "src/drm/drm_context.c",
    "src/drm/drm_fence.c",
    "src/drm/drm_renderer.c",
    "src/drm/drm_util.c",
    "src/drm/amdgpu/amdgpu_renderer.c",
    "src/drm/i915/i915_ccmd.c",
    "src/drm/i915/i915_object.c",
    "src/drm/i915/i915_resource.c",
    "src/drm/i915/i915_renderer.c",
    "src/mesa/util/anon_file.c",
    "src/mesa/util/bitscan.c",
    "src/mesa/util/hash_table.c",
    "src/mesa/util/os_file.c",
    "src/mesa/util/os_misc.c",
    "src/mesa/util/ralloc.c",
    "src/mesa/util/u_cpu_detect.c",
    "src/mesa/util/u_debug.c",
    "src/mesa/util/u_hash_table.c",
    "src/mesa/util/u_math.c",
];

fn main() {
    println!("cargo:rerun-if-env-changed=VIRGLRENDERER_ROOT");

    let root = find_root();
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is not set"));
    let target_os = env::var("CARGO_CFG_TARGET_OS").expect("CARGO_CFG_TARGET_OS is not set");
    assert_eq!(target_os, "linux", "this build script only supports Linux");

    let arch = env::var("CARGO_CFG_TARGET_ARCH").expect("CARGO_CFG_TARGET_ARCH is not set");
    let profile = env::var("PROFILE").expect("PROFILE is not set");

    let config = out.join("config.h");
    fs::write(&config, config_header(&arch, &profile)).expect("write config.h");
    fs::write(out.join("virgl-version.h"), version_header()).expect("write virgl-version.h");

    let drm = probe("libdrm", "2.4.50");
    let amdgpu = probe("libdrm_amdgpu", "2.4.121");

    let mut build = cc::Build::new();
    build
        .include(&out)
        .include(root.join("include"))
        .include(root.join("src"))
        .include(root.join("src/mesa"))
        .include(root.join("src/mesa/compat"))
        .include(root.join("src/mesa/pipe"))
        .include(root.join("src/mesa/util"))
        .include(root.join("src/venus"))
        .include(root.join("src/drm"))
        .include(root.join("src/drm/drm-uapi"))
        .flag("-std=gnu11")
        .flag("-fno-strict-aliasing")
        .flag("-fvisibility=hidden")
        .flag("-fPIC")
        .flag("-pthread")
        .flag("-imacros")
        .flag(&config)
        .flag("-Wno-macro-redefined")
        .flag("-Wno-missing-field-initializers")
        .define("HAVE_CONFIG_H", "1")
        .define("_FILE_OFFSET_BITS", "64");

    for library in [&drm, &amdgpu] {
        for path in &library.include_paths {
            build.include(path);
        }
        for (name, value) in &library.defines {
            build.define(name, value.as_deref());
        }
    }

    for source in SOURCES {
        build.file(root.join(source));
    }

    println!("cargo:rerun-if-changed={}", root.join("src").display());
    println!("cargo:rerun-if-changed={}", root.join("include").display());

    build.compile("virglrenderer");

    // Emit dependencies after the archive so static link order is correct.
    emit_library(&amdgpu);
    emit_library(&drm);
    println!("cargo:rustc-link-lib=m");
    println!("cargo:rustc-link-lib=pthread");
    println!("cargo:rustc-link-lib=dl");
}

fn find_root() -> PathBuf {
    if let Some(root) = env::var_os("VIRGLRENDERER_ROOT") {
        return PathBuf::from(root);
    }

    let manifest =
        PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR is not set"));
    manifest.join("../virglrenderer")
}

fn probe(name: &str, minimum_version: &str) -> Library {
    PkgConfig::new()
        .atleast_version(minimum_version)
        .statik(false)
        .cargo_metadata(false)
        .probe(name)
        .unwrap_or_else(|error| panic!("failed to find {name} >= {minimum_version}: {error}"))
}

fn emit_library(library: &Library) {
    for path in &library.link_paths {
        println!("cargo:rustc-link-search=native={}", path.display());
    }
    for name in &library.libs {
        println!("cargo:rustc-link-lib={name}");
    }
    for path in &library.link_files {
        println!("cargo:rustc-link-arg={}", path.display());
    }
    for args in &library.ld_args {
        println!("cargo:rustc-link-arg=-Wl,{}", args.join(","));
    }
}

fn config_header(arch: &str, profile: &str) -> String {
    let pipe_arch = match arch {
        "x86_64" => "PIPE_ARCH_X86_64",
        "aarch64" => "PIPE_ARCH_AARCH64",
        other => panic!("unsupported target architecture: {other}"),
    };

    let mut header = String::from(
        "#ifndef VIRGLRENDERER_BUILD_CONFIG_H\n\
         #define VIRGLRENDERER_BUILD_CONFIG_H\n",
    );
    header.push_str(&format!("#define VERSION \"{VERSION}\"\n"));
    header.push_str("#define _GNU_SOURCE 1\n");
    header.push_str("#define VIRGL_RENDERER_UNSTABLE_APIS 1\n");

    for name in [
        "BSWAP32",
        "BSWAP64",
        "CLZ",
        "CLZLL",
        "EXPECT",
        "FFS",
        "FFSLL",
        "POPCOUNT",
        "POPCOUNTLL",
        "TYPES_COMPATIBLE_P",
        "UNREACHABLE",
    ] {
        header.push_str(&format!("#define HAVE___BUILTIN_{name} 1\n"));
    }

    for name in [
        "CONST",
        "FLATTEN",
        "FORMAT",
        "MALLOC",
        "NORETURN",
        "PACKED",
        "PURE",
        "RETURNS_NONNULL",
        "UNUSED",
        "WARN_UNUSED_RESULT",
        "WEAK",
    ] {
        header.push_str(&format!("#define HAVE_FUNC_ATTRIBUTE_{name} 1\n"));
    }

    for name in [
        "MEMFD_CREATE",
        "STRTOK_R",
        "TIMESPEC_GET",
        "SYS_UIO_H",
        "PTHREAD",
        "PTHREAD_SETAFFINITY",
        "EVENTFD_H",
        "DMABUF_H",
        "LINUX_UDMABUF_H",
        "DLFCN_H",
    ] {
        header.push_str(&format!("#define HAVE_{name} 1\n"));
    }

    header.push_str(
        "#define ENABLE_DRM 1\n\
         #define ENABLE_DRM_AMDGPU 1\n\
         #define ENABLE_DRM_I915 1\n\
         #define ENABLE_LIBDRM 1\n",
    );
    header.push_str(&format!(
        "#define UTIL_ARCH_LITTLE_ENDIAN 1\n\
         #define UTIL_ARCH_BIG_ENDIAN 0\n\
         #define {pipe_arch} 1\n"
    ));

    if profile == "debug" {
        header.push_str("#define DEBUG 1\n");
    } else {
        header.push_str("#define NDEBUG 1\n");
    }

    header.push_str("#endif\n");
    header
}

fn version_header() -> String {
    let mut parts = VERSION.split('.');
    let major = parts.next().expect("missing major version");
    let minor = parts.next().expect("missing minor version");
    let micro = parts.next().expect("missing micro version");
    assert!(parts.next().is_none(), "invalid VERSION");

    format!(
        r#"#ifndef VIRGL_VERSION_H
#define VIRGL_VERSION_H
#define VIRGL_MAJOR_VERSION ({major})
#define VIRGL_MINOR_VERSION ({minor})
#define VIRGL_MICRO_VERSION ({micro})
#define VIRGL_CHECK_VERSION(major,minor,micro) \
  (VIRGL_MAJOR_VERSION > (major) || \
   VIRGL_MAJOR_VERSION == (major) && VIRGL_MINOR_VERSION > (minor) || \
   VIRGL_MAJOR_VERSION == (major) && VIRGL_MINOR_VERSION == (minor) && VIRGL_MICRO_VERSION >= (micro))
#endif /* VIRGL_VERSION_H */
"#
    )
}
