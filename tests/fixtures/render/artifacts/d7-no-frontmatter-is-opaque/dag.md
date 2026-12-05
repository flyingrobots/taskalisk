```mermaid
flowchart TD
  subgraph Wave0["Wave 0: Open Frontier (Zero Incomplete Parents)"]
    N_o_2fr_232["o/r#2: (title not recorded)"]:::blocked
  end
  subgraph Wave1["Wave 1"]
    N_o_2fr_231["o/r#1: (title not recorded)"]:::blocked
  end
  N_o_2fr_232 --> N_o_2fr_231
  click N_o_2fr_232 "https://github.com/o/r/issues/2"
  click N_o_2fr_231 "https://github.com/o/r/issues/1"
  classDef done fill:#f6f8fa,stroke:#8c959f,stroke-width:1px,stroke-dasharray:4 3,color:#57606a
  classDef blocked fill:#d0d7de,stroke:#6e7781,stroke-width:2px,color:#1f2328
  classDef open fill:#aceebb,stroke:#1a7f37,stroke-width:2px,color:#0f2e17
  classDef wip fill:#b6e3ff,stroke:#0969da,stroke-width:2px,color:#0a2540
  classDef active fill:#a2f2ef,stroke:#1b7c83,stroke-width:2px,color:#07383c
  classDef review fill:#e2d4ff,stroke:#8250df,stroke-width:2px,color:#2e1065
  classDef parked fill:#fff8c5,stroke:#9a6700,stroke-width:2px,color:#3b2300
```

**Legend:** light dashed = done, grey = blocked, green = open and unclaimed, blue = draft pull request, teal = active, purple = in review, yellow = parked.
