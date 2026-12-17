# About
　Randomize file names. CLI utility.

# Getting Started

```sh
cargo install --locked --git https://github.com/mass10/randomize-cli-rs --branch master
```

```sh
randomize-cli-rs path/to/your/file
```

# Usage

```sh
randomize-cli-rs PATH [PATH...]
```

* Each file is renamed to a random UUID. The extension is kept.
* A directory is processed recursively.
* You are asked to confirm each rename. Only `y` or `yes` renames the file.
* Symbolic links and junctions are skipped.
* The original names are not recorded, so a rename cannot be undone.
