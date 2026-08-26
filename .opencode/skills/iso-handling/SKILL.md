---
name: iso-handling
description: Use when working with ISO file reading, GPL ISO validation, or file extraction from disc images.
---

# ISO Handling Skill

Use this skill when implementing or debugging ISO reading code.

## Library: isomage (v2.1)

Pure-Rust ISO 9660 and UDF reader. No mounting, no FUSE, no unsafe.

### API

```rust
use isomage::{detect_and_parse_filesystem, extract_node, TreeNode};
use std::fs::File;

// Parse an ISO
let mut file = File::open("disc.iso")?;
let root: TreeNode = detect_and_parse_filesystem(&mut file, "disc.iso")?;

// Navigate the tree
if let Some(node) = root.find_node("/gpl.exe") {
    println!("Found: {} ({} bytes)", node.name, node.size);
}

// Extract everything
extract_node(&mut file, &root, "/output/dir")?;

// Extract a subtree
if let Some(tracks) = root.find_node("/tracks") {
    extract_node(&mut file, tracks, "/output/dir/tracks")?;
}
```

### TreeNode Fields
- `name: String` — file or folder name
- `size: u64` — file size in bytes
- `is_directory: bool`
- `children: Vec<TreeNode>` — sub-entries (for directories)
- `file_location: Option<u64>` — byte offset into image
- `file_length: Option<u64>` — file size for reading

### GPL ISO Validation

A valid GPL ISO should contain:
- `gpl.exe` or `GPLSETUP.EXE` at root or in a subfolder
- `core.ini`
- `cars/` directory with car DAT files
- `tracks/` directory with track folders

### Language Detection

Check for language-specific folders or volume labels:
- `ENU` or `US` → English (US)
- `UK` → English (UK)
- `DEU` or `GER` → German
- `FRA` → French
- `ITA` → Italian
- `ESP` or `SPA` → Spanish

### Common Pitfalls

- `detect_and_parse_filesystem` takes `&mut file`, not `file`
- The filename argument is only used in error messages
- `extract_node` creates directories automatically
- Path traversal is blocked — output paths must be inside the target directory
