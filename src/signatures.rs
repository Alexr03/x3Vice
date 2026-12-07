//! Addresses found by byte signature, once per game build.
//!
//! `rvas.json` is fixed addresses for the build it was made on. `signatures.txt` (made by
//! `scripts/make-signatures.py`) holds, for each of those addresses, the bytes around it with
//! everything that moves between builds wildcarded. [`prepare`] scans the running title with
//! them and writes `rvas.<build>.json`, the same table with every address as it is in this
//! build; later starts of the same build read that file and scan nothing.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    /// The address is where the pattern matches, plus `o`.
    At,
    /// The pattern holds a 4-byte relative displacement at `o`; the address is match + `e` + it.
    Rel,
    /// Not an address: the table's value holds on any build.
    Const,
    /// An address with no signature: unknown on any other build.
    Lost,
}

struct Sig {
    key: String,
    kind: Kind,
    o: usize,
    e: usize,
    pattern: Vec<Option<u8>>,
}

/// The build the signatures were made on (PE timestamp, image size) and the signatures.
pub struct SigFile {
    build: (u32, u32),
    sigs: Vec<Sig>,
}

pub fn parse(text: &str) -> SigFile {
    let mut file = SigFile { build: (0, 0), sigs: Vec::new() };
    for line in text.lines() {
        if let Some(build) = line.strip_prefix("#build ") {
            let mut hex = build.split_whitespace().map(|h| u32::from_str_radix(h, 16).unwrap_or(0));
            file.build = (hex.next().unwrap_or(0), hex.next().unwrap_or(0));
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 5 {
            continue;
        }
        let kind = match f[1] {
            "at" => Kind::At,
            "rel" => Kind::Rel,
            "const" => Kind::Const,
            _ => Kind::Lost,
        };
        file.sigs.push(Sig {
            key: f[0].to_owned(),
            kind,
            o: f[2].parse().unwrap_or(0),
            e: f[3].parse().unwrap_or(0),
            pattern: f[4].split_whitespace().map(|b| u8::from_str_radix(b, 16).ok()).collect(),
        });
    }
    file
}

fn u32_at(img: &[u8], off: usize) -> Option<u32> {
    Some(u32::from_le_bytes(img.get(off..off.checked_add(4)?)?.try_into().ok()?))
}

/// (PE timestamp, image size) of a mapped image.
pub fn build_of(img: &[u8]) -> (u32, u32) {
    let nt = u32_at(img, 0x3C).unwrap_or(0) as usize;
    (u32_at(img, nt + 8).unwrap_or(0), u32_at(img, nt + 24 + 56).unwrap_or(0))
}

fn exec_sections(img: &[u8]) -> Vec<(usize, usize)> {
    let nt = u32_at(img, 0x3C).unwrap_or(0) as usize;
    let u16_at = |o: usize| img.get(o..o + 2).map_or(0, |b| u16::from_le_bytes([b[0], b[1]]) as usize);
    let first = nt + 24 + u16_at(nt + 20);
    (0..u16_at(nt + 6))
        .filter_map(|s| {
            let h = first + s * 40;
            let (len, va, flags) = (u32_at(img, h + 8)?, u32_at(img, h + 12)?, u32_at(img, h + 36)?);
            (flags & 0x2000_0000 != 0).then(|| (va as usize, (va as usize + len as usize).min(img.len())))
        })
        .collect()
}

/// key -> RVA for every signature that matches the code in exactly one place.
fn resolve<'a>(img: &[u8], sigs: &'a [Sig]) -> HashMap<&'a str, u32> {
    // One pass over the code for all patterns: index each by its first four fixed bytes.
    let mut anchors: HashMap<u32, Vec<(usize, usize)>> = HashMap::new();
    let mut first_two = vec![false; 1 << 16];
    for (s, sig) in sigs.iter().enumerate() {
        if !matches!(sig.kind, Kind::At | Kind::Rel) {
            continue;
        }
        let anchor = sig.pattern.windows(4).position(|w| w.iter().all(Option::is_some));
        if let Some(a) = anchor {
            let b: Vec<u8> = sig.pattern[a..a + 4].iter().flatten().copied().collect();
            anchors.entry(u32::from_le_bytes([b[0], b[1], b[2], b[3]])).or_default().push((s, a));
            first_two[u16::from_le_bytes([b[0], b[1]]) as usize] = true;
        }
    }
    let mut hits: Vec<(u32, usize)> = vec![(0, 0); sigs.len()]; // (matches, first match)
    for (lo, hi) in exec_sections(img) {
        for i in lo..hi.saturating_sub(3) {
            if !first_two[u16::from_le_bytes([img[i], img[i + 1]]) as usize] {
                continue;
            }
            let word = u32::from_le_bytes([img[i], img[i + 1], img[i + 2], img[i + 3]]);
            let Some(list) = anchors.get(&word) else { continue };
            for &(s, a) in list {
                let Some(start) = i.checked_sub(a).filter(|st| *st >= lo) else { continue };
                let pattern = &sigs[s].pattern;
                let fits = img.get(start..start + pattern.len()).is_some_and(|code| {
                    code.iter().zip(pattern).all(|(c, p)| p.is_none_or(|p| p == *c))
                });
                if fits {
                    hits[s].0 += 1;
                    if hits[s].0 == 1 {
                        hits[s].1 = start;
                    }
                }
            }
        }
    }
    let mut out = HashMap::new();
    for (sig, &(count, start)) in sigs.iter().zip(&hits) {
        if count != 1 {
            continue;
        }
        let rva = match sig.kind {
            Kind::At => Some(start + sig.o),
            Kind::Rel => u32_at(img, start + sig.o)
                .map(|rel| (start + sig.e).wrapping_add_signed(rel as i32 as isize)),
            _ => None,
        };
        if let Some(rva) = rva.filter(|r| *r < img.len()) {
            out.insert(sig.key.as_str(), rva as u32);
        }
    }
    out
}

