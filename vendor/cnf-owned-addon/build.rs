// SPDX-License-Identifier: GPL-3.0-or-later

use std::env;
use std::fs;
use std::path::PathBuf;

const AVRT_EXPORTS: [(&str, u32); 20] = [
    ("AvCreateTaskIndex", 1),
    ("AvQuerySystemResponsiveness", 2),
    ("AvQueryTaskIndexValue", 3),
    ("AvRevertMmThreadCharacteristics", 4),
    ("AvRtCreateThreadOrderingGroup", 5),
    ("AvRtCreateThreadOrderingGroupExA", 6),
    ("AvRtCreateThreadOrderingGroupExW", 7),
    ("AvRtDeleteThreadOrderingGroup", 8),
    ("AvRtJoinThreadOrderingGroup", 9),
    ("AvRtLeaveThreadOrderingGroup", 10),
    ("AvRtWaitOnThreadOrderingGroup", 11),
    ("AvSetMmMaxThreadCharacteristicsA", 12),
    ("AvSetMmMaxThreadCharacteristicsW", 13),
    ("AvSetMmThreadCharacteristicsA", 14),
    ("AvSetMmThreadCharacteristicsW", 15),
    ("AvSetMmThreadPriority", 16),
    ("AvSetMultimediaMode", 17),
    ("AvTaskIndexYield", 18),
    ("AvTaskIndexYieldCancel", 19),
    ("AvThreadOpenTaskIndex", 20),
];

fn main() {
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let def_path = out.join("avrt_exports.def");
    let mut text = String::from("LIBRARY AVRT\nEXPORTS\n");
    for (name, ord) in AVRT_EXPORTS {
        text.push_str(&format!("  {} @{}\n", name, ord));
    }
    fs::write(&def_path, text).unwrap();
    let def_str = def_path.to_string_lossy().replace('\\', "/");
    println!("cargo:rustc-link-arg=/def:{}", def_str);
    println!("cargo:rerun-if-changed=build.rs");
}
