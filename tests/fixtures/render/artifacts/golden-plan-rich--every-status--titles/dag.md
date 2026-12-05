```mermaid
flowchart TD
  subgraph Wave0["Wave 0: Open Frontier (Zero Incomplete Parents)"]
    N_flyingrobots_2fgeordi_233["flyingrobots/geordi#3: T3 end subgraph X click N_x call alert(1) classDef open fill#58;#35;f00"]:::wip
    N_flyingrobots_2fecho_235["flyingrobots/echo#5: T5 evil bidi (31m red nul sep nel fs"]:::open
    N_flyingrobots_2fbunny_23110["flyingrobots/bunny#110: T110 (script)alert(1)(/script) (img src=x onerror=alert(1))"]:::blocked
  end
  subgraph Wave1["Wave 1"]
    N_flyingrobots_2fgeordi_231["flyingrobots/geordi#1: T1 ')#58;#58;#58;open --) N_evil('pwned') %% comment"]:::review
    N_flyingrobots_2fecho_236["flyingrobots/echo#6: T6 A very long title that goes on and on that goes on and on that goes on and on that goes on..."]:::blocked
    N_flyingrobots_2fgeordi_23110["flyingrobots/geordi#110: T110 (script)alert(1)(/script) (img src=x onerror=alert(1))"]:::blocked
  end
  subgraph Wave2["Wave 2"]
    N_flyingrobots_2fgeordi_232["flyingrobots/geordi#2: T2 %%(init#58; ('theme'#58;'dark'))%% (braces)"]:::blocked
  end
  subgraph Wave3["Wave 3"]
    N_flyingrobots_2fgeordi_234["flyingrobots/geordi#4: T4 #35;quot; (link)(https#58;//evil.example) | a #38; b #38;#35;64; @someone `code` www.example.com"]:::parked
  end
  N_flyingrobots_2fbunny_237["flyingrobots/bunny#7: done"]:::done
  N_flyingrobots_2fecho_2399["flyingrobots/echo#99: done"]:::done
  N_flyingrobots_2fecho_235 --> N_flyingrobots_2fecho_236
  N_flyingrobots_2fecho_235 --> N_flyingrobots_2fgeordi_231
  N_flyingrobots_2fbunny_23110 --> N_flyingrobots_2fgeordi_23110
  N_flyingrobots_2fgeordi_231 --> N_flyingrobots_2fgeordi_232
  N_flyingrobots_2fgeordi_232 --> N_flyingrobots_2fgeordi_234
  N_flyingrobots_2fbunny_237 -.-> N_flyingrobots_2fecho_235
  N_flyingrobots_2fecho_2399 -.-> N_flyingrobots_2fgeordi_231
  click N_flyingrobots_2fgeordi_233 "https://github.com/flyingrobots/geordi/issues/3"
  click N_flyingrobots_2fecho_235 "https://github.com/flyingrobots/echo/issues/5"
  click N_flyingrobots_2fbunny_23110 "https://github.com/flyingrobots/bunny/issues/110"
  click N_flyingrobots_2fgeordi_231 "https://github.com/flyingrobots/geordi/issues/1"
  click N_flyingrobots_2fecho_236 "https://github.com/flyingrobots/echo/issues/6"
  click N_flyingrobots_2fgeordi_23110 "https://github.com/flyingrobots/geordi/issues/110"
  click N_flyingrobots_2fgeordi_232 "https://github.com/flyingrobots/geordi/issues/2"
  click N_flyingrobots_2fgeordi_234 "https://github.com/flyingrobots/geordi/issues/4"
  click N_flyingrobots_2fbunny_237 "https://github.com/flyingrobots/bunny/issues/7"
  click N_flyingrobots_2fecho_2399 "https://github.com/flyingrobots/echo/issues/99"
  classDef done fill:#f6f8fa,stroke:#8c959f,stroke-width:1px,stroke-dasharray:4 3,color:#57606a
  classDef blocked fill:#d0d7de,stroke:#6e7781,stroke-width:2px,color:#1f2328
  classDef open fill:#aceebb,stroke:#1a7f37,stroke-width:2px,color:#0f2e17
  classDef wip fill:#b6e3ff,stroke:#0969da,stroke-width:2px,color:#0a2540
  classDef active fill:#a2f2ef,stroke:#1b7c83,stroke-width:2px,color:#07383c
  classDef review fill:#e2d4ff,stroke:#8250df,stroke-width:2px,color:#2e1065
  classDef parked fill:#fff8c5,stroke:#9a6700,stroke-width:2px,color:#3b2300
```

**Legend:** light dashed = done, grey = blocked, green = open and unclaimed, blue = draft pull request, teal = active, purple = in review, yellow = parked.
