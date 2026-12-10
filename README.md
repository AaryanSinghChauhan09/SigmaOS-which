# SigmaOS-which

Category: system
Kind: library
Language: Rust

`which(1)`-compatible command locator (debianutils semantics):

- first PATH match printed per argument; `-a` prints all matches
- `-s` silent mode (exit status only)
- names containing `/` checked directly (executability required)
- exit 0 iff every argument found
- empty PATH elements mean cwd; `::` handled

## Usage

```sh
which [-as] name...
```

## Library

`WhichOpts`, `locate`, `find_all`, `path_dirs`, `is_executable`,
`parse_args`, `path_env`.

## See Also

- SigmaOS-type / SigmaOS-command-not-found (shell builtins)
- SigmaOS-tempfile — sibling core tool
