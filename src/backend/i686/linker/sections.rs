//! Section merging for the i686 linker.
//!
//! Phase 5 of the linking pipeline: merges input sections from all objects
//! into output sections, handling COMDAT group deduplication, section
//! type/flag assignment, and `.init_array.N`/`.fini_array.N` priority order.

use std::collections::{HashMap, HashSet};

use crate::backend::linker_common::sort_init_fini_inputs;
use super::types::*;

pub(super) fn merge_sections(
    inputs: &[InputObject],
) -> (Vec<OutputSection>, HashMap<String, usize>, SectionMap) {
    let mut output_sections: Vec<OutputSection> = Vec::new();
    let mut section_name_to_idx: HashMap<String, usize> = HashMap::new();
    let mut section_map: SectionMap = HashMap::new();
    let mut included_comdat_sections: HashSet<String> = HashSet::new();

    // COMDAT group deduplication
    let comdat_skip = compute_comdat_skip(inputs);

    let mut ordered: Vec<(usize, &InputSection)> = inputs.iter().enumerate()
        .flat_map(|(obj_idx, obj)| obj.sections.iter().map(move |sec| (obj_idx, sec)))
        .collect();
    sort_init_fini_inputs(&mut ordered, |(_, sec)| sec.name.as_str());

    for (obj_idx, sec) in ordered {
        if comdat_skip.contains(&(obj_idx, sec.input_index)) {
            continue;
        }
        let out_name = match output_section_name(&sec.name, sec.flags, sec.sh_type) {
            Some(n) => n,
            None => continue,
        };

        // COMDAT deduplication by section name
        if sec.flags & SHF_GROUP != 0 && !included_comdat_sections.insert(sec.name.clone()) {
            continue;
        }

        let out_idx = if let Some(&idx) = section_name_to_idx.get(&out_name) {
            idx
        } else {
            let idx = output_sections.len();
            let (sh_type, flags) = section_type_and_flags(&out_name, sec);
            section_name_to_idx.insert(out_name.clone(), idx);
            output_sections.push(OutputSection {
                name: out_name,
                sh_type,
                flags,
                data: Vec::new(),
                align: 1,
                addr: 0,
                file_offset: 0,
            });
            idx
        };

        let out_sec = &mut output_sections[out_idx];
        // .init and .fini must be concatenated without padding
        let align = if out_sec.name == ".init" || out_sec.name == ".fini" {
            1
        } else {
            sec.align.max(1)
        };
        if align > out_sec.align {
            out_sec.align = align;
        }
        let padding = (align - (out_sec.data.len() as u32 % align)) % align;
        out_sec.data.extend(std::iter::repeat_n(0u8, padding as usize));
        let offset = out_sec.data.len() as u32;

        section_map.insert((obj_idx, sec.input_index), (out_idx, offset));

        if sec.sh_type != SHT_NOBITS {
            out_sec.data.extend_from_slice(&sec.data);
        } else {
            out_sec.data.extend(std::iter::repeat_n(0u8, sec.data.len()));
        }
    }

    (output_sections, section_name_to_idx, section_map)
}

pub(super) fn compute_comdat_skip(inputs: &[InputObject]) -> HashSet<(usize, usize)> {
    let mut comdat_skip = HashSet::new();
    let mut seen_groups: HashSet<String> = HashSet::new();

    for (obj_idx, obj) in inputs.iter().enumerate() {
        for sec in obj.sections.iter() {
            if sec.sh_type != SHT_GROUP { continue; }
            if sec.data.len() < 4 { continue; }
            let flags = read_u32(&sec.data, 0);
            if flags & 1 == 0 { continue; }
            let sig_name = if (sec.info as usize) < obj.symbols.len() {
                obj.symbols[sec.info as usize].name.clone()
            } else {
                continue;
            };
            if !seen_groups.insert(sig_name) {
                let mut off = 4;
                while off + 4 <= sec.data.len() {
                    let member_idx = read_u32(&sec.data, off) as usize;
                    comdat_skip.insert((obj_idx, member_idx));
                    off += 4;
                }
            }
        }
    }

    comdat_skip
}

