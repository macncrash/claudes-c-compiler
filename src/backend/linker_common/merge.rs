//! Section merging and common symbol allocation for ELF64 linkers.
//!
//! Groups input sections by mapped name, computes output offsets with proper
//! alignment, orders `.init_array.N`/`.fini_array.N` inputs by priority, sorts
//! output sections by permission profile, and allocates SHN_COMMON symbols into
//! `.bss`.

use std::collections::{HashMap, HashSet};

use crate::backend::elf::{
    SHT_NULL, SHT_PROGBITS, SHT_SYMTAB, SHT_STRTAB, SHT_RELA, SHT_REL,
    SHT_NOBITS, SHT_INIT_ARRAY, SHT_FINI_ARRAY, SHT_PREINIT_ARRAY, SHT_GROUP,
    SHF_WRITE, SHF_ALLOC, SHF_EXECINSTR, SHF_TLS, SHF_EXCLUDE,
    SHN_COMMON,
};
use super::types::Elf64Object;
use super::symbols::{InputSection, OutputSection, GlobalSymbolOps};
use super::section_map::map_section_name;

/// Sort key for an input section of `.init_array` or `.fini_array`.
///
/// Like GNU ld's SORT_BY_INIT_PRIORITY and lld, the priority is the decimal
/// number after the last dot, so `.init_array.101` and `.init_array.00101` are
/// equal. Names without a number sort after every numbered one.
fn init_fini_priority(name: &str) -> u64 {
    match name.rsplit_once('.') {
        Some((_, digits)) if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) =>
            digits.parse().unwrap_or(u64::MAX),
        _ => u64::MAX,
    }
}

/// Put `.init_array[.N]` and `.fini_array[.N]` inputs into priority order.
///
/// For linkers that append section data while walking a list of inputs. Only the
/// positions already held by each array are permuted, so every other input, and
/// the order in which output sections are first seen, stays as it was. Equal
/// priorities keep link order.
pub fn sort_init_fini_inputs<'a, T: Copy>(inputs: &mut [T], name_of: impl Fn(T) -> &'a str) {
    for base in [".init_array", ".fini_array"] {
        let slots: Vec<usize> = (0..inputs.len()).filter(|&i| {
            name_of(inputs[i]).strip_prefix(base)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
        }).collect();
        let mut sorted: Vec<T> = slots.iter().map(|&i| inputs[i]).collect();
        sorted.sort_by_key(|&input| init_fini_priority(name_of(input)));
        for (slot, input) in slots.into_iter().zip(sorted) {
            inputs[slot] = input;
        }
    }
}

/// Merge input sections from all objects into output sections.
///
/// Groups input sections by mapped name (e.g., `.text.foo` -> `.text`),
/// computes output offsets with proper alignment, and sorts output sections
/// by permission profile: RO -> Exec -> RW(progbits) -> RW(nobits).
pub fn merge_sections_elf64(
    objects: &[Elf64Object], output_sections: &mut Vec<OutputSection>,
    section_map: &mut HashMap<(usize, usize), (usize, u64)>,
) {
    let no_dead = HashSet::new();
    merge_sections_elf64_gc(objects, output_sections, section_map, &no_dead);
}

