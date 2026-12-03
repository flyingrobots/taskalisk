# The issue-dag/4 format

Only labelled statements are normative. This format inherits [issue-dag/3](issue-dag-3.md) and restricts the characters allowed in `.holds` resource keys. The [version policy](../versions.md) governs reader compatibility and deployment.

## Declaration and binding

**M7.** Apply the carrier, binding and validity rules of issue-dag/3 with these substitutions. V1 requires `issue-dag/4`. In V12, use `issue-dag/4` as the format name in the `.dag` violation rule. Include L5 among the form rules for an item of a list. Retain V13 for an invalid `.deferred` value. Bind the same keys to [issue-dag@4](../typepacks/issue-dag@4/).

**L5.** A decoded `.holds` resource key MUST contain no U+0060 GRAVE ACCENT character. Evaluate this rule after the carrier decodes the key. L2 still requires a non-empty string. Apply L5 wherever the backtick occurs, including at the start or end and in a segment of a key containing `/`.

**M8.** Apply the record rules of issue-dag/3, with `version` set to `issue-dag/4`.

## Compatibility

A version-three document with the non-empty key ``area`name`` fails L5 if relabelled to version four. The value rule is a restricting change under [A5](../versions.md#5-compatibility-claims). A document declared as version two or three retains its original validity and decoded record. The syntax of `.meters` already excludes U+0060 under L3.
