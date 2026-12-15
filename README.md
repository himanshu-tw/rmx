# rmx

A safe `rm` alternative for Windows, written in Rust.

By default, `rmx` doesn't permanently delete files — it sends them to the Recycle Bin, so you can recover them if you change your mind. When you really mean it, pass `-p` to remove files permanently.

## Features

- **Safe by default** — targets are moved to the Recycle Bin using the [`trash`](https://crates.io/crates/trash) crate.
- **Permanent deletion** — use `-p` / `--permanent` to bypass the Recycle Bin.
- **Recursive removal** — use `-r` / `--recursive` to remove directories and their contents.
- **Multiple targets** — pass any number of files or directories in one command.
- **Clear errors** — reports missing paths, non-empty directories, and invalid flags.

## Installation

### Build from source

Requires a Rust toolchain (the project uses the 2024 edition).

```sh
git clone https://github.com/himanshu-tw/rmx.git
cd rmx
cargo build --release
```

The binary will be at `target/release/rmx.exe`. Optionally, copy it somewhere on your `PATH`.

or

```sh
git clone https://github.com/himanshu-tw/rmx.git
cd rmx
cargo install --path .
```

## Usage

```
rmx [OPTIONS] <TARGET>...
```

### Options

| Flag | Description |
| --- | --- |
| `-r`, `--recursive` | Remove directories and their contents recursively. |
| `-p`, `--permanent` | Delete permanently instead of moving to the Recycle Bin. |

### Examples

Move a file to the Recycle Bin:

```sh
rmx notes.txt
```

Move a directory and its contents to the Recycle Bin:

```sh
rmx -r old-project
```

Permanently delete a file:

```sh
rmx -p temp.log
```

Permanently delete a directory and everything inside it:

```sh
rmx -r -p build
```

Remove multiple targets at once:

```sh
rmx a.txt b.txt -r some-dir
```

## Behavior notes

- Without `-r`, attempting to remove a non-empty directory fails with `Directory not empty (use -r)`.
- With `-p` and `-r`, directories are removed with `remove_dir_all`; without `-r`, only empty directories can be removed.
- If a target doesn't exist, `rmx` reports `No such file or directory`.
- Unknown flags print `No such flags` and exit with status `1`.
- Running `rmx` with no targets prints `remove: missing file operand` and exits with status `1`.
- Errors for individual targets are printed to stderr as `remove: cannot remove '<target>': <reason>`; remaining targets are still processed.

## License
This project is licensed under the [MIT License](LICENSE).