pub(super) fn section_type_and_flags(out_name: &str, sec: &InputSection) -> (u32, u32) {
    match out_name {
        ".text" => (SHT_PROGBITS, SHF_ALLOC | SHF_EXECINSTR),
        ".rodata" => (SHT_PROGBITS, SHF_ALLOC),
        ".data" => (SHT_PROGBITS, SHF_ALLOC | SHF_WRITE),
        ".bss" => (SHT_NOBITS, SHF_ALLOC | SHF_WRITE),
        ".tdata" => (SHT_PROGBITS, SHF_ALLOC | SHF_WRITE | SHF_TLS),
        ".tbss" => (SHT_NOBITS, SHF_ALLOC | SHF_WRITE | SHF_TLS),
        ".init" | ".fini" => (SHT_PROGBITS, SHF_ALLOC | SHF_EXECINSTR),
        ".init_array" => (SHT_INIT_ARRAY, SHF_ALLOC | SHF_WRITE),
        ".fini_array" => (SHT_FINI_ARRAY, SHF_ALLOC | SHF_WRITE),
        ".eh_frame" => (SHT_PROGBITS, SHF_ALLOC),
        ".note" => (SHT_NOTE, SHF_ALLOC),
        _ => (sec.sh_type, sec.flags & (SHF_ALLOC | SHF_WRITE | SHF_EXECINSTR)),
    }
}

// ══════════════════════════════════════════════════════════════════════════════
// Phase 6: Symbol resolution
// ══════════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    /// An object whose sections are (name, type, data), indexed from 1 as in ELF.
    fn object(sections: &[(&str, u32, &[u8])]) -> InputObject {
        InputObject {
            sections: sections.iter().enumerate().map(|(i, &(name, sh_type, data))| InputSection {
                name: name.to_string(), sh_type, flags: SHF_ALLOC | SHF_WRITE,
                data: data.to_vec(), align: 4, relocations: Vec::new(),
                input_index: i + 1, entsize: 0, link: 0, info: 0,
            }).collect(),
            symbols: Vec::new(),
            filename: String::new(),
        }
    }

    #[test]
    fn init_and_fini_arrays_sort_by_priority_across_objects() {
        for (base, ty) in [(".init_array", SHT_INIT_ARRAY), (".fini_array", SHT_FINI_ARRAY)] {
            let (p1000, p200) = (format!("{base}.1000"), format!("{base}.200"));
            // PROGBITS inputs must still give an array-typed output section.
            let objs = [
                object(&[(base, SHT_PROGBITS, &[1; 4]), (&p1000, ty, &[2; 4])]),
                object(&[(base, ty, &[3; 4]), (&p200, ty, &[4; 8]), (&p1000, ty, &[5; 4])]),
            ];
            let (out, names, map) = merge_sections(&objs);
            let sec = &out[names[base]];
            assert_eq!(sec.sh_type, ty);
            // 200 before 1000 (numeric), equal priorities and plain ones in link order.
            let firsts: Vec<u8> = sec.data.chunks(4).map(|c| c[0]).collect();
            assert_eq!(firsts, [4, 4, 2, 5, 1, 3]);
            // Relocations and symbols find each input through these offsets.
            assert_eq!(map.len(), 5);
            for (&(obj_idx, input_index), &(out_idx, off)) in &map {
                let want = &objs[obj_idx].sections[input_index - 1].data;
                let off = off as usize;
                assert_eq!(&out[out_idx].data[off..off + want.len()], &want[..]);
            }
        }
    }

    #[test]
    fn other_numbered_sections_keep_link_order() {
        let objs = [
            object(&[(".data.200", SHT_PROGBITS, &[1; 4]), (".init_arrayx.2", SHT_PROGBITS, &[2; 4])]),
            object(&[(".data.100", SHT_PROGBITS, &[3; 4]), (".init_array.1", SHT_INIT_ARRAY, &[4; 4])]),
        ];
        let (out, names, _) = merge_sections(&objs);
        // .init_arrayx.2 is not an array section; it falls back to .data by its flags.
        assert_eq!(out[names[".data"]].data, [[1u8; 4], [2; 4], [3; 4]].concat());
        assert_eq!(out[names[".init_array"]].data, [4; 4]);
    }
}
