//! Apply MSQ constants onto page buffers safely.
//!
//! TunerStudio-style `.msq` files usually store named constants, not full page
//! images. Painting those onto zeroed pages and writing the result to the ECU
//! zeros/corrupts every field the MSQ did not define. Always start from a real
//! ECU page base (or complete `<pageData>`), then overlay constants.
//!
//! When the MSQ already has a complete `<pageData>` for a page, that image is
//! authoritative — do **not** re-apply named constants on top. After
//! "Use LibreTune Settings" we save full pages but may keep stale constant XML;
//! re-applying those on the next connect corrupts critical bits and can brick.

use libretune_core::ini::{DataType, EcuDefinition, Shape};
use libretune_core::tune::{TuneCache, TuneFile, TuneValue};
use std::collections::{HashMap, HashSet};

/// True when a stored page image has at least one non-zero byte.
pub fn page_has_content(data: &[u8]) -> bool {
    data.iter().any(|&b| b != 0)
}

/// Pages in `tune` that already have a full raw image matching the INI page size.
/// All-zero blobs are not treated as complete — they are how a missing ECU
/// base used to get burned.
pub fn pages_with_complete_page_data(def: &EcuDefinition, tune: &TuneFile) -> HashSet<u8> {
    let mut complete = HashSet::new();
    for (page_num, page_data) in &tune.pages {
        let expected = def.page_sizes.get(*page_num as usize).copied().unwrap_or(0) as usize;
        if expected > 0 && page_data.len() == expected && page_has_content(page_data) {
            complete.insert(*page_num);
        }
    }
    complete
}

/// Load MSQ `<pageData>` that is actually a real image (not a zero fill).
pub fn load_msq_pages_into_cache(cache: &mut TuneCache, tune: &TuneFile) {
    for (page_num, page_data) in &tune.pages {
        if page_has_content(page_data) {
            cache.load_page(*page_num, page_data.clone());
        }
    }
}

/// Resolve the INI's `{expression}` scale/translate fields from `tune`'s own
/// values, falling back to `cache` bytes for anything the tune lacks.
///
/// Must run before any MSQ display value is encoded with `display_to_raw`:
/// Speeduino load axes scale by `{fuelLoadRes}` (2.0 for MAP), so encoding at
/// the 1.0 parse-time fallback stores raw 16 for 16 kPa, which the ECU then
/// reads as 32 kPa. Returns the number of fields updated.
pub fn resolve_scales_for_tune(
    def: &mut EcuDefinition,
    tune: Option<&TuneFile>,
    cache: Option<&TuneCache>,
) -> usize {
    if !def
        .constants
        .values()
        .any(|c| c.scale_expr.is_some() || c.translate_expr.is_some())
    {
        return 0; // nothing deferred in this INI
    }
    let values: HashMap<String, f64> = def
        .constants
        .iter()
        .filter(|(_, c)| c.shape == Shape::Scalar)
        .map(|(name, c)| {
            let v = crate::commands::constant_values::read_constant_from_cache_or_tune(
                name,
                c,
                def.endianness,
                tune,
                cache,
            );
            (name.clone(), v)
        })
        .collect();
    let n = def.resolve_dynamic_scales(&values);
    if n > 0 {
        eprintln!(
            "[INFO] Resolved {} expression-valued INI scale/translate field(s)",
            n
        );
    }
    n
}

/// Fields a HaniCore ECU writes itself: they name the format of its settings
/// page. The ECU refuses a page with another version's marker, or resets it
/// at the next start, so they never come from a tune file.
const FIRMWARE_OWNED: [&str; 3] = ["cfgVersion", "uMagic", "uSchema"];

fn is_hanicore(signature: &str) -> bool {
    signature.trim_start().starts_with("HaniCore")
}

/// Make a HaniCore tune saved with another settings layout safe to apply.
///
/// Its raw page belongs to the old layout, so only the named settings are
/// used, without the ECU's own format marker and without tables whose size
/// changed (those keep the present values). Returns the skipped setting
/// names; a tune with the same signature, or for another ECU, is untouched.
pub fn adapt_tune_from_other_layout(def: &EcuDefinition, tune: &mut TuneFile) -> Vec<String> {
    if !is_hanicore(&def.signature)
        || !is_hanicore(&tune.signature)
        || tune.signature.trim() == def.signature.trim()
        || tune.constants.is_empty()
    {
        return Vec::new();
    }
    tune.pages.clear();
    let mut skipped: Vec<String> = Vec::new();
    tune.constants.retain(|name, value| {
        if FIRMWARE_OWNED.contains(&name.as_str()) {
            return false;
        }
        let Some(constant) = def.constants.get(name) else {
            return true; // not in this firmware: ignored later by name
        };
        let same_size = match value {
            TuneValue::Array(a) => a.len() == constant.shape.element_count(),
            TuneValue::Scalar(_) => constant.shape.element_count() == 1,
            _ => true,
        };
        if !same_size {
            skipped.push(name.clone());
        }
        same_size
    });
    skipped.sort();
    eprintln!(
        "[INFO] tune from '{}' applied by setting name to '{}'; kept the present values of: {:?}",
        tune.signature, def.signature, skipped
    );
    skipped
}

