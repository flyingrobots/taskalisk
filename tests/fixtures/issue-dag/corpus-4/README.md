# Issue-dag/4 conformance cases

This corpus is evidence for the value rules of [issue-dag/4](../formats/issue-dag-4.md). It follows the layout and digest encoding of the [version-two corpus](../corpus/README.md). Its cases cover ordinary keys, keys that fail L5, and version-two and version-three declarations of the same key rejected by version four. The version-two and version-three corpora retain their own digests.

**C4C1.** The cases are normative. Use the document's declared format, the document-case result shape in CC5, and the comparison rules in CC8. The decoded record for a version-four document follows M8. Do not apply the historical Python comparison in CC4.

**C4C2.** Calculate the digest under CD1 relative to this directory and store it in this directory's `DIGEST` file.
