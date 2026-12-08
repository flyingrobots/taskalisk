# RFC 1: A fixture with three tasks

Some prose before the table.

| Option | Why not |
| --- | --- |
| A table without a task column | It is not the task table |

## 7. Order of work

| # | Task | Depends on | Done when |
| --- | --- | --- | --- |
| 1 | **The store keeps a record.** A `record` table and its migration | none | A contract test writes and reads one record |
| 2 | **The page shows the record.** The record page, light and dark | 1, flyingrobots/other#5 | A browser test shows a saved record |
| 3 | **The teacher reads the record.** A read function for the teacher | 1, 2, #12 | A test: the teacher reads the newest record |

_Table 7.1. The build._

## 8. Out of scope

Nothing.