/// Put the ECU's own format marker back into pages about to be written to it.
fn keep_firmware_owned(
    def: &EcuDefinition,
    ecu_base: &HashMap<u8, Vec<u8>>,
    pages: &mut HashMap<u8, Vec<u8>>,
) {
    if !is_hanicore(&def.signature) {
        return;
    }
    for constant in FIRMWARE_OWNED.iter().filter_map(|n| def.constants.get(*n)) {
        let at = constant.offset as usize..constant.offset as usize + constant.size_bytes();
        if let (Some(from), Some(to)) = (
            ecu_base.get(&constant.page).and_then(|p| p.get(at.clone())),
            pages.get_mut(&constant.page).and_then(|p| p.get_mut(at)),
        ) {
            to.copy_from_slice(from);
        }
    }
}

/// Build full page images = `ecu_base` + optional complete MSQ page blobs + MSQ constants.
pub fn materialize_project_pages(
    def: &mut EcuDefinition,
    project_tune: &TuneFile,
    ecu_base: &HashMap<u8, Vec<u8>>,
) -> HashMap<u8, Vec<u8>> {
    let mut cache = TuneCache::from_definition(def);

    for page in 0..def.n_pages {
        if let Some(data) = ecu_base.get(&page) {
            cache.load_page(page, data.clone());
        }
    }

    // Complete raw page blobs from the MSQ replace the ECU base for that page.
    let complete_pages = pages_with_complete_page_data(def, project_tune);
    for page_num in &complete_pages {
        if let Some(page_data) = project_tune.pages.get(page_num) {
            cache.load_page(*page_num, page_data.clone());
        }
    }

    resolve_scales_for_tune(def, Some(project_tune), Some(&cache));

    // Only overlay named constants onto pages that still need them.
    apply_tune_constants_to_cache(&mut cache, def, project_tune, &complete_pages);

    let mut pages = HashMap::new();
    for page in 0..cache.page_count() {
        if let Some(data) = cache.get_page(page) {
            pages.insert(page, data.to_vec());
        }
    }
    // Old MSQ / pre-dynamic page images leave veTableRows/Cols at 0 — repair like TS defaults.
    let _ = libretune_core::dynamic_table::patch_invalid_size_scalars(def, &mut pages);
    keep_firmware_owned(def, ecu_base, &mut pages);
    pages
}

/// Overlay `tune.constants` onto an existing cache (bits use read-modify-write).
///
/// Constants whose page is in `skip_pages` are ignored (complete pageData wins).
pub fn apply_tune_constants_to_cache(
    cache: &mut TuneCache,
    def: &EcuDefinition,
    tune: &TuneFile,
    skip_pages: &HashSet<u8>,
) {
    for (name, tune_value) in &tune.constants {
        let Some(constant) = def.constants.get(name) else {
            continue;
        };
        if !constant.is_pc_variable && skip_pages.contains(&constant.page) {
            continue;
        }
        if constant.is_pc_variable {
            match tune_value {
                TuneValue::Scalar(v) => {
                    cache.local_values.insert(name.clone(), *v);
                }
                TuneValue::Array(arr) if !arr.is_empty() => {
                    cache.local_values.insert(name.clone(), arr[0]);
                }
                _ => {}
            }
            continue;
        }

        if constant.data_type == DataType::Bits {
            apply_bits_constant(cache, constant, tune_value);
            continue;
        }

        let length = constant.size_bytes() as u16;
        if length == 0 {
            continue;
        }

        let element_size = constant.data_type.size_bytes();
        let element_count = constant.shape.element_count();
        let mut raw_data = vec![0u8; length as usize];

        match tune_value {
            TuneValue::Scalar(v) => {
                let raw_val = constant.display_to_raw(*v);
                constant
                    .data_type
                    .write_to_bytes(&mut raw_data, 0, raw_val, def.endianness);
                let _ = cache.write_bytes(constant.page, constant.offset, &raw_data);
            }
            TuneValue::Array(arr) => {
                let last_value = arr.last().copied().unwrap_or(0.0);
                for i in 0..element_count {
                    let val = if i < arr.len() { arr[i] } else { last_value };
                    let raw_val = constant.display_to_raw(val);
                    let offset = i * element_size;
                    constant.data_type.write_to_bytes(
                        &mut raw_data,
                        offset,
                        raw_val,
                        def.endianness,
                    );
                }
                let _ = cache.write_bytes(constant.page, constant.offset, &raw_data);
            }
            TuneValue::String(s) if constant.data_type == DataType::String => {
                let max_len = length as usize;
                let mut bytes = vec![0u8; max_len];
                let copy_len = s.len().min(max_len);
                bytes[..copy_len].copy_from_slice(&s.as_bytes()[..copy_len]);
                let _ = cache.write_bytes(constant.page, constant.offset, &bytes);
            }
            TuneValue::Bool(_) | TuneValue::String(_) => {}
        }
    }
}