/// Replaces the quoted value of `"key": "..."` in JSON text.
fn set_json_value(text: &mut String, key: &str, value: &str) {
    let needle = format!("\"{key}\"");
    let mut from = 0;
    while let Some(at) = text[from..].find(&needle).map(|p| p + from) {
        let after = at + needle.len();
        let rest = text[after..].trim_start();
        if let Some(rest) = rest.strip_prefix(':')
            && let Some(inner) = rest.trim_start().strip_prefix('"')
            && let Some(len) = inner.find('"')
        {
            let start = text.len() - inner.len();
            text.replace_range(start..start + len, value);
            return;
        }
        from = after;
    }
}

/// `rvas.json` with every address as it is in `img`, and (found, missing) counts. On the
/// build the table was made for, an address without a match keeps the table's value; on any
/// other build it becomes 0, which the trainer treats as "not available".
pub fn resolved_table(rvas_json: &str, file: &SigFile, img: &[u8]) -> (String, usize, usize) {
    let same_build = build_of(img) == file.build;
    let found = resolve(img, &file.sigs);
    let mut text = rvas_json.to_owned();
    let (mut ok, mut missing) = (0, 0);
    for sig in &file.sigs {
        if sig.kind == Kind::Const {
            continue;
        }
        match found.get(sig.key.as_str()) {
            Some(rva) => {
                ok += 1;
                set_json_value(&mut text, &sig.key, &format!("{rva:#x}"));
            }
            None => {
                missing += 1;
                if !same_build {
                    set_json_value(&mut text, &sig.key, "0x0");
                }
            }
        }
    }
    (text, ok, missing)
}

static RESOLVED: OnceLock<PathBuf> = OnceLock::new();

/// The table for the running build, once [`prepare`] has made or found it.
pub fn resolved_path() -> Option<&'static Path> {
    RESOLVED.get().map(PathBuf::as_path)
}

