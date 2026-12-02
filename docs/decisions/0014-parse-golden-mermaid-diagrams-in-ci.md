# 0014. Parse golden Mermaid diagrams in CI

This records D21 from the Mermaid view work
([#68](https://github.com/flyingrobots/taskalisk/issues/68) and
[#152](https://github.com/flyingrobots/taskalisk/issues/152)).
Use the Mermaid CLI to render each committed `.mmd` fixture independently.
A parser error can then name its original file. The SVG is temporary and
serves only to verify that the CLI produced output. The checker rejects
source over Mermaid's 50,000 UTF-16 code unit default limit because the CLI
can produce a fallback SVG without parsing the source.

The [test workflow](../../.github/workflows/test.yml) pins the Mermaid CLI,
the Mermaid grammar package and the Chrome for Testing headless shell
build used by Puppeteer. GitHub's Ubuntu runner starts Chrome under its AppArmor profile,
following [Mermaid CLI's own CI](https://github.com/mermaid-js/mermaid-cli/blob/12.2.0/.github/workflows/test.yml).
Check both the historical and Rust status fixtures so a toolchain update
exercises the two diagram forms. Visual appearance and GitHub rendering
remain outside this check.
