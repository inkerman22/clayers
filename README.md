# clayers

`clayers` merges ordered key-value configuration files. Each later file overrides keys from earlier files. The effective map is printed in lexicographic key order.

## Quick start

```sh
cargo run -- base.conf local.conf
```

Files use `key=value`; blank lines and lines beginning with `#` are ignored. Keys cannot contain whitespace. A value may be wrapped in single or double quotes to preserve spaces.

## Flags and exit codes

| Flag | Argument | Effect |
| --- | --- | --- |
| `-n`, `--count` | none | Print the number of effective keys instead of the map. |
| `-h`, `--help` | none | Print usage text. |
| `-V`, `--version` | none | Print the binary version. |

Exit codes:

| Code | Meaning |
| --- | --- |
| `0` | Merge completed, help, or version. |
| `1` | A file could not be read or a line could not be parsed. |
| `2` | Invalid command-line usage. |

## Sample

`base.conf`:

```ini
# service defaults
worker_processes=2
log_level=info
access_log=/var/log/nginx/access.log
```

`local.conf`:

```ini
log_level=debug
access_log="/var/log/nginx/local access.log"
```

Command:

```sh
cargo run -- base.conf local.conf
```

Output:

```text
access_log=/var/log/nginx/local access.log
log_level=debug
worker_processes=2
```

## Semantics and limits

- Layers are applied left to right; duplicate keys in one file keep the last value.
- Comments are recognised only when `#` is the first non-whitespace character.
- Inline comments are not stripped from values.
- Quoted values are unquoted but escape sequences are not interpreted.
- Keys are compared as exact byte strings after trimming.

## Tests

```sh
cargo test
```