/// Makes sure `rvas.<build>.json` exists for the running title (`img` is a copy of its image)
/// and says what was done. The scan runs once per build; the file is the cache.
pub fn prepare(stuff: &Path, img: &[u8]) -> Result<String, String> {
    let sig_path = stuff.join("signatures.txt");
    let table_path = stuff.join("rvas.json");
    let (stamp, size) = build_of(img);
    let out = stuff.join(format!("rvas.{stamp:08x}-{size:08x}.json"));
    let modified = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let fresh = modified(&out).is_some_and(|made| {
        [&sig_path, &table_path].iter().all(|src| modified(src).is_some_and(|m| m <= made))
    });
    let said = if fresh {
        format!("table for build {stamp:08x} read from {}", out.display())
    } else {
        let sigs = std::fs::read_to_string(&sig_path).map_err(|e| format!("signatures.txt: {e}"))?;
        let table = std::fs::read_to_string(&table_path).map_err(|e| format!("rvas.json: {e}"))?;
        let started = std::time::Instant::now();
        let (text, ok, missing) = resolved_table(&table, &parse(&sigs), img);
        std::fs::write(&out, text).map_err(|e| format!("{}: {e}", out.display()))?;
        format!(
            "build {stamp:08x}: {ok} addresses found by signature, {missing} not, in {} ms; saved to {}",
            started.elapsed().as_millis(),
            out.display()
        )
    };
    let _ = RESOLVED.set(out);
    Ok(said)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_one_value_and_leaves_the_rest() {
        let mut t = r#"{"functions": {"veh_fix": "0x10", "veh_fix_all" : "0x20"}, "veh": "x"}"#.to_owned();
        set_json_value(&mut t, "veh_fix_all", "0x99");
        set_json_value(&mut t, "veh_fix", "0x1234");
        set_json_value(&mut t, "absent", "0x1");
        assert_eq!(t, r#"{"functions": {"veh_fix": "0x1234", "veh_fix_all" : "0x99"}, "veh": "x"}"#);
    }

    #[test]
    fn parses_a_signature_line() {
        let f = parse("#build 6af783d4 0b06d000\nveh_fix\trel\t3\t7\t48 8B 05 ?? ?? ?? ?? C3\n");
        assert_eq!(f.build, (0x6af7_83d4, 0x0b06_d000));
        assert_eq!((f.sigs[0].kind, f.sigs[0].o, f.sigs[0].e), (Kind::Rel, 3, 7));
        assert_eq!(f.sigs[0].pattern[2..4], [Some(0x05), None]);
    }

    /// `X3VICE_GAME_EXE=<game executable>`: every signature in `config/signatures.txt` must
    /// lead back to the address `config/rvas.json` has for it.
    #[test]
    fn signatures_find_the_tables_addresses() {
        let Ok(path) = std::env::var("X3VICE_GAME_EXE") else { return };
        let img = crate::natives::map_file(&std::fs::read(path).expect("read exe"));
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("config");
        let file = parse(&std::fs::read_to_string(root.join("signatures.txt")).expect("signatures.txt"));
        let table = std::fs::read_to_string(root.join("rvas.json")).expect("rvas.json");
        assert_eq!(build_of(&img), file.build, "signatures were made for another build");
        let started = std::time::Instant::now();
        let found = resolve(&img, &file.sigs);
        println!("scan took {} ms", started.elapsed().as_millis());
        let (mut right, mut wrong, mut unmatched) = (0, Vec::new(), 0);
        for sig in file.sigs.iter().filter(|s| matches!(s.kind, Kind::At | Kind::Rel)) {
            let want = crate::trainer::parse_json_hex(&table, &sig.key).unwrap_or(0) as u32;
            match found.get(sig.key.as_str()) {
                Some(got) if *got == want => right += 1,
                Some(got) => wrong.push(format!("{} got {got:#x} want {want:#x}", sig.key)),
                None => unmatched += 1,
            }
        }
        let kinds = |k: Kind| file.sigs.iter().filter(|s| s.kind == k).count();
        println!(
            "right {right}, unmatched {unmatched}, const {}, lost {}",
            kinds(Kind::Const),
            kinds(Kind::Lost)
        );
        assert!(wrong.is_empty(), "{wrong:?}");
        assert_eq!(unmatched, 0);
        // The cached table for this build is the table itself, value for value.
        let (text, _, _) = resolved_table(&table, &file, &img);
        for sig in &file.sigs {
            assert_eq!(
                crate::trainer::parse_json_hex(&text, &sig.key),
                crate::trainer::parse_json_hex(&table, &sig.key),
                "{}",
                sig.key
            );
        }
    }
}
