//! Ghostty custom shaders: a small curated catalog of popular community
//! shaders, plus the config logic to install and activate one.
//!
//! hauntty never bundles shader source. Many community shaders are Shadertoy
//! ports under their own (often non-commercial or share-alike) licenses, so the
//! files are downloaded on demand from their upstream repositories (see
//! `fetch::download_shader`). Every entry is pinned to a commit so the bytes a
//! user gets are the bytes that were reviewed.
//!
//! Only one shader is managed at a time. Ghostty can stack several
//! `custom-shader` lines; hauntty refuses to replace such a stack rather than
//! silently collapsing it to a single entry.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Context, Result};

use crate::config::{ConfigDocument, Line};

/// The Ghostty config key that loads a shader.
pub const CONFIG_KEY: &str = "custom-shader";

/// Largest shader file hauntty will accept from the network.
pub const MAX_SHADER_BYTES: usize = 1024 * 1024;

/// What a shader affects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShaderKind {
    /// Animates the cursor as you type and move (trails, smears, ripples).
    Cursor,
    /// Post-processes the whole terminal (CRT, bloom, backgrounds).
    Screen,
}

impl ShaderKind {
    pub fn label(self) -> &'static str {
        match self {
            ShaderKind::Cursor => "cursor",
            ShaderKind::Screen => "screen",
        }
    }
}

/// One shader in the curated catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShaderSpec {
    /// Stable id; also the installed file stem (`<id>.glsl`).
    pub id: &'static str,
    pub name: &'static str,
    pub kind: ShaderKind,
    pub description: &'static str,
    /// GitHub `owner/repo`.
    pub repo: &'static str,
    /// Commit the download is pinned to.
    pub commit: &'static str,
    /// Path of the file inside the repo.
    pub path: &'static str,
    /// License as stated by the upstream repository.
    pub license: &'static str,
}

impl ShaderSpec {
    /// File name the shader is installed as.
    pub fn file_name(&self) -> String {
        format!("{}.glsl", self.id)
    }

    /// Pinned raw download URL.
    pub fn download_url(&self) -> String {
        format!(
            "https://raw.githubusercontent.com/{}/{}/{}",
            self.repo, self.commit, self.path
        )
    }

    /// Human-facing upstream page for attribution.
    pub fn source_url(&self) -> String {
        format!("https://github.com/{}", self.repo)
    }
}

const KRONE: &str = "KroneCorylus/ghostty-shader-playground";
const KRONE_SHA: &str = "7295ebf717f236f114912ec5de0d8ce91661448f";
const SAHAJ: &str = "sahaj-b/cursor-shaders";
const SAHAJ_SHA: &str = "9ad9158a93c0de0c045e1c6b27df37da698bc8af";
const HACKR: &str = "hackrdotsh/ghostty-shaders";
const HACKR_SHA: &str = "6b3e4d1c88e62989e5fa626a9fa59b4a8664ce6f";
const HACKR_LICENSE: &str = "unspecified (see file header)";

