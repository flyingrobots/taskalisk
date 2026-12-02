# The issue-dag/3 format

Only labelled statements are normative. This format extends [issue-dag/2](issue-dag-2.md) with an optional deferral reason. The existing carrier, reference forms and value rules are inherited. The [version policy](../versions.md) governs deployment and reader compatibility.

## Declaration and binding

**M5.** Apply the carrier and binding rules of issue-dag/2 with these substitutions. V1 requires the declaration `issue-dag/3`. In V12, use `issue-dag/3` as the format name in the `.dag` violation rule and use V13 for an invalid `.deferred` value. M2 additionally binds `.deferred` to the optional field `deferred` of [issue-dag@3](../typepacks/issue-dag@3/). All other validity and binding rules are inherited.

**V13.** If present, `.deferred` MUST decode to a string that contains at least one character outside the whitespace set. For this rule, whitespace comprises U+0009–U+000D, U+0020, U+0085, U+00A0, U+1680, U+2000–U+200A, U+2028, U+2029, U+202F, U+205F and U+3000. The key MAY appear on a task or on a container. Failure of this value rule is labelled V13. Carrier errors retain their own labels.

**M6.** Use the issue-dag/2 record rules, with `version` set to `issue-dag/3`. If `.deferred` is present, add `deferred` containing the decoded string without further normalization. Omit the member when the key is absent.

Relabelling a valid issue-dag/2 document to issue-dag/3 does not introduce `.deferred`. The inherited keys have identical carrier, validity and decoding rules. The typepack adds a nullable string field, and its two bound laws retain the same predicates. The release rule still applies before an issue is relabelled.

## Planning

The format records the reason. The [issue-dag-planning/3 profile](../profiles/issue-dag-planning-3.md) determines how it affects dispatch. A container does not become a dispatchable task by supplying the key.