/// Merge input sections into output sections, optionally skipping dead sections.
///
/// When `dead_sections` is non-empty (from --gc-sections), sections in the set
/// are excluded from the output, effectively garbage-collecting unreferenced code.
pub fn merge_sections_elf64_gc(
    objects: &[Elf64Object], output_sections: &mut Vec<OutputSection>,
    section_map: &mut HashMap<(usize, usize), (usize, u64)>,
    dead_sections: &HashSet<(usize, usize)>,
) {
    let mut output_map: HashMap<String, usize> = HashMap::new();

    for obj_idx in 0..objects.len() {
        for sec_idx in 0..objects[obj_idx].sections.len() {
            let sec = &objects[obj_idx].sections[sec_idx];
            if sec.flags & SHF_ALLOC == 0 { continue; }
            if matches!(sec.sh_type, SHT_NULL | SHT_STRTAB | SHT_SYMTAB | SHT_RELA | SHT_REL | SHT_GROUP) { continue; }
            if sec.flags & SHF_EXCLUDE != 0 { continue; }
            if !dead_sections.is_empty() && dead_sections.contains(&(obj_idx, sec_idx)) { continue; }

            let output_name = map_section_name(&sec.name).to_string();
            let alignment = sec.addralign.max(1);

            let out_idx = if let Some(&idx) = output_map.get(&output_name) {
                if alignment > output_sections[idx].alignment {
                    output_sections[idx].alignment = alignment;
                }
                idx
            } else {
                let idx = output_sections.len();
                output_map.insert(output_name.clone(), idx);
                output_sections.push(OutputSection {
                    name: output_name, sh_type: sec.sh_type, flags: sec.flags,
                    alignment, inputs: Vec::new(), data: Vec::new(),
                    addr: 0, file_offset: 0, mem_size: 0,
                });
                idx
            };

            if matches!(sec.sh_type, SHT_INIT_ARRAY | SHT_FINI_ARRAY | SHT_PREINIT_ARRAY) {
                output_sections[out_idx].sh_type = sec.sh_type;
            } else if sec.sh_type == SHT_PROGBITS
                && !matches!(output_sections[out_idx].sh_type, SHT_INIT_ARRAY | SHT_FINI_ARRAY | SHT_PREINIT_ARRAY)
            {
                output_sections[out_idx].sh_type = SHT_PROGBITS;
            }
            output_sections[out_idx].flags |= sec.flags & (SHF_WRITE | SHF_EXECINSTR | SHF_ALLOC | SHF_TLS);
            output_sections[out_idx].inputs.push(InputSection {
                object_idx: obj_idx, section_idx: sec_idx, output_offset: 0, size: sec.size,
            });
        }
    }

    for out_sec in output_sections.iter_mut() {
        // Lower priorities come first in both arrays: the runtime walks
        // .init_array forwards and .fini_array backwards. The sort is stable, so
        // equal priorities keep link order. It must precede offset assignment.
        if out_sec.name == ".init_array" || out_sec.name == ".fini_array" {
            out_sec.inputs.sort_by_key(|input| {
                init_fini_priority(&objects[input.object_idx].sections[input.section_idx].name)
            });
        }

        let mut off: u64 = 0;
        for input in &mut out_sec.inputs {
            let a = objects[input.object_idx].sections[input.section_idx].addralign.max(1);
            off = (off + a - 1) & !(a - 1);
            input.output_offset = off;
            off += input.size;
        }
        out_sec.mem_size = off;
    }

    for (out_idx, out_sec) in output_sections.iter().enumerate() {
        for input in &out_sec.inputs {
            section_map.insert((input.object_idx, input.section_idx), (out_idx, input.output_offset));
        }
    }

    // Sort: RO -> Exec -> RW(progbits) -> RW(nobits)
    let len = output_sections.len();
    let mut opts: Vec<Option<OutputSection>> = output_sections.drain(..).map(Some).collect();
    let mut sort_indices: Vec<usize> = (0..len).collect();
    sort_indices.sort_by_key(|&i| {
        let sec = opts[i].as_ref().unwrap();
        let is_exec = sec.flags & SHF_EXECINSTR != 0;
        let is_write = sec.flags & SHF_WRITE != 0;
        let is_nobits = sec.sh_type == SHT_NOBITS;
        if is_exec { (1u32, is_nobits as u32) }
        else if !is_write { (0, is_nobits as u32) }
        else { (2, is_nobits as u32) }
    });

    let mut index_remap: HashMap<usize, usize> = HashMap::new();
    for (new_idx, &old_idx) in sort_indices.iter().enumerate() {
        index_remap.insert(old_idx, new_idx);
    }
    for &old_idx in &sort_indices {
        output_sections.push(opts[old_idx].take().unwrap());
    }

    let old_map: Vec<_> = section_map.drain().collect();
    for ((obj_idx, sec_idx), (old_out_idx, off)) in old_map {
        if let Some(&new_out_idx) = index_remap.get(&old_out_idx) {
            section_map.insert((obj_idx, sec_idx), (new_out_idx, off));
        }
    }
}