/// The curated catalog: popular cursor effects first, then screen effects.
pub const CATALOG: &[ShaderSpec] = &[
    ShaderSpec {
        id: "cursor_smear",
        name: "Cursor Smear",
        kind: ShaderKind::Cursor,
        description: "Neovide-style smear that stretches the cursor between positions.",
        repo: KRONE,
        commit: KRONE_SHA,
        path: "public/shaders/cursor_smear.glsl",
        license: "MIT",
    },
    ShaderSpec {
        id: "cursor_smear_rainbow",
        name: "Cursor Smear (Rainbow)",
        kind: ShaderKind::Cursor,
        description: "The smear trail, cycling through rainbow colors.",
        repo: KRONE,
        commit: KRONE_SHA,
        path: "public/shaders/cursor_smear_rainbow.glsl",
        license: "MIT",
    },
    ShaderSpec {
        id: "cursor_blaze",
        name: "Cursor Blaze",
        kind: ShaderKind::Cursor,
        description: "A glowing, fiery trail behind the cursor as you type.",
        repo: KRONE,
        commit: KRONE_SHA,
        path: "public/shaders/cursor_blaze.glsl",
        license: "MIT",
    },
    ShaderSpec {
        id: "cursor_warp",
        name: "Cursor Warp",
        kind: ShaderKind::Cursor,
        description: "Springy, elastic cursor movement inspired by Neovide.",
        repo: SAHAJ,
        commit: SAHAJ_SHA,
        path: "ghostty/cursor_warp.glsl",
        license: "MIT",
    },
    ShaderSpec {
        id: "cursor_tail",
        name: "Cursor Tail",
        kind: ShaderKind::Cursor,
        description: "A tapered tail that follows the cursor and fades out.",
        repo: SAHAJ,
        commit: SAHAJ_SHA,
        path: "ghostty/cursor_tail.glsl",
        license: "MIT",
    },
    ShaderSpec {
        id: "ripple_cursor",
        name: "Ripple",
        kind: ShaderKind::Cursor,
        description: "A ripple pulses out from the cursor each time it moves.",
        repo: SAHAJ,
        commit: SAHAJ_SHA,
        path: "ghostty/ripple_cursor.glsl",
        license: "MIT",
    },
    ShaderSpec {
        id: "sonic_boom_cursor",
        name: "Sonic Boom",
        kind: ShaderKind::Cursor,
        description: "A shockwave ring bursts from the cursor on every move.",
        repo: SAHAJ,
        commit: SAHAJ_SHA,
        path: "ghostty/sonic_boom_cursor.glsl",
        license: "MIT",
    },
    ShaderSpec {
        id: "bloom",
        name: "Bloom",
        kind: ShaderKind::Screen,
        description: "Soft glow around bright text.",
        repo: HACKR,
        commit: HACKR_SHA,
        path: "bloom.glsl",
        license: HACKR_LICENSE,
    },
    ShaderSpec {
        id: "bettercrt",
        name: "CRT",
        kind: ShaderKind::Screen,
        description: "Curved-glass CRT monitor look with scanlines.",
        repo: HACKR,
        commit: HACKR_SHA,
        path: "bettercrt.glsl",
        license: HACKR_LICENSE,
    },
    ShaderSpec {
        id: "retro-terminal",
        name: "Retro Terminal",
        kind: ShaderKind::Screen,
        description: "Monochrome phosphor terminal from the 80s.",
        repo: HACKR,
        commit: HACKR_SHA,
        path: "retro-terminal.glsl",
        license: HACKR_LICENSE,
    },
    ShaderSpec {
        id: "starfield",
        name: "Starfield",
        kind: ShaderKind::Screen,
        description: "Animated starfield drifting behind the text.",
        repo: HACKR,
        commit: HACKR_SHA,
        path: "starfield.glsl",
        license: HACKR_LICENSE,
    },
    ShaderSpec {
        id: "inside-the-matrix",
        name: "Inside the Matrix",
        kind: ShaderKind::Screen,
        description: "Falling green code rain in the background.",
        repo: HACKR,
        commit: HACKR_SHA,
        path: "inside-the-matrix.glsl",
        license: HACKR_LICENSE,
    },
];

/// Where `spec` is (or would be) installed inside `shader_dir`.
pub fn installed_path(shader_dir: &Path, spec: &ShaderSpec) -> PathBuf {
    shader_dir.join(spec.file_name())
}

/// Sanity-check downloaded shader source before writing it.
pub fn validate(content: &str) -> Result<()> {
    if content.trim().is_empty() {
        bail!("shader file is empty");
    }
    if content.len() > MAX_SHADER_BYTES {
        bail!("shader file is larger than {MAX_SHADER_BYTES} bytes");
    }
    if !content.contains("mainImage") {
        bail!("not a Ghostty shader (no mainImage entry point)");
    }
    Ok(())
}

/// Validate and install shader source as `<shader_dir>/<id>.glsl`.
///
/// Never replaces an existing file: users customize these shaders in place
/// (easing curves, colors), so an existing copy is kept and returned as-is.
/// Returns the installed path and whether it was newly written.
pub fn install(shader_dir: &Path, spec: &ShaderSpec, content: &str) -> Result<(PathBuf, bool)> {
    validate(content).with_context(|| format!("checking {}", spec.name))?;
    fs::create_dir_all(shader_dir).with_context(|| format!("creating {}", shader_dir.display()))?;
    let dest = installed_path(shader_dir, spec);
    let tmp = shader_dir.join(format!(".hauntty.shader.tmp.{}", std::process::id()));
    fs::write(&tmp, content).with_context(|| format!("writing {}", tmp.display()))?;
    // Claim the name only with the finished file, and never over an existing
    // entry (hard_link fails with AlreadyExists, even for a dangling symlink).
    let claimed = fs::hard_link(&tmp, &dest);
    let _ = fs::remove_file(&tmp);
    match claimed {
        Ok(()) => Ok((dest, true)),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok((dest, false)),
        Err(e) => Err(e).with_context(|| format!("installing {}", dest.display())),
    }
}

/// Resolve a `custom-shader` config value to a filesystem path the way
/// Ghostty does: optional surrounding quotes, an optional leading `?`
/// (Ghostty's "optional file" marker), `~/` expansion, and relative paths
/// resolved against the config file's directory.
pub fn resolve_value(value: &str, config_dir: &Path) -> PathBuf {
    let v = value.trim();
    let v = v
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(v);
    let v = v.strip_prefix('?').unwrap_or(v);
    if let Some(rest) = v.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    }
    let p = PathBuf::from(v);
    if p.is_absolute() {
        p
    } else {
        config_dir.join(p)
    }
}

