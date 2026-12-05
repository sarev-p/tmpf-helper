# tmpf-helper

`tmpf-helper` is a small Rust helper for staging temporary files, especially
CSV exports that must be written atomically and cleaned up predictably. A file
is opened with `create_new` so an existing path is never overwritten.

## Behaviour

- Creates a uniquely named file under the system temp directory, or `--dir`.
- Opens with exclusive-create semantics and `0600` permissions on Unix.
- Writes optional `--content` before running `--command`.
- Appends the file path as the final argument to the command and exports
  `TMPF_PATH` for scripts that prefer an environment variable.
- Removes the file on drop unless `--keep` is set.
- Prints the path to stdout when no command is given; with `--keep` and a
  command it reports `kept: <path>` on stderr.

## Usage

```sh
tmpf --suffix .csv --content $'id,amount\n1,42\n' --command cat
tmpf --keep --command cat
```

The first form streams the CSV content through `cat`. The second creates an
empty file, runs `cat` against it, and leaves the path on disk for inspection.

## Caveats

- The lock is an atomic create lock, not an advisory `flock`; cooperating
  writers should rely on the generated path.
- `--command` runs through POSIX `sh`, so it is not portable to native Windows.
- Cleanup is best effort. If the process is killed, the file may remain.
- The directory must already exist and be writable.

## Tests

```sh
cargo test
```