fn apply_bits_constant(
    cache: &mut TuneCache,
    constant: &libretune_core::ini::Constant,
    tune_value: &TuneValue,
) {
    let bit_pos = constant.bit_position.unwrap_or(0);
    let bit_size = constant.bit_size.unwrap_or(1);
    let byte_offset = (bit_pos / 8) as u16;
    let bit_in_byte = bit_pos % 8;
    let bits_remaining_after_first_byte = bit_size.saturating_sub(8 - bit_in_byte);
    let bytes_needed = if bits_remaining_after_first_byte > 0 {
        1 + bits_remaining_after_first_byte.div_ceil(8)
    } else {
        1
    };
    let bytes_needed_usize = bytes_needed as usize;
    let read_offset = constant.offset + byte_offset;

    let mut current_bytes: Vec<u8> =
        match cache.read_bytes(constant.page, read_offset, bytes_needed as u16) {
            Some(s) => s.to_vec(),
            None => return,
        };
    if current_bytes.len() < bytes_needed_usize {
        return;
    }

    let bit_value = match tune_value {
        TuneValue::Scalar(v) => *v as u32,
        TuneValue::Array(arr) if !arr.is_empty() => arr[0] as u32,
        TuneValue::Bool(b) => u32::from(*b),
        TuneValue::String(s) => {
            if let Some(index) = constant.bit_options.iter().position(|opt| opt == s) {
                index as u32
            } else if let Some(index) = constant
                .bit_options
                .iter()
                .position(|opt| opt.eq_ignore_ascii_case(s))
            {
                index as u32
            } else {
                return;
            }
        }
        _ => return,
    };

    let bits_in_first_byte = (8 - bit_in_byte).min(bit_size);
    let mask_first = if bits_in_first_byte >= 8 {
        0xFF
    } else {
        (1u8 << bits_in_first_byte) - 1
    };
    let value_first = (bit_value & mask_first as u32) as u8;
    current_bytes[0] =
        (current_bytes[0] & !(mask_first << bit_in_byte)) | (value_first << bit_in_byte);

    if bits_remaining_after_first_byte > 0 {
        let mut bits_collected = bits_in_first_byte;
        for i in 1..bytes_needed_usize.min(current_bytes.len()) {
            let remaining_bits = bit_size - bits_collected;
            if remaining_bits == 0 {
                break;
            }
            let bits_from_this_byte = remaining_bits.min(8);
            let mask = if bits_from_this_byte >= 8 {
                0xFF
            } else {
                (1u8 << bits_from_this_byte) - 1
            };
            let value_from_bit = ((bit_value >> bits_collected) & mask as u32) as u8;
            current_bytes[i] = (current_bytes[i] & !mask) | value_from_bit;
            bits_collected += bits_from_this_byte;
        }
    }

    let _ = cache.write_bytes(constant.page, read_offset, &current_bytes);
}

#[cfg(test)]
mod tests {
    use super::*;
    use libretune_core::ini::{Constant, DataType, EcuDefinition};
    use std::collections::HashMap;

    fn tiny_def() -> EcuDefinition {
        let mut def = EcuDefinition {
            n_pages: 1,
            page_sizes: vec![4],
            ..EcuDefinition::default()
        };
        let mut flag = Constant::new("flagBits", 0, 0, DataType::Bits);
        flag.bit_position = Some(0);
        flag.bit_size = Some(1);
        flag.bit_options = vec!["false".into(), "true".into()];
        def.constants.insert("flagBits".into(), flag);
        def
    }