/// Every shader path the config currently loads, in order.
pub fn active_paths(config: &ConfigDocument, config_dir: &Path) -> Vec<PathBuf> {
    config
        .indices_of(CONFIG_KEY)
        .into_iter()
        .filter_map(|i| match &config.lines[i] {
            Line::KeyValue(kv) => Some(resolve_value(&kv.value, config_dir)),
            _ => None,
        })
        .collect()
}

/// True when `a` and `b` name the same file (comparing canonical paths when
/// both exist, the literal paths otherwise).
fn same_file(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
}

/// True when the config currently loads `spec` from `shader_dir`.
pub fn is_active(
    config: &ConfigDocument,
    config_dir: &Path,
    shader_dir: &Path,
    spec: &ShaderSpec,
) -> bool {
    let target = installed_path(shader_dir, spec);
    active_paths(config, config_dir)
        .iter()
        .any(|p| same_file(p, &target))
}

/// Errors when the config stacks several `custom-shader` lines, which
/// hauntty refuses to collapse into one.
pub fn ensure_replaceable(config: &ConfigDocument) -> Result<()> {
    let n = config.count(CONFIG_KEY);
    if n > 1 {
        bail!(
            "your config stacks {n} custom-shader lines — hauntty won't replace a stack; \
             press x to clear them first or edit the file"
        );
    }
    Ok(())
}

/// Point the config at `shader_path`, replacing a single existing
/// `custom-shader` line or adding one. Refuses to touch a stack of several
/// shaders, which would otherwise be silently collapsed.
pub fn activate(config: &mut ConfigDocument, shader_path: &Path) -> Result<()> {
    ensure_replaceable(config)?;
    // Ghostty resolves a relative `custom-shader` against the config
    // directory, so a relative install path (which a relative `--config` or
    // `HAUNTTY_CONFIG` produces) would be resolved a second time and point at
    // nothing. Absolute paths pass through unchanged.
    let shader_path = std::path::absolute(shader_path)
        .with_context(|| format!("cannot resolve {}", shader_path.display()))?;
    let s = shader_path
        .to_str()
        .ok_or_else(|| anyhow!("shader path is not valid UTF-8"))?;
    if s.contains('"') || s.contains('\n') {
        bail!("shader path contains characters Ghostty can't read: {s}");
    }
    // Always quoted: the macOS config dir ("Application Support") has a space.
    config.set_single(CONFIG_KEY, &format!("\"{s}\""))?;
    Ok(())
}

