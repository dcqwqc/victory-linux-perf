//! Optional prompt movie replacement. No game assets are embedded.
#[cfg(windows)]
use std::{path::PathBuf, sync::OnceLock};

const SIZE: usize = 28148;
const OFFSET: u64 = 0x117d7000;
const PACKED: u32 = 9644;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Family {
    Auto,
    Xbox,
    Pc,
    Ps,
}

fn family(mode: &str) -> Family {
    match mode.trim().to_ascii_lowercase().as_str() {
        "auto" => Family::Auto,
        "pc" | "keyboard" | "mouse" => Family::Pc,
        "ps" | "playstation" | "dualsense" | "dualshock" => Family::Ps,
        _ => Family::Xbox,
    }
}

fn choose(mode: Family, pad: bool, sony: bool) -> Family {
    match mode {
        Family::Auto if !pad => Family::Pc,
        Family::Auto if sony => Family::Ps,
        Family::Auto => Family::Xbox,
        explicit => explicit,
    }
}

pub(super) fn is_archive(path: &str) -> bool {
    path.rsplit(['/', '\\'])
        .next()
        .is_some_and(|p| p.eq_ignore_ascii_case("data.rpf"))
}

pub(super) fn matches_request(offset: u64, packed: u32, written: usize) -> bool {
    offset == OFFSET && packed == PACKED && written == SIZE
}

fn valid(movie: &[u8]) -> bool {
    movie.len() == SIZE
        && movie.starts_with(b"GFX*")
        && movie[4..8] == (SIZE as u32).to_le_bytes()
        && movie
            .windows(b"platform_xbsx.input_icons.Main_Button_30".len())
            .any(|w| w == b"platform_xbsx.input_icons.Main_Button_30")
}

#[cfg(windows)]
fn load() -> Option<Vec<u8>> {
    let mode = family(&std::env::var("VICTORY_PROMPTS").unwrap_or_else(|_| "xbox".into()));
    let sony = std::env::var("VICTORY_PROMPT_PAD").is_ok_and(|s| s.eq_ignore_ascii_case("ps"));
    let selected = choose(
        mode,
        mode == Family::Auto && super::gameinput::prompt_pad_connected(),
        sony,
    );
    let (file, variable) = match selected {
        Family::Pc => ("pc_prompt_glyphs.gfx", "VICTORY_PC_GLYPHS"),
        Family::Ps => ("ps_prompt_glyphs.gfx", "VICTORY_PS_GLYPHS"),
        _ => return None,
    };
    let path = std::env::var_os(variable).map(PathBuf::from).or_else(|| {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join(file)))
    })?;
    // Bound the read even if the override is not a regular movie.
    use std::io::Read;
    let mut movie = Vec::new();
    if let Err(error) =
        std::fs::File::open(&path).and_then(|f| f.take((SIZE + 1) as u64).read_to_end(&mut movie))
    {
        tracing::warn!(?path, %error, "prompt movie unavailable; using Xbox");
        return None;
    }
    if !valid(&movie) {
        tracing::warn!(?path, "invalid prompt movie; using Xbox");
        return None;
    }
    tracing::info!(?selected, ?path, "prompt movie selected");
    Some(movie)
}

#[cfg(windows)]
pub(super) fn replace(original: &mut [u8]) {
    if !valid(original) {
        return;
    }
    // Scaleform caches the library; choose once per process.
    static MOVIE: OnceLock<Option<Vec<u8>>> = OnceLock::new();
    if let Some(movie) = MOVIE.get_or_init(load) {
        original.copy_from_slice(movie);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection() {
        assert_eq!(choose(family("auto"), false, false), Family::Pc);
        assert_eq!(choose(family("auto"), true, false), Family::Xbox);
        assert_eq!(choose(family("auto"), true, true), Family::Ps);
        assert_eq!(choose(family("ps"), false, false), Family::Ps);
        assert_eq!(choose(family("off"), false, false), Family::Xbox);
    }
    #[test]
    fn strict_match() {
        assert!(is_archive("G:\\data.rpf"));
        assert!(!is_archive("G:\\other.rpf"));
        assert!(matches_request(OFFSET, PACKED, SIZE));
        assert!(!matches_request(OFFSET + 1, PACKED, SIZE));
        assert!(!matches_request(OFFSET, PACKED + 1, SIZE));
        assert!(!valid(&vec![0; SIZE]));
        let mut synthetic = vec![0; SIZE];
        synthetic[..4].copy_from_slice(b"GFX*");
        synthetic[4..8].copy_from_slice(&(SIZE as u32).to_le_bytes());
        let symbol = b"platform_xbsx.input_icons.Main_Button_30";
        synthetic[8..8 + symbol.len()].copy_from_slice(symbol);
        assert!(valid(&synthetic));
    }
}
