//! Phase 2: Section merging.
//!
//! Collects all allocatable sections from input objects, groups them by output
//! section name, and merges their data with proper alignment. Used by both
//! executable and shared library linking.

use std::collections::HashMap;
use crate::backend::elf::{SHT_INIT_ARRAY, SHT_FINI_ARRAY, SHT_PREINIT_ARRAY};
use crate::backend::linker_common::sort_init_fini_inputs;
use super::elf_read::*;
use super::relocations::{MergedSection, InputSecRef, output_section_name};

/// Merge sections from all input objects into output sections.
///
/// Groups input sections by their canonical output name (e.g., `.text.foo` → `.text`),
/// concatenates their data with proper alignment, and returns the merged sections
/// along with a mapping of input section indices to merged section positions.
/// `.init_array.N`/`.fini_array.N` inputs are ordered by priority.
pub fn merge_sections(
    input_objs: &[(String, ElfObject)],
) -> (Vec<MergedSection>, HashMap<String, usize>, Vec<InputSecRef>) {
    let mut merged_sections: Vec<MergedSection> = Vec::new();
    let mut merged_map: HashMap<String, usize> = HashMap::new();
    let mut input_sec_refs: Vec<InputSecRef> = Vec::new();

    let mut inputs: Vec<(usize, usize)> = input_objs.iter().enumerate()
        .flat_map(|(obj_idx, (_, obj))| (0..obj.sections.len()).map(move |sec_idx| (obj_idx, sec_idx)))
        .collect();
    sort_init_fini_inputs(&mut inputs, |(obj_idx, sec_idx)| {
        input_objs[obj_idx].1.sections[sec_idx].name.as_str()
    });

    for (obj_idx, sec_idx) in inputs {
        let obj = &input_objs[obj_idx].1;
        let sec = &obj.sections[sec_idx];
        if sec.name.is_empty() || sec.sh_type == SHT_SYMTAB || sec.sh_type == SHT_STRTAB
            || sec.sh_type == SHT_RELA || sec.sh_type == SHT_GROUP
        {
            continue;
        }

        let out_name = match output_section_name(&sec.name, sec.sh_type, sec.flags) {
            Some(n) => n,
            None => continue,
        };

        let sec_data = &obj.section_data[sec_idx];

        // Skip .note.GNU-stack (we generate our own)
        if out_name == ".note.GNU-stack" {
            continue;
        }

        // .riscv.attributes and .note.* sections: keep only the first occurrence
        if out_name == ".riscv.attributes" || out_name.starts_with(".note.") {
            if !merged_map.contains_key(&out_name) {
                let idx = merged_sections.len();
                merged_map.insert(out_name.clone(), idx);
                merged_sections.push(MergedSection {
                    name: out_name.clone(),
                    sh_type: sec.sh_type,
                    sh_flags: sec.flags,
                    data: sec_data.clone(),
                    vaddr: 0,
                    align: sec.addralign.max(1),
                });
                input_sec_refs.push(InputSecRef {
                    obj_idx,
                    sec_idx,
                    merged_sec_idx: idx,
                    offset_in_merged: 0,
                });
            }
            continue;
        }

        let merged_idx = if let Some(&idx) = merged_map.get(&out_name) {
            idx
        } else {
            let idx = merged_sections.len();
            let is_bss = sec.sh_type == SHT_NOBITS || out_name == ".bss" || out_name == ".sbss";
            merged_map.insert(out_name.clone(), idx);
            merged_sections.push(MergedSection {
                name: out_name.clone(),
                sh_type: if is_bss { SHT_NOBITS } else { sec.sh_type },
                sh_flags: sec.flags,
                data: Vec::new(),
                vaddr: 0,
                align: sec.addralign.max(1),
            });
            idx
        };

        let ms = &mut merged_sections[merged_idx];
        // Union flags from all input sections
        ms.sh_flags |= sec.flags & (SHF_WRITE | SHF_ALLOC | SHF_EXECINSTR | SHF_TLS);
        ms.align = ms.align.max(sec.addralign.max(1));
        // An array section stays one even if a PROGBITS input came first
        if matches!(sec.sh_type, SHT_INIT_ARRAY | SHT_FINI_ARRAY | SHT_PREINIT_ARRAY) {
            ms.sh_type = sec.sh_type;
        }

        // Align within merged section data
        let align = sec.addralign.max(1) as usize;
        let cur_len = ms.data.len();
        let aligned = (cur_len + align - 1) & !(align - 1);
        if aligned > cur_len {
            ms.data.resize(aligned, 0);
        }
        let offset_in_merged = ms.data.len() as u64;

        // Append section data
        if sec.sh_type == SHT_NOBITS {
            ms.data.resize(ms.data.len() + sec.size as usize, 0);
        } else {
            ms.data.extend_from_slice(sec_data);
        }

        input_sec_refs.push(InputSecRef {
            obj_idx,
            sec_idx,
            merged_sec_idx: merged_idx,
            offset_in_merged,
        });
    }

    (merged_sections, merged_map, input_sec_refs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::linker_common::Elf64Section;

    /// An object whose sections are (name, type, data).
    fn object(sections: &[(&str, u32, &[u8])]) -> (String, ElfObject) {
        (String::new(), ElfObject {
            sections: sections.iter().map(|&(name, sh_type, data)| Elf64Section {
                name_idx: 0, name: name.to_string(), sh_type,
                flags: SHF_ALLOC | SHF_WRITE, addr: 0, offset: 0, size: data.len() as u64,
                link: 0, info: 0, addralign: 8, entsize: 0,
            }).collect(),
            symbols: Vec::new(),
            section_data: sections.iter().map(|s| s.2.to_vec()).collect(),
            relocations: vec![Vec::new(); sections.len()],
            source_name: String::new(),
        })
    }

    #[test]
    fn init_and_fini_arrays_sort_by_priority_across_objects() {
        for (base, ty) in [(".init_array", SHT_INIT_ARRAY), (".fini_array", SHT_FINI_ARRAY)] {
            let (p1000, p200) = (format!("{base}.1000"), format!("{base}.200"));
            let objs = [
                object(&[(base, ty, &[1; 8]), (&p1000, ty, &[2; 8])]),
                object(&[(base, ty, &[3; 8]), (&p200, ty, &[4; 16]), (&p1000, ty, &[5; 8])]),
            ];
            let (merged, map, refs) = merge_sections(&objs);
            let ms = &merged[map[base]];
            assert_eq!(ms.sh_type, ty);
            // 200 before 1000 (numeric), equal priorities and plain ones in link order.
            let firsts: Vec<u8> = ms.data.chunks(8).map(|c| c[0]).collect();
            assert_eq!(firsts, [4, 4, 2, 5, 1, 3]);
            // Relocations and symbols find each input through these offsets.
            assert_eq!(refs.len(), 5);
            for r in &refs {
                let want = &objs[r.obj_idx].1.section_data[r.sec_idx];
                let off = r.offset_in_merged as usize;
                assert_eq!(&merged[r.merged_sec_idx].data[off..off + want.len()], &want[..]);
            }
        }
    }

    #[test]
    fn array_type_survives_a_progbits_input() {
        for (first, second) in [(SHT_PROGBITS, SHT_INIT_ARRAY), (SHT_INIT_ARRAY, SHT_PROGBITS)] {
            let objs = [object(&[(".init_array", first, &[1; 8]), (".init_array", second, &[2; 8])])];
            let (merged, map, _) = merge_sections(&objs);
            assert_eq!(merged[map[".init_array"]].sh_type, SHT_INIT_ARRAY);
        }
    }

    #[test]
    fn other_numbered_sections_keep_link_order() {
        let objs = [
            object(&[(".data.200", SHT_PROGBITS, &[1; 8]), (".init_arrayx.2", SHT_PROGBITS, &[2; 8])]),
            object(&[(".data.100", SHT_PROGBITS, &[3; 8]), (".init_array.1", SHT_INIT_ARRAY, &[4; 8])]),
        ];
        let (merged, map, _) = merge_sections(&objs);
        assert_eq!(merged[map[".data"]].data, [[1u8; 8], [3; 8]].concat());
        assert_eq!(merged[map[".init_array"]].data, [4; 8]);
        assert_eq!(merged[map[".init_arrayx.2"]].data, [2; 8]);
    }
}
