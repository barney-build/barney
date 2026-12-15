## SPDX-FileCopyrightText: 2026 Ikey Doherty
## SPDX-License-Identifier: MPL-2.0

### Translations for diagnostics
label-here = illegal name '{ NODE($id) }'

## Nodes
diag-node-invalid-id = Illegal name '{ NODE($id) }'
    .label = Not allowed here
    .label-merged = Illegal name '{ NODE($id) }'

## merged
diag-invalid-nodes = Invalid configuration for { NODE($parent) } ({ ERROR($merged) } errors)

label-in-node = while processing '{ NODE($parent) }'
    .root = while processing the { NODE("root document") }

label-suppressed = ignoring everything under '{ ERROR($id) }'

diag-occurrence-missing = Missing node '{ NODE($id) }'
    .label = Missing child node here
    .label-merged = Missing child node '{ NODE($id) }'

diag-occurrence-invalid = Invalid occurrence for node '{ NODE($id) }'
    .label = Invalid occurrence on this node
    .label-merged = Invalid occurrence for node '{ NODE($id) }'