/// Allocate SHN_COMMON symbols into the .bss output section.
pub fn allocate_common_symbols_elf64<G: GlobalSymbolOps>(
    globals: &mut HashMap<String, G>, output_sections: &mut Vec<OutputSection>,
) {
    let common_syms: Vec<(String, u64, u64)> = globals.iter()
        .filter(|(_, sym)| sym.section_idx() == SHN_COMMON && sym.is_defined())
        .map(|(name, sym)| (name.clone(), sym.value().max(1), sym.size())).collect();
    if common_syms.is_empty() { return; }

    let bss_idx = output_sections.iter().position(|s| s.name == ".bss").unwrap_or_else(|| {
        let idx = output_sections.len();
        output_sections.push(OutputSection {
            name: ".bss".to_string(), sh_type: SHT_NOBITS,
            flags: SHF_ALLOC | SHF_WRITE, alignment: 1,
            inputs: Vec::new(), data: Vec::new(),
            addr: 0, file_offset: 0, mem_size: 0,
        });
        idx
    });

    let mut bss_off = output_sections[bss_idx].mem_size;
    for (name, alignment, size) in &common_syms {
        let a = (*alignment).max(1);
        bss_off = (bss_off + a - 1) & !(a - 1);
        if let Some(sym) = globals.get_mut(name) {
            sym.set_common_bss(bss_off);
        }
        if *alignment > output_sections[bss_idx].alignment {
            output_sections[bss_idx].alignment = *alignment;
        }
        bss_off += size;
    }
    output_sections[bss_idx].mem_size = bss_off;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::linker_common::types::Elf64Section;

    type SectionMap = HashMap<(usize, usize), (usize, u64)>;

    fn section(name: &str, size: u64) -> Elf64Section {
        Elf64Section {
            name_idx: 0, name: name.to_string(), sh_type: SHT_PROGBITS,
            flags: SHF_ALLOC | SHF_WRITE, addr: 0, offset: 0, size,
            link: 0, info: 0, addralign: 8, entsize: 0,
        }
    }

    fn object(sections: &[(&str, u64)]) -> Elf64Object {
        Elf64Object {
            sections: sections.iter().map(|&(name, size)| section(name, size)).collect(),
            symbols: Vec::new(),
            section_data: vec![Vec::new(); sections.len()],
            relocations: vec![Vec::new(); sections.len()],
            source_name: String::new(),
        }
    }

    fn merge(objects: &[Elf64Object], dead: &[(usize, usize)]) -> (Vec<OutputSection>, SectionMap) {
        let (mut out, mut map) = (Vec::new(), HashMap::new());
        merge_sections_elf64_gc(objects, &mut out, &mut map, &dead.iter().copied().collect());
        (out, map)
    }

    /// (object, section, offset) of each input of `name`, in output order.
    /// Also checks that the section map agrees with the inputs.
    fn layout(out: &[OutputSection], map: &SectionMap, name: &str) -> Vec<(usize, usize, u64)> {
        let idx = out.iter().position(|s| s.name == name).unwrap();
        out[idx].inputs.iter().map(|i| {
            assert_eq!(map[&(i.object_idx, i.section_idx)], (idx, i.output_offset));
            (i.object_idx, i.section_idx, i.output_offset)
        }).collect()
    }

    #[test]
    fn priority_is_the_number_after_the_last_dot() {
        assert_eq!(init_fini_priority(".init_array.101"), 101);
        assert_eq!(init_fini_priority(".init_array.00101"), 101);
        assert_eq!(init_fini_priority(".fini_array.0"), 0);
        assert_eq!(init_fini_priority(".fini_array.65535"), 65535);
        for name in [".init_array", ".fini_array", ".init_array.", ".init_array.foo",
                     ".init_array.+5", ".init_array.5x"] {
            assert_eq!(init_fini_priority(name), u64::MAX, "{name}");
        }
    }

    #[test]
    fn sorting_inputs_moves_only_array_sections() {
        let mut names = [".init_array", ".text", ".fini_array.20", ".init_array.1000",
                         ".init_arrayx.1", ".fini_array.3", ".init_array.200", ".data.1"];
        sort_init_fini_inputs(&mut names, |n| n);
        assert_eq!(names, [".init_array.200", ".text", ".fini_array.3", ".init_array.1000",
                           ".init_arrayx.1", ".fini_array.20", ".init_array", ".data.1"]);
    }

    #[test]
    fn init_and_fini_arrays_sort_by_priority_across_objects() {
        for base in [".init_array", ".fini_array"] {
            let named = |suffix: &str| format!("{base}{suffix}");
            let (plain, p1000, p200, p65535) =
                (named(""), named(".1000"), named(".200"), named(".65535"));
            let objects = [
                object(&[(&plain, 8), (&p1000, 16)]),
                object(&[(&p65535, 8), (&p200, 24)]),
            ];
            let (out, map) = merge(&objects, &[]);
            // A sort by name would put 1000 before 200.
            assert_eq!(layout(&out, &map, base),
                       [(1, 1, 0), (0, 1, 24), (1, 0, 40), (0, 0, 48)]);
            let sec = out.iter().find(|s| s.name == base).unwrap();
            assert_eq!(sec.mem_size, 56);
        }
    }

    #[test]
    fn equal_priorities_keep_link_order() {
        let objects = [
            object(&[(".init_array", 8), (".init_array.101", 8)]),
            object(&[(".init_array.101", 8), (".init_array", 8)]),
            object(&[(".init_array.00101", 8)]),
        ];
        let (out, map) = merge(&objects, &[]);
        assert_eq!(layout(&out, &map, ".init_array"),
                   [(0, 1, 0), (1, 0, 8), (2, 0, 16), (0, 0, 24), (1, 1, 32)]);
    }

    #[test]
    fn dead_sections_are_left_out_of_the_sorted_array() {
        let objects = [object(&[(".init_array.300", 8), (".init_array.200", 8), (".init_array.100", 8)])];
        let (out, map) = merge(&objects, &[(0, 1)]);
        assert_eq!(layout(&out, &map, ".init_array"), [(0, 2, 0), (0, 0, 8)]);
        assert!(!map.contains_key(&(0, 1)));
    }

    #[test]
    fn other_numbered_sections_keep_link_order() {
        let objects = [object(&[(".data.200", 8)]), object(&[(".data.100", 8)])];
        let (out, map) = merge(&objects, &[]);
        assert_eq!(layout(&out, &map, ".data"), [(0, 0, 0), (1, 0, 8)]);
    }
}
