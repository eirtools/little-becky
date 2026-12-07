# Simple file backup

This tool watches provided source files and automatically copies them to destination folder by adding an index to a filename.

Initial design and implementation comes from a requirement to backup multiple save files when game uses autosave feature or has very limited amount of slots.

WARNING: This way of backing up is neither secure nor perfect.

## Design considerations and limitations

Consider the section as an unofficial TODO list. Feel free to make a PR to fix any of them or discuss to gather more information and/or propose a solution ideas.

### Files, target file naming and input

* Target file format is fixed: `<original-filename>_<hex counter>.<original-extension>`.
* File permission checks for source and target folders are quite lazy and incomplete.
* `std::fs::copy` is used to copy files (filename to filename).
* Move operation (opposite to copy) was considered — like Vim does.
  However, file should be left as it was to avoid collisions and logic of some games.
* Filesystems R/W locks are not used, so it's possible that other
  process/thread will overwrite a file during copy process.
  Most game engines ignore errors on file write, and an R/W lock may lead to broken save files.

### Logging and output

* Logging is dump and simple, console only, not configurable.
* Internal time measurements are in nanoseconds.

### Testing

* App is manually tested on Windows and macOS under limited conditions.
  PR with automated testing is welcome