/// Remove every `custom-shader` line. Returns how many were removed.
pub fn deactivate(config: &mut ConfigDocument) -> usize {
    config.remove_all(CONFIG_KEY)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TempDir(PathBuf);
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn tempdir(tag: &str) -> TempDir {
        let p = std::env::temp_dir().join(format!("hauntty-shaders-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        TempDir(p)
    }
    fn spec(id: &str) -> &'static ShaderSpec {
        CATALOG.iter().find(|s| s.id == id).unwrap()
    }
    const GOOD: &str = "void mainImage(out vec4 c, in vec2 p) { c = vec4(1.0); }\n";

    #[test]
    fn catalog_ids_are_unique_safe_and_pinned() {
        let mut ids: Vec<_> = CATALOG.iter().map(|s| s.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), CATALOG.len(), "duplicate shader id");
        for s in CATALOG {
            assert!(
                s.id.chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'),
                "id {} must be a plain file stem",
                s.id
            );
            assert_eq!(s.commit.len(), 40, "{} must pin a full commit SHA", s.id);
            assert!(s.commit.chars().all(|c| c.is_ascii_hexdigit()));
            assert!(s.path.ends_with(".glsl"));
        }
        assert!(CATALOG.iter().any(|s| s.kind == ShaderKind::Cursor));
        assert!(CATALOG.iter().any(|s| s.kind == ShaderKind::Screen));
    }

    #[test]
    fn download_url_is_pinned_raw_github() {
        assert_eq!(
            spec("cursor_warp").download_url(),
            format!(
                "https://raw.githubusercontent.com/{SAHAJ}/{SAHAJ_SHA}/ghostty/cursor_warp.glsl"
            )
        );
    }

    #[test]
    fn validate_rejects_non_shaders() {
        assert!(validate(GOOD).is_ok());
        assert!(validate("  \n").is_err());
        assert!(validate("<html>404: Not Found</html>").is_err());
        let huge = format!("{GOOD}{}", " ".repeat(MAX_SHADER_BYTES));
        assert!(validate(&huge).is_err());
    }

    #[test]
    fn install_writes_then_keeps_user_edits() {
        let d = tempdir("install");
        let dir = d.0.join("shaders");
        let s = spec("cursor_smear");
        let (path, new) = install(&dir, s, GOOD).unwrap();
        assert!(new);
        assert_eq!(path, dir.join("cursor_smear.glsl"));
        assert_eq!(fs::read_to_string(&path).unwrap(), GOOD);

        // A customized copy is never overwritten by a re-install.
        fs::write(&path, "// mine\nvoid mainImage() {}\n").unwrap();
        let (_, new) = install(&dir, s, GOOD).unwrap();
        assert!(!new);
        assert!(fs::read_to_string(&path).unwrap().starts_with("// mine"));
        // No temp files left behind.
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    }

    #[test]
    fn install_refuses_invalid_content_without_writing() {
        let d = tempdir("invalid");
        let dir = d.0.join("shaders");
        assert!(install(&dir, spec("bloom"), "Not Found").is_err());
        assert!(!dir.join("bloom.glsl").exists());
    }

    #[test]
    fn resolve_value_handles_quotes_optional_and_relative() {
        let cfg = Path::new("/cfg/ghostty");
        assert_eq!(
            resolve_value("\"/a b/x.glsl\"", cfg),
            PathBuf::from("/a b/x.glsl")
        );
        assert_eq!(
            resolve_value("?shaders/x.glsl", cfg),
            PathBuf::from("/cfg/ghostty/shaders/x.glsl")
        );
        if let Some(home) = dirs::home_dir() {
            assert_eq!(resolve_value("~/s.glsl", cfg), home.join("s.glsl"));
        }
    }

    #[test]
    fn activate_adds_then_replaces_and_detects() {
        let d = tempdir("activate");
        let cfg_path = d.0.join("config");
        let dir = d.0.join("shaders");
        let mut doc = ConfigDocument::parse(&cfg_path, "# mine\nfont-size = 14\n");
        let smear = spec("cursor_smear");
        let blaze = spec("cursor_blaze");

        activate(&mut doc, &installed_path(&dir, smear)).unwrap();
        assert!(is_active(&doc, &d.0, &dir, smear));
        assert!(!is_active(&doc, &d.0, &dir, blaze));

        activate(&mut doc, &installed_path(&dir, blaze)).unwrap();
        assert_eq!(doc.count(CONFIG_KEY), 1, "switching must not stack");
        assert!(is_active(&doc, &d.0, &dir, blaze));
        let out = doc.render();
        assert!(out.starts_with("# mine\nfont-size = 14\n"), "{out}");
        assert!(out.contains(&format!(
            "custom-shader = \"{}\"",
            dir.join("cursor_blaze.glsl").display()
        )));
    }

    #[test]
    fn relative_config_value_is_detected_as_active() {
        let d = tempdir("relative");
        let dir = d.0.join("shaders");
        let doc = ConfigDocument::parse(d.0.join("config"), "custom-shader = shaders/bloom.glsl\n");
        assert!(is_active(&doc, &d.0, &dir, spec("bloom")));
    }

    #[test]
    fn activate_writes_an_absolute_path() {
        // A relative `--config test-config/config` makes shader_dir() relative
        // too. Written verbatim, Ghostty would resolve the value a second time
        // against the config directory and look for
        // test-config/test-config/shaders/bloom.glsl, which does not exist —
        // activation would report success and load nothing.
        let d = tempdir("relpath");
        let mut doc = ConfigDocument::parse(d.0.join("config"), "font-size = 14\n");
        activate(&mut doc, Path::new("test-config/shaders/bloom.glsl")).unwrap();

        let rendered = doc.render();
        let value = rendered
            .lines()
            .find_map(|l| l.trim().strip_prefix("custom-shader = "))
            .expect("a custom-shader line")
            .trim_matches('"');
        assert!(
            Path::new(value).is_absolute(),
            "a relative custom-shader is resolved against the config dir, so \
             the written path must be absolute: {value}"
        );
        assert!(
            Path::new(value).ends_with("test-config/shaders/bloom.glsl"),
            "{value}"
        );
    }

    #[test]
    fn activate_refuses_a_stack_and_deactivate_clears_it() {
        let d = tempdir("stack");
        let dir = d.0.join("shaders");
        let mut doc = ConfigDocument::parse(
            d.0.join("config"),
            "custom-shader = a.glsl\ncustom-shader = b.glsl\n",
        );
        let err = activate(&mut doc, &installed_path(&dir, spec("bloom"))).unwrap_err();
        assert!(err.to_string().contains("stacks 2"));
        assert_eq!(
            doc.count(CONFIG_KEY),
            2,
            "a refused activate changes nothing"
        );
        assert_eq!(deactivate(&mut doc), 2);
        assert_eq!(doc.count(CONFIG_KEY), 0);
    }
}