    fn hanicore_def() -> EcuDefinition {
        let mut def = EcuDefinition {
            signature: "HaniCore ME75DC NEW".into(),
            n_pages: 1,
            page_sizes: vec![8],
            endianness: libretune_core::ini::Endianness::Big,
            ..EcuDefinition::default()
        };
        for (name, offset, shape) in [
            ("uSchema", 0u16, Shape::Scalar),
            ("revLimit", 2, Shape::Scalar),
            ("knock", 4, Shape::Array1D(2)),
        ] {
            let mut c = Constant::new(name, 0, offset, DataType::U16);
            c.max = 65535.0;
            c.shape = shape;
            def.constants.insert(name.into(), c);
        }
        def
    }

    /// A 1.2.2 tune opened with the 1.3 definition: the old raw page and the
    /// old marker made the ECU refuse the page or reset settings.
    #[test]
    fn hanicore_tune_from_another_layout_applies_by_name() {
        let mut def = hanicore_def();
        let ecu_base = HashMap::from([(0u8, vec![0x46, 0x23, 0, 1, 0, 7, 0, 8])]);
        let mut old = TuneFile::new("HaniCore ME75DC OLD");
        old.pages.insert(0, vec![0x64, 0xB9, 9, 9, 9, 9, 9, 9]);
        old.constants
            .insert("uSchema".into(), TuneValue::Scalar(25785.0));
        old.constants
            .insert("revLimit".into(), TuneValue::Scalar(6500.0));
        old.constants
            .insert("knock".into(), TuneValue::Array(vec![1.0, 2.0, 3.0]));

        let skipped = adapt_tune_from_other_layout(&def, &mut old);
        assert_eq!(skipped, ["knock"]);
        let pages = materialize_project_pages(&mut def, &old, &ecu_base);
        assert_eq!(pages[&0], [0x46, 0x23, 0x19, 0x64, 0, 7, 0, 8]);
    }

    #[test]
    fn hanicore_tune_with_the_same_layout_keeps_its_page_but_not_the_marker() {
        let mut def = hanicore_def();
        let ecu_base = HashMap::from([(0u8, vec![0x46, 0x23, 0, 1, 0, 7, 0, 8])]);
        let mut tune = TuneFile::new("HaniCore ME75DC NEW");
        tune.pages.insert(0, vec![0, 0, 0x19, 0x64, 0, 5, 0, 6]);
        tune.constants
            .insert("revLimit".into(), TuneValue::Scalar(1.0));
        assert!(adapt_tune_from_other_layout(&def, &mut tune).is_empty());
        let pages = materialize_project_pages(&mut def, &tune, &ecu_base);
        assert_eq!(pages[&0], [0x46, 0x23, 0x19, 0x64, 0, 5, 0, 6]);
    }

    #[test]
    fn tunes_of_other_ecus_are_untouched() {
        let mut def = hanicore_def();
        def.signature = "speeduino 202501".into();
        let mut tune = TuneFile::new("speeduino 202402");
        tune.pages.insert(0, vec![1; 8]);
        tune.constants
            .insert("uSchema".into(), TuneValue::Scalar(3.0));
        assert!(adapt_tune_from_other_layout(&def, &mut tune).is_empty());
        assert_eq!((tune.pages.len(), tune.constants.len()), (1, 1));
    }

    #[test]
    fn complete_page_data_not_overwritten_by_stale_constants() {
        let mut def = tiny_def();
        // ECU / previously-written page: flag bit set (true)
        let mut ecu_base = HashMap::new();
        ecu_base.insert(0u8, vec![0x01, 0x00, 0x00, 0x00]);

        let mut msq = TuneFile::new("test");
        // Complete pageData matches ECU (good image after first apply)
        msq.pages.insert(0, vec![0x01, 0x00, 0x00, 0x00]);
        // Stale constant XML still says false — must NOT clear the bit
        msq.constants
            .insert("flagBits".into(), TuneValue::String("false".into()));

        let pages = materialize_project_pages(&mut def, &msq, &ecu_base);
        assert_eq!(pages.get(&0).unwrap()[0], 0x01);
    }

    #[test]
    fn constants_still_apply_when_page_data_missing() {
        let mut def = tiny_def();
        let mut ecu_base = HashMap::new();
        ecu_base.insert(0u8, vec![0x01, 0x00, 0x00, 0x00]);

        let mut msq = TuneFile::new("test");
        msq.constants
            .insert("flagBits".into(), TuneValue::String("false".into()));

        let pages = materialize_project_pages(&mut def, &msq, &ecu_base);
        assert_eq!(pages.get(&0).unwrap()[0], 0x00);
    }

