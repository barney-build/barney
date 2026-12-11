## SPDX-FileCopyrightText: 2026 Ikey Doherty
## SPDX-License-Identifier: MPL-2.0

### Fluent translations for the main barney CLI
command-compile = Compile `.bny` recipe files to binary form
    .help = Temporary command provided in order to get scaffolding in place
            for the Barney crate and others.

            Running this command will validate the compilation stages of of
            the Barney toolchain in order to generate a binary version which
            in turn helps us validate the schema, diagnostics, lowering, etc.
    .arg_file = Path to a `.bny` recipe on disk

console-compile-status = idle
    .loading = loading {$current} of {$total}
