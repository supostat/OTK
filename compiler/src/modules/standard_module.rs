pub struct StandardModule {
    pub name: &'static str,
    pub types: &'static [&'static str],
    pub functions: &'static [&'static str],
}

pub const STANDARD_MODULES: [StandardModule; 7] = [
    StandardModule {
        name: "std.env",
        types: &[],
        functions: &["args", "get"],
    },
    StandardModule {
        name: "std.fs",
        types: &["FsError"],
        functions: &[
            "read_text",
            "read_bytes",
            "write_text",
            "append_text",
            "remove",
            "exists",
            "is_dir",
            "list_dir",
        ],
    },
    StandardModule {
        name: "std.io",
        types: &[],
        functions: &["print", "println", "eprintln", "read_all"],
    },
    StandardModule {
        name: "std.mem",
        types: &[],
        functions: &["replace"],
    },
    StandardModule {
        name: "std.proc",
        types: &["ProcError"],
        functions: &["run", "exit"],
    },
    StandardModule {
        name: "std.rand",
        types: &[],
        functions: &["next_u64"],
    },
    StandardModule {
        name: "std.time",
        types: &[],
        functions: &["now_ms"],
    },
];

pub fn standard_module(name: &str) -> Option<&'static StandardModule> {
    let mut found = None;
    for module in &STANDARD_MODULES {
        if module.name == name {
            found = Some(module);
        }
    }
    found
}