    #[test]
    fn wrong_length_page_data_is_not_authoritative() {
        let mut def = tiny_def();
        let mut ecu_base = HashMap::new();
        ecu_base.insert(0u8, vec![0x01, 0x00, 0x00, 0x00]);

        let mut msq = TuneFile::new("test");
        msq.pages.insert(0, vec![0x01, 0x00]);
        msq.constants
            .insert("flagBits".into(), TuneValue::String("false".into()));

        let pages = materialize_project_pages(&mut def, &msq, &ecu_base);
        assert_eq!(pages.get(&0).unwrap()[0], 0x00);
    }

    #[test]
    fn all_zero_page_data_is_not_authoritative() {
        let mut def = tiny_def();
        let mut ecu_base = HashMap::new();
        ecu_base.insert(0u8, vec![0x01, 0x00, 0x00, 0x00]);

        let mut msq = TuneFile::new("test");
        msq.pages.insert(0, vec![0, 0, 0, 0]);
        msq.constants
            .insert("flagBits".into(), TuneValue::String("false".into()));

        let pages = materialize_project_pages(&mut def, &msq, &ecu_base);
        assert_eq!(pages.get(&0).unwrap()[0], 0x00);
        assert!(
            !pages_with_complete_page_data(&def, &msq).contains(&0),
            "zero-filled pageData must not mask the ECU image"
        );
    }

    #[test]
    fn selected_constants_encode_with_real_width_and_bit_rmw() {
        let mut def = tiny_def();
        def.page_sizes = vec![8];
        def.endianness = libretune_core::ini::Endianness::Little;
        let mut rpm = Constant::new("rpm", 0, 2, DataType::U16);
        rpm.max = 65535.0;
        def.constants.insert("rpm".into(), rpm);
        let mut cache = TuneCache::from_definition(&def);
        cache.load_page(0, vec![0xFF, 0, 0, 0, 0, 0, 0, 0]);

        let mut sel = TuneFile::new("test");
        sel.constants
            .insert("rpm".into(), TuneValue::Scalar(5000.0));
        sel.constants
            .insert("flagBits".into(), TuneValue::String("false".into()));
        apply_tune_constants_to_cache(&mut cache, &def, &sel, &HashSet::new());

        let page = cache.get_page(0).unwrap();
        assert_eq!(&page[2..4], &5000u16.to_le_bytes());
        assert_eq!(page[0], 0xFE, "bit 0 cleared, neighbours untouched");
    }

    /// A TunerStudio MSQ stores Speeduino load bins in display kPa, and the
    /// bins scale by `{fuelLoadRes}` (2.0 for MAP). Encoding at the 1.0
    /// parse-time fallback stored raw 16 where 8 belongs (read back as 32 kPa).
    #[test]
    fn expression_scale_resolved_from_msq_before_encoding() {
        let mut def = EcuDefinition {
            n_pages: 1,
            page_sizes: vec![17],
            ..EcuDefinition::default()
        };
        let mut bins = Constant::new("fuelLoadBins", 0, 0, DataType::U08);
        bins.shape = Shape::Array1D(16);
        bins.scale_expr = Some("fuelLoadRes".into());
        bins.scale = 1.0; // parse-time fallback
        def.constants.insert(bins.name.clone(), bins);
        let mut algorithm = Constant::new("algorithm", 0, 16, DataType::Bits);
        algorithm.bit_position = Some(0);
        algorithm.bit_size = Some(2);
        algorithm.bit_options = vec!["MAP".into(), "TPS".into()];
        def.constants.insert("algorithm".into(), algorithm);
        def.output_channels.insert(
            "fuelLoadRes".into(),
            libretune_core::ini::OutputChannel {
                name: "fuelLoadRes".into(),
                expression: Some("((algorithm == 0) || (algorithm == 2)) ? 2.000 : 0.500".into()),
                ..Default::default()
            },
        );

        // The ECU base still says TPS (0.5); the MSQ's own MAP setting must win.
        let mut base = vec![0u8; 17];
        base[16] = 1;
        let ecu_base = HashMap::from([(0u8, base)]);

        let display: Vec<f64> = (0..16).map(|i| 16.0 + 6.0 * i as f64).collect();
        let mut msq = TuneFile::new("test");
        msq.constants
            .insert("fuelLoadBins".into(), TuneValue::Array(display.clone()));
        msq.constants
            .insert("algorithm".into(), TuneValue::String("MAP".into()));

        let pages = materialize_project_pages(&mut def, &msq, &ecu_base);
        let expected: Vec<u8> = display.iter().map(|v| (v / 2.0) as u8).collect();
        assert_eq!(&pages[&0][..16], &expected[..]);
        assert_eq!(pages[&0][16] & 0x03, 0, "algorithm written as MAP");
    }
}
